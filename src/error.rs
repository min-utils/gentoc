use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GentocError {
    #[error("file not found: '{0}'")]
    FileNotFound(PathBuf),

    #[error("unsupported format '{ext}'. Supported formats: {supported}")]
    UnsupportedFormat { ext: String, supported: String },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("failed to parse '{path}': {message}")]
    Parse { path: PathBuf, message: String },
}
