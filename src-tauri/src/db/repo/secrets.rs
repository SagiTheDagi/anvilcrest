use rusqlite::{Connection, OptionalExtension};

use crate::error::AppError;
use crate::secrets::{self, SecretsKey};

pub fn set_api_key(
    conn: &Connection,
    key: &SecretsKey,
    provider_id: &str,
    api_key: &str,
) -> Result<(), AppError> {
    let (ciphertext, nonce) = secrets::encrypt(key, api_key)?;
    conn.execute(
        "INSERT INTO provider_secrets (provider_id, ciphertext, nonce, created_at)
         VALUES (?1, ?2, ?3, strftime('%s','now'))
         ON CONFLICT(provider_id) DO UPDATE SET ciphertext = excluded.ciphertext, nonce = excluded.nonce",
        rusqlite::params![provider_id, ciphertext, nonce],
    )
    .map_err(|e| AppError::Db(e.to_string()))?;
    Ok(())
}

pub fn get_decrypted(
    conn: &Connection,
    key: &SecretsKey,
    provider_id: &str,
) -> Result<Option<String>, AppError> {
    let row: Option<(Vec<u8>, Vec<u8>)> = conn
        .query_row(
            "SELECT ciphertext, nonce FROM provider_secrets WHERE provider_id = ?1",
            [provider_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|e| AppError::Db(e.to_string()))?;

    match row {
        Some((ciphertext, nonce)) => Ok(Some(secrets::decrypt(key, &ciphertext, &nonce)?)),
        None => Ok(None),
    }
}

pub fn has_key(conn: &Connection, provider_id: &str) -> Result<bool, AppError> {
    let exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM provider_secrets WHERE provider_id = ?1)",
            [provider_id],
            |row| row.get(0),
        )
        .map_err(|e| AppError::Db(e.to_string()))?;
    Ok(exists)
}
