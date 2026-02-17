//! Error types for Nansen CLI
//!
//! Structured error codes for programmatic handling by AI agents

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// Structured error codes for programmatic handling
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    // Authentication & Authorization
    Unauthorized,       // 401 - Invalid or missing API key
    Forbidden,          // 403 - Valid key but insufficient permissions
    CreditsExhausted,   // 403 - Insufficient API credits
    
    // Rate Limiting
    RateLimited,        // 429 - Too many requests
    
    // Validation Errors
    InvalidAddress,     // Address format validation failed
    InvalidToken,       // Token address validation failed
    InvalidChain,       // Unsupported or invalid chain
    InvalidParams,      // Generic parameter validation error
    MissingParam,       // Required parameter not provided
    UnsupportedFilter,  // Filter not supported for this token/chain
    
    // Resource Errors
    NotFound,           // 404 - Resource not found
    TokenNotFound,      // Token doesn't exist
    AddressNotFound,    // Address has no data
    
    // Server Errors
    ServerError,        // 500+ - Nansen API internal error
    ServiceUnavailable, // 503 - API temporarily down
    
    // Client Errors
    NetworkError,       // Connection failed
    Timeout,            // Request timed out
    
    // Generic
    Unknown,            // Unclassified error
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorCode::Unauthorized => write!(f, "UNAUTHORIZED"),
            ErrorCode::Forbidden => write!(f, "FORBIDDEN"),
            ErrorCode::CreditsExhausted => write!(f, "CREDITS_EXHAUSTED"),
            ErrorCode::RateLimited => write!(f, "RATE_LIMITED"),
            ErrorCode::InvalidAddress => write!(f, "INVALID_ADDRESS"),
            ErrorCode::InvalidToken => write!(f, "INVALID_TOKEN"),
            ErrorCode::InvalidChain => write!(f, "INVALID_CHAIN"),
            ErrorCode::InvalidParams => write!(f, "INVALID_PARAMS"),
            ErrorCode::MissingParam => write!(f, "MISSING_PARAM"),
            ErrorCode::UnsupportedFilter => write!(f, "UNSUPPORTED_FILTER"),
            ErrorCode::NotFound => write!(f, "NOT_FOUND"),
            ErrorCode::TokenNotFound => write!(f, "TOKEN_NOT_FOUND"),
            ErrorCode::AddressNotFound => write!(f, "ADDRESS_NOT_FOUND"),
            ErrorCode::ServerError => write!(f, "SERVER_ERROR"),
            ErrorCode::ServiceUnavailable => write!(f, "SERVICE_UNAVAILABLE"),
            ErrorCode::NetworkError => write!(f, "NETWORK_ERROR"),
            ErrorCode::Timeout => write!(f, "TIMEOUT"),
            ErrorCode::Unknown => write!(f, "UNKNOWN"),
        }
    }
}

impl Default for ErrorCode {
    fn default() -> Self {
        ErrorCode::Unknown
    }
}

/// Custom error type with structured error codes
#[derive(Debug, Error)]
pub struct NansenError {
    pub message: String,
    pub code: ErrorCode,
    pub status: Option<u16>,
    pub data: Option<serde_json::Value>,
}

impl fmt::Display for NansenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl NansenError {
    pub fn new(message: impl Into<String>, code: ErrorCode) -> Self {
        Self {
            message: message.into(),
            code,
            status: None,
            data: None,
        }
    }

    pub fn with_status(mut self, status: u16) -> Self {
        self.status = Some(status);
        self
    }

    pub fn with_data(mut self, data: serde_json::Value) -> Self {
        self.data = Some(data);
        self
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "success": false,
            "error": self.message,
            "code": self.code.to_string(),
            "status": self.status,
            "details": self.data
        })
    }
}

/// Map HTTP status codes to error codes
pub fn status_to_error_code(status: u16, message: &str) -> ErrorCode {
    let message_lower = message.to_lowercase();
    
    match status {
        400 | 422 => {
            if message_lower.contains("field") && message_lower.contains("not recognized") {
                ErrorCode::UnsupportedFilter
            } else if message_lower.contains("address") {
                ErrorCode::InvalidAddress
            } else if message_lower.contains("token") {
                ErrorCode::InvalidToken
            } else if message_lower.contains("chain") {
                ErrorCode::InvalidChain
            } else {
                ErrorCode::InvalidParams
            }
        }
        401 => ErrorCode::Unauthorized,
        403 => {
            if message_lower.contains("credit") || message_lower.contains("insufficient") {
                ErrorCode::CreditsExhausted
            } else {
                ErrorCode::Forbidden
            }
        }
        404 => {
            if message_lower.contains("token") {
                ErrorCode::TokenNotFound
            } else if message_lower.contains("address") || message_lower.contains("wallet") {
                ErrorCode::AddressNotFound
            } else {
                ErrorCode::NotFound
            }
        }
        429 => ErrorCode::RateLimited,
        500 | 502 => ErrorCode::ServerError,
        503 => ErrorCode::ServiceUnavailable,
        504 => ErrorCode::Timeout,
        _ => {
            if status >= 500 {
                ErrorCode::ServerError
            } else if status >= 400 {
                ErrorCode::InvalidParams
            } else {
                ErrorCode::Unknown
            }
        }
    }
}

