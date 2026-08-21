use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("no API key configured for the active provider — add one in Settings")]
    MissingApiKey,
    #[error("request to LLM provider failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("LLM provider returned an error: {0}")]
    Provider(String),
    #[error("database error: {0}")]
    Db(String),
    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
