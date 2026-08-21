use async_trait::async_trait;
use futures_util::StreamExt;
use reqwest_eventsource::{Event, EventSource};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::{ChatRequest, LlmProvider, StreamEvent};
use crate::error::AppError;

const API_URL: &str = "https://api.openai.com/v1/chat/completions";

pub struct OpenAiProvider {
    pub api_key: String,
    pub model: String,
}

#[derive(Debug, Deserialize)]
struct RawChunk {
    choices: Vec<RawChoice>,
}

#[derive(Debug, Deserialize)]
struct RawChoice {
    #[serde(default)]
    delta: RawDelta,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct RawDelta {
    content: Option<String>,
}

#[async_trait]
impl LlmProvider for OpenAiProvider {
    async fn stream_chat(
        &self,
        client: &reqwest::Client,
        request: ChatRequest,
        tx: mpsc::UnboundedSender<StreamEvent>,
        cancel: CancellationToken,
    ) -> Result<(), AppError> {
        let mut messages = Vec::new();
        if let Some(system) = &request.system {
            messages.push(json!({"role": "system", "content": system}));
        }
        for m in &request.messages {
            messages.push(json!({"role": m.role, "content": m.content}));
        }

        let body = json!({
            "model": self.model,
            "max_tokens": request.max_tokens,
            "messages": messages,
            "stream": true,
        });

        let builder = client.post(API_URL).bearer_auth(&self.api_key).json(&body);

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
                    if message.data == "[DONE]" {
                        let _ = tx.send(StreamEvent::MessageEnd {
                            stop_reason: "stop".to_string(),
                        });
                        break;
                    }

                    let chunk: RawChunk = match serde_json::from_str(&message.data) {
                        Ok(c) => c,
                        Err(_) => continue,
                    };

                    if let Some(choice) = chunk.choices.into_iter().next() {
                        if let Some(text) = choice.delta.content {
                            let _ = tx.send(StreamEvent::TextDelta(text));
                        }
                        if let Some(stop_reason) = choice.finish_reason {
                            let _ = tx.send(StreamEvent::MessageEnd { stop_reason });
                            break;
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
