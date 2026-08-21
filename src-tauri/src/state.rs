use std::sync::Mutex;

use tokio_util::sync::CancellationToken;

use crate::db::Pool;
use crate::secrets::SecretsKey;

pub struct AppState {
    pub http: reqwest::Client,
    pub db: Pool,
    pub default_project_id: String,
    pub active_stream: Mutex<Option<CancellationToken>>,
    pub secrets_key: SecretsKey,
}
