use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("HTTP: {0}")] Http(#[from] reqwest::Error),
    #[error("IO: {0}")] Io(#[from] std::io::Error),
    #[error("JSON: {0}")] Json(#[from] serde_json::Error),
    #[error("ZIP: {0}")] Zip(#[from] zip::result::ZipError),
    #[error("{0}")] Msg(String),
}

impl From<anyhow::Error> for AppError {
    fn from(value: anyhow::Error) -> Self { AppError::Msg(value.to_string()) }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: Serializer {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;