pub mod audio;
pub mod db;
pub mod library;
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Audio error: {0}")]
    Audio(String),
    #[error("Database error: {0}")]
    Database(String),
    #[error("File system error: {0}")]
    FileSystem(String),
}

pub type Result<T> = std::result::Result<T, Error>;