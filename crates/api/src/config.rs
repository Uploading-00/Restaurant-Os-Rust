//! Runtime configuration from environment variables.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("missing environment variable {0}")]
    Missing(&'static str),
    #[error("invalid SESSION_KEY: {0}")]
    InvalidSessionKey(String),
}

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    pub session_key: [u8; 64],
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let database_url =
            std::env::var("DATABASE_URL").map_err(|_| ConfigError::Missing("DATABASE_URL"))?;
        let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3001".to_owned());
        let session_key_hex = std::env::var("SESSION_KEY").unwrap_or_else(|_| "00".repeat(64));

        if session_key_hex.len() != 128 {
            return Err(ConfigError::InvalidSessionKey(
                "expected 128 hex characters".to_owned(),
            ));
        }

        let mut session_key = [0u8; 64];
        let (pairs, _) = session_key_hex.as_bytes().as_chunks::<2>();
        for (index, pair) in pairs.iter().enumerate() {
            let pair = std::str::from_utf8(pair)
                .map_err(|e| ConfigError::InvalidSessionKey(e.to_string()))?;
            session_key[index] = u8::from_str_radix(pair, 16)
                .map_err(|e| ConfigError::InvalidSessionKey(e.to_string()))?;
        }

        Ok(Self {
            database_url,
            bind_addr,
            session_key,
        })
    }
}