/// Result type alias for Nansen operations
pub type Result<T> = std::result::Result<T, NansenError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_code_display() {
        assert_eq!(ErrorCode::Unauthorized.to_string(), "UNAUTHORIZED");
        assert_eq!(ErrorCode::RateLimited.to_string(), "RATE_LIMITED");
        assert_eq!(ErrorCode::InvalidAddress.to_string(), "INVALID_ADDRESS");
        assert_eq!(ErrorCode::CreditsExhausted.to_string(), "CREDITS_EXHAUSTED");
    }

    #[test]
    fn test_error_code_default() {
        assert_eq!(ErrorCode::default(), ErrorCode::Unknown);
    }

    #[test]
    fn test_nansen_error_new() {
        let error = NansenError::new("Test error", ErrorCode::InvalidAddress);
        assert_eq!(error.message, "Test error");
        assert_eq!(error.code, ErrorCode::InvalidAddress);
        assert!(error.status.is_none());
        assert!(error.data.is_none());
    }

    #[test]
    fn test_nansen_error_with_status() {
        let error = NansenError::new("Test error", ErrorCode::RateLimited)
            .with_status(429);
        assert_eq!(error.status, Some(429));
    }

    #[test]
    fn test_nansen_error_with_data() {
        let data = serde_json::json!({"retry_after": 60});
        let error = NansenError::new("Test error", ErrorCode::RateLimited)
            .with_data(data.clone());
        assert_eq!(error.data, Some(data));
    }

    #[test]
    fn test_nansen_error_to_json() {
        let error = NansenError::new("Test error", ErrorCode::RateLimited)
            .with_status(429)
            .with_data(serde_json::json!({"retry_after": 60}));
        
        let json = error.to_json();
        assert_eq!(json["success"], false);
        assert_eq!(json["error"], "Test error");
        assert_eq!(json["code"], "RATE_LIMITED");
        assert_eq!(json["status"], 429);
        assert_eq!(json["details"]["retry_after"], 60);
    }

    #[test]
    fn test_status_to_error_code_401() {
        assert_eq!(status_to_error_code(401, "Unauthorized"), ErrorCode::Unauthorized);
    }

    #[test]
    fn test_status_to_error_code_403_credits() {
        assert_eq!(
            status_to_error_code(403, "Insufficient credits"),
            ErrorCode::CreditsExhausted
        );
    }

    #[test]
    fn test_status_to_error_code_403_forbidden() {
        assert_eq!(
            status_to_error_code(403, "Access denied"),
            ErrorCode::Forbidden
        );
    }

    #[test]
    fn test_status_to_error_code_404_token() {
        assert_eq!(
            status_to_error_code(404, "Token not found"),
            ErrorCode::TokenNotFound
        );
    }

    #[test]
    fn test_status_to_error_code_404_address() {
        assert_eq!(
            status_to_error_code(404, "Address not found"),
            ErrorCode::AddressNotFound
        );
    }

    #[test]
    fn test_status_to_error_code_404_generic() {
        assert_eq!(
            status_to_error_code(404, "Resource not found"),
            ErrorCode::NotFound
        );
    }

    #[test]
    fn test_status_to_error_code_422_unsupported_filter() {
        assert_eq!(
            status_to_error_code(422, "Field 'only_smart_money' is not recognized. Please check the API documentation."),
            ErrorCode::UnsupportedFilter
        );
    }

    #[test]
    fn test_status_to_error_code_429() {
        assert_eq!(status_to_error_code(429, "Rate limited"), ErrorCode::RateLimited);
    }

    #[test]
    fn test_status_to_error_code_500() {
        assert_eq!(status_to_error_code(500, "Internal server error"), ErrorCode::ServerError);
    }

    #[test]
    fn test_status_to_error_code_502() {
        assert_eq!(status_to_error_code(502, "Bad gateway"), ErrorCode::ServerError);
    }

    #[test]
    fn test_status_to_error_code_503() {
        assert_eq!(status_to_error_code(503, "Service unavailable"), ErrorCode::ServiceUnavailable);
    }

    #[test]
    fn test_status_to_error_code_504() {
        assert_eq!(status_to_error_code(504, "Gateway timeout"), ErrorCode::Timeout);
    }

    #[test]
    fn test_status_to_error_code_400_address() {
        assert_eq!(
            status_to_error_code(400, "Invalid address format"),
            ErrorCode::InvalidAddress
        );
    }

    #[test]
    fn test_status_to_error_code_400_token() {
        assert_eq!(
            status_to_error_code(400, "Invalid token"),
            ErrorCode::InvalidToken
        );
    }

    #[test]
    fn test_status_to_error_code_400_chain() {
        assert_eq!(
            status_to_error_code(400, "Unsupported chain"),
            ErrorCode::InvalidChain
        );
    }

    #[test]
    fn test_status_to_error_code_400_generic() {
        assert_eq!(
            status_to_error_code(400, "Bad request"),
            ErrorCode::InvalidParams
        );
    }

    #[test]
    fn test_status_to_error_code_5xx_generic() {
        assert_eq!(status_to_error_code(505, "HTTP Version Not Supported"), ErrorCode::ServerError);
    }

    #[test]
    fn test_status_to_error_code_4xx_generic() {
        assert_eq!(status_to_error_code(418, "I'm a teapot"), ErrorCode::InvalidParams);
    }

    #[test]
    fn test_status_to_error_code_2xx() {
        assert_eq!(status_to_error_code(200, "OK"), ErrorCode::Unknown);
    }
}
