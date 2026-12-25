/// Error type for all `cdt-core` operations.
///
/// Every public function that can fail returns `Result<T, CdtError>`.
/// Infallible accessors and constructors return their value directly.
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

    #[error("cannot lock the registry: {0}")]
    Lock(String),

    #[error("accounts.json has schema {0}, newer than this version supports")]
    UnsupportedSchema(u32),

    #[error("XML parse error: {0}")]
    Xml(String),

    #[error("not implemented: {0}")]
    NotImplemented(String),
}
