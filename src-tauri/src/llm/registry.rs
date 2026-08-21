use rusqlite::Connection;

use crate::db::repo::{secrets as secrets_repo, settings as settings_repo};
use crate::error::AppError;
use crate::llm::anthropic::AnthropicProvider;
use crate::llm::ollama::OllamaProvider;
use crate::llm::openai::OpenAiProvider;
use crate::llm::LlmProvider;
use crate::secrets::SecretsKey;

pub fn build_provider(
    conn: &Connection,
    secrets_key: &SecretsKey,
) -> Result<Box<dyn LlmProvider>, AppError> {
    let settings = settings_repo::get(conn)?;

    match settings.active_provider.as_str() {
        "openai" => {
            let api_key = secrets_repo::get_decrypted(conn, secrets_key, "openai")?
                .ok_or(AppError::MissingApiKey)?;
            Ok(Box::new(OpenAiProvider {
                api_key,
                model: settings.openai_model,
            }))
        }
        "ollama" => Ok(Box::new(OllamaProvider {
            base_url: settings.ollama_base_url,
            model: settings.ollama_model,
        })),
        _ => {
            let api_key = secrets_repo::get_decrypted(conn, secrets_key, "anthropic")?
                .ok_or(AppError::MissingApiKey)?;
            Ok(Box::new(AnthropicProvider {
                api_key,
                model: settings.anthropic_model,
            }))
        }
    }
}
