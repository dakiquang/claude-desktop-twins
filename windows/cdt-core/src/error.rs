/// Error type for all `cdt-core` operations.
///
/// Every public function in this crate returns `Result<T, CdtError>`.
#[derive(Debug, thiserror::Error)]
pub enum CdtError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("logic error: {0}")]
    Logic(String),

    #[error("invalid slug: {0}")]
    InvalidSlug(String),

    #[error("account not found: {0}")]
    AccountNotFound(String),

    #[error("account already exists: {0}")]
    AccountAlreadyExists(String),

    #[error("lock timeout: {0}")]
    LockTimeout(String),

    #[error("XML parse error: {0}")]
    Xml(String),

    #[error("not implemented: {0}")]
    NotImplemented(String),
}
