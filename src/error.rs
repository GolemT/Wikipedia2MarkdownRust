// src/error.rs
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConversionError {
    #[error("HTTP error: {0}")]
    HttpError(reqwest::StatusCode),

    #[error("Request failed: {0}")]
    RequestError(#[from] reqwest::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Failed to parse HTML")]
    ParseError(String),

    #[error("Image download failed: {0}")]
    ImageError(String),

    #[error("Invalid URL: {0}")]
    InvalidUrl(String),
}

pub type Result<T> = std::result::Result<T, ConversionError>;
