use std::collections::HashMap;

use async_trait::async_trait;
use futures_util::StreamExt;
use reqwest_eventsource::{Event, EventSource};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::{ChatRequest, LlmProvider, StreamEvent};
use crate::error::AppError;

const API_URL: &str = "https://api.anthropic.com/v1/messages";
const ANTHROPIC_VERSION: &str = "2023-06-01";

pub struct AnthropicProvider {
    pub api_key: String,
    pub model: String,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum RawEvent {
    MessageStart,
    ContentBlockStart {
        index: u32,
        content_block: RawContentBlock,
    },
    ContentBlockDelta {
        index: u32,
        delta: RawDelta,
    },
    ContentBlockStop {
        index: u32,
    },
    MessageDelta {
        delta: RawMessageDelta,
    },
    MessageStop,
    Ping,
    Error {
        error: serde_json::Value,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum RawContentBlock {
    Text,
    ToolUse { name: String },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum RawDelta {
    TextDelta { text: String },
    InputJsonDelta { partial_json: String },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
struct RawMessageDelta {
    stop_reason: Option<String>,
}

struct PendingToolUse {
    name: String,
    json_buf: String,
}

#[async_trait]
impl LlmProvider for AnthropicProvider {
    async fn stream_chat(
        &self,
        client: &reqwest::Client,
        request: ChatRequest,
        tx: mpsc::UnboundedSender<StreamEvent>,
        cancel: CancellationToken,
    ) -> Result<(), AppError> {
        let mut body = json!({
            "model": self.model,
            "max_tokens": request.max_tokens,
            "messages": request.messages,
            "stream": true,
        });
        if let Some(system) = &request.system {
            body["system"] = json!(system);
        }
        if !request.tools.is_empty() {
            body["tools"] = json!(request.tools);
        }

        let builder = client
            .post(API_URL)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .json(&body);

        let mut source = EventSource::new(builder).map_err(|e| AppError::Provider(e.to_string()))?;
        let mut tool_blocks: HashMap<u32, PendingToolUse> = HashMap::new();

        loop {
            let next = tokio::select! {
                _ = cancel.cancelled() => break,
                next = source.next() => next,
            };

            let Some(event) = next else { break };

            match event {
                Ok(Event::Open) => {}
                Ok(Event::Message(message)) => {
                    tracing::trace!(data = %message.data, "anthropic sse event");

                    let raw: RawEvent = match serde_json::from_str(&message.data) {
                        Ok(raw) => raw,
                        Err(err) => {
                            tracing::warn!(%err, data = %message.data, "failed to parse anthropic sse event");
                            continue;
                        }
                    };

                    match raw {
                        RawEvent::ContentBlockStart {
                            index,
                            content_block: RawContentBlock::ToolUse { name },
                        } => {
                            tool_blocks.insert(
                                index,
                                PendingToolUse {
                                    name,
                                    json_buf: String::new(),
                                },
                            );
                        }
                        RawEvent::ContentBlockDelta {
                            delta: RawDelta::TextDelta { text },
                            ..
                        } => {
                            let _ = tx.send(StreamEvent::TextDelta(text));
                        }
                        RawEvent::ContentBlockDelta {
                            index,
                            delta: RawDelta::InputJsonDelta { partial_json },
                        } => {
                            if let Some(pending) = tool_blocks.get_mut(&index) {
                                pending.json_buf.push_str(&partial_json);
                            }
                        }
                        RawEvent::ContentBlockStop { index } => {
                            if let Some(pending) = tool_blocks.remove(&index) {
                                let input: serde_json::Value =
                                    serde_json::from_str(&pending.json_buf)
                                        .unwrap_or(serde_json::Value::Null);
                                let _ = tx.send(StreamEvent::ToolUse {
                                    name: pending.name,
                                    input,
                                });
                            }
                        }
                        RawEvent::MessageDelta { delta } => {
                            if let Some(stop_reason) = delta.stop_reason {
                                tracing::debug!(%stop_reason, "anthropic message_delta stop_reason");
                                let _ = tx.send(StreamEvent::MessageEnd { stop_reason });
                            }
                        }
                        RawEvent::Error { error } => {
                            tracing::warn!(?error, "anthropic returned a stream error event");
                            let _ = tx.send(StreamEvent::Error(error.to_string()));
                            break;
                        }
                        RawEvent::MessageStop => break,
                        other => {
                            tracing::trace!(?other, "unhandled anthropic sse event");
                        }
                    }
                }
                Err(reqwest_eventsource::Error::StreamEnded) => break,
                Err(e) => {
                    let _ = tx.send(StreamEvent::Error(e.to_string()));
                    break;
                }
            }
        }

        source.close();
        Ok(())
    }
}
