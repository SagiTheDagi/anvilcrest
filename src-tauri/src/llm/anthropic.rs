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
    ContentBlockStart,
    ContentBlockDelta { delta: RawDelta },
    ContentBlockStop,
    MessageDelta { delta: RawMessageDelta },
    MessageStop,
    Ping,
    Error { error: serde_json::Value },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum RawDelta {
    TextDelta { text: String },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
struct RawMessageDelta {
    stop_reason: Option<String>,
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
        let body = json!({
            "model": self.model,
            "max_tokens": request.max_tokens,
            "messages": request.messages,
            "stream": true,
        });

        let builder = client
            .post(API_URL)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .json(&body);

        let mut source = EventSource::new(builder).map_err(|e| AppError::Provider(e.to_string()))?;

        loop {
            let next = tokio::select! {
                _ = cancel.cancelled() => break,
                next = source.next() => next,
            };

            let Some(event) = next else { break };

            match event {
                Ok(Event::Open) => {}
                Ok(Event::Message(message)) => {
                    let raw: RawEvent = match serde_json::from_str(&message.data) {
                        Ok(raw) => raw,
                        Err(_) => continue,
                    };

                    match raw {
                        RawEvent::ContentBlockDelta {
                            delta: RawDelta::TextDelta { text },
                        } => {
                            let _ = tx.send(StreamEvent::TextDelta(text));
                        }
                        RawEvent::MessageDelta { delta } => {
                            if let Some(stop_reason) = delta.stop_reason {
                                let _ = tx.send(StreamEvent::MessageEnd { stop_reason });
                            }
                        }
                        RawEvent::Error { error } => {
                            let _ = tx.send(StreamEvent::Error(error.to_string()));
                            break;
                        }
                        RawEvent::MessageStop => break,
                        _ => {}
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
