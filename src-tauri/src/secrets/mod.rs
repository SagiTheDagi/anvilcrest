use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::Path;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use rand::rngs::OsRng;
use rand::RngCore;

use crate::error::AppError;

const KEY_FILE_NAME: &str = "secret.key";

pub struct SecretsKey([u8; 32]);

// AES-256-GCM with the key stored in a 0600 file, separate from the plaintext
// settings/API keys. This protects against casual disk/backup exposure (e.g.
// a synced home directory or a shared machine with normal file permissions),
// not against a fully compromised account or a process running as the same
// user — that's the tradeoff of not using the OS keyring (KWallet) here.
pub fn load_or_create_key(config_dir: &Path) -> Result<SecretsKey, AppError> {
    std::fs::create_dir_all(config_dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(config_dir, std::fs::Permissions::from_mode(0o700))?;
    }

    let key_path = config_dir.join(KEY_FILE_NAME);

    if key_path.exists() {
        let mut file = std::fs::File::open(&key_path)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        if bytes.len() != 32 {
            return Err(AppError::Db("secret key file is corrupt".to_string()));
        }
        let mut key = [0u8; 32];
        key.copy_from_slice(&bytes);
        return Ok(SecretsKey(key));
    }

    let mut key = [0u8; 32];
    OsRng.fill_bytes(&mut key);

    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.open(&key_path)?;
    file.write_all(&key)?;

    Ok(SecretsKey(key))
}

pub fn encrypt(key: &SecretsKey, plaintext: &str) -> Result<(Vec<u8>, Vec<u8>), AppError> {
    let cipher = Aes256Gcm::new_from_slice(&key.0).map_err(|e| AppError::Db(e.to_string()))?;
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| AppError::Db(e.to_string()))?;
    Ok((ciphertext, nonce_bytes.to_vec()))
}

pub fn decrypt(key: &SecretsKey, ciphertext: &[u8], nonce: &[u8]) -> Result<String, AppError> {
    let cipher = Aes256Gcm::new_from_slice(&key.0).map_err(|e| AppError::Db(e.to_string()))?;
    let nonce = Nonce::from_slice(nonce);
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| AppError::Db(e.to_string()))?;
    String::from_utf8(plaintext).map_err(|e| AppError::Db(e.to_string()))
}
