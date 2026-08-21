use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("missing ANTHROPIC_API_KEY environment variable")]
    MissingApiKey,
    #[error("request to LLM provider failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("LLM provider returned an error: {0}")]
    Provider(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
