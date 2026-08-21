use serde::Deserialize;
use serde_json::json;

use super::ChatMessage;
use crate::error::AppError;

const API_URL: &str = "https://api.anthropic.com/v1/messages";
const ANTHROPIC_VERSION: &str = "2023-06-01";
const DEFAULT_MODEL: &str = "claude-sonnet-5";
const MAX_TOKENS: u32 = 1024;

#[derive(Debug, Deserialize)]
struct MessagesResponse {
    content: Vec<ContentBlock>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ContentBlock {
    Text { text: String },
    #[serde(other)]
    Other,
}

pub async fn send_message(
    client: &reqwest::Client,
    api_key: &str,
    history: &[ChatMessage],
) -> Result<String, AppError> {
    let body = json!({
        "model": DEFAULT_MODEL,
        "max_tokens": MAX_TOKENS,
        "messages": history,
    });

    let response = client
        .post(API_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", ANTHROPIC_VERSION)
        .json(&body)
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(AppError::Provider(format!("{status}: {text}")));
    }

    let parsed: MessagesResponse = response.json().await?;
    let text = parsed
        .content
        .into_iter()
        .filter_map(|block| match block {
            ContentBlock::Text { text } => Some(text),
            ContentBlock::Other => None,
        })
        .collect::<Vec<_>>()
        .join("");

    Ok(text)
}
