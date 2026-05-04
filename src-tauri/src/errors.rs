use serde::Serialize;

use crate::core::redaction::redact_secrets;

#[derive(Debug, Clone, Serialize)]
pub struct AppError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

impl AppError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: redact_secrets(&message.into()),
            details: None,
        }
    }

    pub fn with_details(
        code: impl Into<String>,
        message: impl Into<String>,
        details: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            message: redact_secrets(&message.into()),
            details: Some(redact_secrets(&details.into())),
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;

impl From<std::io::Error> for AppError {
    fn from(value: std::io::Error) -> Self {
        Self::with_details(
            "io_error",
            "Could not read or write local app data.",
            value.to_string(),
        )
    }
}

impl From<serde_json::Error> for AppError {
    fn from(value: serde_json::Error) -> Self {
        Self::with_details(
            "json_error",
            "Could not parse local app data.",
            value.to_string(),
        )
    }
}

impl From<reqwest::Error> for AppError {
    fn from(value: reqwest::Error) -> Self {
        Self::with_details(
            "network_error",
            "Usage data request failed.",
            value.to_string(),
        )
    }
}
