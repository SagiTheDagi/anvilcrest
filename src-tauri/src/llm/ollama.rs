use async_trait::async_trait;
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::json;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::{ChatRequest, LlmProvider, StreamEvent};
use crate::error::AppError;

pub struct OllamaProvider {
    pub base_url: String,
    pub model: String,
}

#[derive(Debug, Deserialize)]
struct RawChunk {
    message: Option<RawMessage>,
    #[serde(default)]
    done: bool,
}

#[derive(Debug, Deserialize)]
struct RawMessage {
    content: String,
}

#[async_trait]
impl LlmProvider for OllamaProvider {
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
            "messages": messages,
            "stream": true,
        });

        let url = format!("{}/api/chat", self.base_url.trim_end_matches('/'));
        let response = client.post(url).json(&body).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(AppError::Provider(format!("{status}: {text}")));
        }

        let mut stream = response.bytes_stream();
        let mut buf = String::new();

        loop {
            let next = tokio::select! {
                _ = cancel.cancelled() => break,
                next = stream.next() => next,
            };

            let Some(chunk) = next else { break };
            let chunk = match chunk {
                Ok(c) => c,
                Err(e) => {
                    let _ = tx.send(StreamEvent::Error(e.to_string()));
                    break;
                }
            };
            buf.push_str(&String::from_utf8_lossy(&chunk));

            while let Some(pos) = buf.find('\n') {
                let line: String = buf.drain(..=pos).collect();
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let parsed: RawChunk = match serde_json::from_str(line) {
                    Ok(p) => p,
                    Err(_) => continue,
                };
                if let Some(message) = parsed.message {
                    if !message.content.is_empty() {
                        let _ = tx.send(StreamEvent::TextDelta(message.content));
                    }
                }
                if parsed.done {
                    let _ = tx.send(StreamEvent::MessageEnd {
                        stop_reason: "stop".to_string(),
                    });
                    return Ok(());
                }
            }
        }

        Ok(())
    }
}
