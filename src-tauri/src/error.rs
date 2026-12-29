use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum RustyPassError {
    #[error("Vault not found: {0}")]
    VaultNotFound(String),
    #[error("Vault already exists: {0}")]
    VaultAlreadyExists(String),
    #[error("Vault is locked")]
    VaultLocked,
    #[error("Vault is already unlocked")]
    VaultAlreadyUnlocked,
    #[error("Invalid master password")]
    InvalidPassword,
    #[error("Vault file is corrupted or tampered with: {0}")]
    VaultCorrupted(String),
    #[error("Unsupported vault version: {0}")]
    UnsupportedVersion(u32),
    #[error("Entry not found: {0}")]
    EntryNotFound(String),
    #[error("Folder not found: {0}")]
    FolderNotFound(String),
    #[error("IO error: {0}")]
    IoError(String),
    #[error("Serialization error: {0}")]
    SerializationError(String),
    #[error("Cryptographic error: {0}")]
    CryptoError(String),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    #[error("Clipboard error: {0}")]
    ClipboardError(String),
    #[error("Recovery key invalid")]
    InvalidRecoveryKey,
    #[error("No vault unlocked")]
    NoVaultUnlocked,
    #[error("Operation not available while locked")]
    OperationLocked,
    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<std::io::Error> for RustyPassError {
    fn from(e: std::io::Error) -> Self {
        RustyPassError::IoError(e.to_string())
    }
}

impl From<serde_json::Error> for RustyPassError {
    fn from(e: serde_json::Error) -> Self {
        RustyPassError::SerializationError(e.to_string())
    }
}

impl From<argon2::Error> for RustyPassError {
    fn from(e: argon2::Error) -> Self {
        RustyPassError::CryptoError(e.to_string())
    }
}

impl From<chacha20poly1305::Error> for RustyPassError {
    fn from(e: chacha20poly1305::Error) -> Self {
        RustyPassError::CryptoError(e.to_string())
    }
}

impl From<std::string::FromUtf8Error> for RustyPassError {
    fn from(e: std::string::FromUtf8Error) -> Self {
        RustyPassError::SerializationError(e.to_string())
    }
}

impl From<uuid::Error> for RustyPassError {
    fn from(e: uuid::Error) -> Self {
        RustyPassError::InvalidInput(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, RustyPassError>;
