use thiserror::Error as ThisError;

#[derive(ThisError, Debug)]
pub enum Error {
    #[error("JSON Error {0}")]
    JsonError(#[from] serde_json::Error),
    #[error("I/O Error {0}")]
    IOCoreError(#[from] iocore::Error),
    #[error("I/O Error {0}")]
    IOError(#[from] std::io::Error),

}
pub type Result<T> = std::result::Result<T, color_eyre::Report>;
