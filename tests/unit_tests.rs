//! Unit Tests for Core Logic
//!
//! Tests for address validation, config management, date ranges, error handling

use nansen_cli::error::*;
use nansen_cli::validation::*;
use serde_json::json;

// =================== Address Validation Tests ===================

mod address_validation {
    use super::*;

    // EVM Addresses
    mod evm {
        use super::*;

        const VALID_EVM_ADDRESSES: &[&str] = &[
            "0x28c6c06298d514db089934071355e5743bf21d60",
            "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045",
            "0x0000000000000000000000000000000000000000",
            "0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        ];

        #[test]
        fn accepts_lowercase_evm_address() {
            let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60"), "ethereum");
            assert!(result.valid);
        }

        #[test]
        fn accepts_mixed_case_evm_address() {
            let result = validate_address(Some("0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"), "ethereum");
            assert!(result.valid);
        }

        #[test]
        fn accepts_all_zeros_evm_address() {
            let result = validate_address(Some("0x0000000000000000000000000000000000000000"), "ethereum");
            assert!(result.valid);
        }

        #[test]
        fn accepts_all_fs_evm_address() {
            let result = validate_address(Some("0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF"), "ethereum");
            assert!(result.valid);
        }

        #[test]
        fn rejects_without_0x_prefix() {
            let result = validate_address(Some("28c6c06298d514db089934071355e5743bf21d60"), "ethereum");
            assert!(!result.valid);
        }

        #[test]
        fn rejects_with_wrong_prefix() {
            let result = validate_address(Some("1x28c6c06298d514db089934071355e5743bf21d60"), "ethereum");
            assert!(!result.valid);
        }

        #[test]
        fn rejects_too_short_address() {
            let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d6"), "ethereum");
            assert!(!result.valid);
        }

        #[test]
        fn rejects_too_long_address() {
            let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d600"), "ethereum");
            assert!(!result.valid);
        }

        #[test]
        fn rejects_invalid_hex_characters() {
            let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21dGG"), "ethereum");
            assert!(!result.valid);
        }

        #[test]
        fn rejects_empty_string() {
            let result = validate_address(Some(""), "ethereum");
            assert!(!result.valid);
        }

        #[test]
        fn rejects_whitespace_only() {
            let result = validate_address(Some("   "), "ethereum");
            assert!(!result.valid);
        }

        #[test]
        fn rejects_none() {
            let result = validate_address(None, "ethereum");
            assert!(!result.valid);
        }

        #[test]
        fn trims_whitespace() {
            let result = validate_address(Some("  0x28c6c06298d514db089934071355e5743bf21d60  "), "ethereum");
            assert!(result.valid);
        }

        #[test]
        fn validates_for_arbitrum() {
            let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60"), "arbitrum");
            assert!(result.valid);
        }

        #[test]
        fn validates_for_base() {
            let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60"), "base");
            assert!(result.valid);
        }

        #[test]
        fn validates_for_polygon() {
            let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60"), "polygon");
            assert!(result.valid);
        }

        #[test]
        fn validates_for_optimism() {
            let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60"), "optimism");
            assert!(result.valid);
        }

        #[test]
        fn validates_for_avalanche() {
            let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60"), "avalanche");
            assert!(result.valid);
        }

        #[test]
        fn validates_for_bnb() {
            let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60"), "bnb");
            assert!(result.valid);
        }
    }

    // Solana Addresses
    mod solana {
        use super::*;

        #[test]
        fn accepts_valid_solana_address_1() {
            let result = validate_address(Some("Gu29tjXrVr9v5n42sX1DNrMiF3BwbrTm379szgB9qXjc"), "solana");
            assert!(result.valid);
        }

        #[test]
        fn accepts_valid_solana_address_2() {
            let result = validate_address(Some("So11111111111111111111111111111111111111112"), "solana");
            assert!(result.valid);
        }

        #[test]
        fn accepts_valid_solana_address_3() {
            let result = validate_address(Some("9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM"), "solana");
            assert!(result.valid);
        }

        #[test]
        fn rejects_too_short_solana_address() {
            let result = validate_address(Some("abc123"), "solana");
            assert!(!result.valid);
        }

        #[test]
        fn rejects_invalid_base58_characters() {
            // 0, O, I, l are not valid Base58 characters
            let result = validate_address(Some("0o1lIGu29tjXrVr9v5n42sX1DNrMiF3BwbrTm379szg"), "solana");
            assert!(!result.valid);
        }

        #[test]
        fn rejects_empty_string() {
            let result = validate_address(Some(""), "solana");
            assert!(!result.valid);
        }

        #[test]
        fn rejects_none() {
            let result = validate_address(None, "solana");
            assert!(!result.valid);
        }
    }

    // Token Addresses
    mod token {
        use super::*;

        #[test]
        fn validates_solana_token() {
            let result = validate_token_address(Some("So11111111111111111111111111111111111111112"), "solana");
            assert!(result.valid);
        }

        #[test]
        fn validates_eth_token() {
            let result = validate_token_address(Some("0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2"), "ethereum");
            assert!(result.valid);
        }

        #[test]
        fn rejects_invalid_token() {
            let result = validate_token_address(Some("invalid"), "ethereum");
            assert!(!result.valid);
        }
    }

    // Unknown Chains
    mod unknown_chains {
        use super::*;

        #[test]
        fn allows_any_address_for_unknown_chain() {
            let result = validate_address(Some("any-address-format"), "unknown-chain");
            assert!(result.valid);
        }

        #[test]
        fn still_rejects_empty_for_unknown_chain() {
            let result = validate_address(Some(""), "unknown-chain");
            assert!(!result.valid);
        }
    }

    // Error Codes
    mod error_codes {
        use super::*;

        #[test]
        fn returns_invalid_address_code_for_bad_evm() {
            let result = validate_address(Some("invalid"), "ethereum");
            assert_eq!(result.code, Some(ErrorCode::InvalidAddress));
        }

        #[test]
        fn returns_invalid_address_code_for_bad_solana() {
            let result = validate_address(Some("short"), "solana");
            assert_eq!(result.code, Some(ErrorCode::InvalidAddress));
        }

        #[test]
        fn returns_missing_param_code_for_empty() {
            let result = validate_address(Some(""), "ethereum");
            assert_eq!(result.code, Some(ErrorCode::MissingParam));
        }

        #[test]
        fn returns_missing_param_code_for_none() {
            let result = validate_address(None, "ethereum");
            assert_eq!(result.code, Some(ErrorCode::MissingParam));
        }

        #[test]
        fn returns_no_code_for_valid_address() {
            let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60"), "ethereum");
            assert!(result.code.is_none());
        }
    }

    // Error Messages
    mod error_messages {
        use super::*;

        #[test]
        fn provides_helpful_evm_error() {
            let result = validate_address(Some("invalid"), "ethereum");
            let error = result.error.unwrap();
            assert!(error.contains("0x"));
            assert!(error.contains("40"));
        }

        #[test]
        fn provides_helpful_solana_error() {
            let result = validate_address(Some("short"), "solana");
            let error = result.error.unwrap();
            assert!(error.contains("Base58"));
            assert!(error.contains("32-44"));
        }

        #[test]
        fn provides_helpful_missing_error() {
            let result = validate_address(Some(""), "ethereum");
            let error = result.error.unwrap();
            assert!(error.contains("required"));
        }
    }
}

// =================== Date Range Tests ===================

mod date_range {
    use chrono::{Duration, Utc};

    #[test]
    fn format_is_yyyy_mm_dd() {
        let now = Utc::now();
        let date_str = now.format("%Y-%m-%d").to_string();
        let re = regex::Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap();
        assert!(re.is_match(&date_str));
    }

    #[test]
    fn calculates_7_days_correctly() {
        let days = 7;
        let now = Utc::now();
        let from = now - Duration::days(days);
        
        let from_date = from.date_naive();
        let to_date = now.date_naive();
        
        let diff = (to_date - from_date).num_days();
        assert_eq!(diff, days);
    }

    #[test]
    fn calculates_30_days_correctly() {
        let days = 30;
        let now = Utc::now();
        let from = now - Duration::days(days);
        
        let from_date = from.date_naive();
        let to_date = now.date_naive();
        
        let diff = (to_date - from_date).num_days();
        assert_eq!(diff, days);
    }

    #[test]
    fn calculates_90_days_correctly() {
        let days = 90;
        let now = Utc::now();
        let from = now - Duration::days(days);
        
        let from_date = from.date_naive();
        let to_date = now.date_naive();
        
        let diff = (to_date - from_date).num_days();
        assert_eq!(diff, days);
    }

    #[test]
    fn calculates_365_days_correctly() {
        let days = 365;
        let now = Utc::now();
        let from = now - Duration::days(days);
        
        let from_date = from.date_naive();
        let to_date = now.date_naive();
        
        let diff = (to_date - from_date).num_days();
        assert_eq!(diff, days);
    }

    #[test]
    fn handles_zero_days() {
        let days = 0;
        let now = Utc::now();
        let from = now - Duration::days(days);
        
        let from_str = from.format("%Y-%m-%d").to_string();
        let to_str = now.format("%Y-%m-%d").to_string();
        
        assert_eq!(from_str, to_str);
    }
}

// =================== Error Code Tests ===================

mod error_codes {
    use super::*;

    mod status_mapping {
        use super::*;

        #[test]
        fn maps_400_to_invalid_params() {
            assert_eq!(status_to_error_code(400, "Bad request"), ErrorCode::InvalidParams);
        }

        #[test]
        fn maps_400_address_to_invalid_address() {
            assert_eq!(status_to_error_code(400, "Invalid address"), ErrorCode::InvalidAddress);
        }

        #[test]
        fn maps_400_token_to_invalid_token() {
            assert_eq!(status_to_error_code(400, "Invalid token"), ErrorCode::InvalidToken);
        }

        #[test]
        fn maps_400_chain_to_invalid_chain() {
            assert_eq!(status_to_error_code(400, "Unsupported chain"), ErrorCode::InvalidChain);
        }

        #[test]
        fn maps_401_to_unauthorized() {
            assert_eq!(status_to_error_code(401, "Unauthorized"), ErrorCode::Unauthorized);
        }

        #[test]
        fn maps_403_to_forbidden() {
            assert_eq!(status_to_error_code(403, "Forbidden"), ErrorCode::Forbidden);
        }

        #[test]
        fn maps_403_credits_to_credits_exhausted() {
            assert_eq!(status_to_error_code(403, "Insufficient credits"), ErrorCode::CreditsExhausted);
        }

        #[test]
        fn maps_404_to_not_found() {
            assert_eq!(status_to_error_code(404, "Not found"), ErrorCode::NotFound);
        }

        #[test]
        fn maps_404_token_to_token_not_found() {
            assert_eq!(status_to_error_code(404, "Token not found"), ErrorCode::TokenNotFound);
        }

        #[test]
        fn maps_404_address_to_address_not_found() {
            assert_eq!(status_to_error_code(404, "Address not found"), ErrorCode::AddressNotFound);
        }

        #[test]
        fn maps_404_wallet_to_address_not_found() {
            assert_eq!(status_to_error_code(404, "Wallet not found"), ErrorCode::AddressNotFound);
        }

        #[test]
        fn maps_422_to_invalid_params() {
            assert_eq!(status_to_error_code(422, "Validation error"), ErrorCode::InvalidParams);
        }

        #[test]
        fn maps_422_field_not_recognized_to_unsupported_filter() {
            assert_eq!(
                status_to_error_code(422, "Field 'x' is not recognized"),
                ErrorCode::UnsupportedFilter
            );
        }

        #[test]
        fn maps_429_to_rate_limited() {
            assert_eq!(status_to_error_code(429, "Rate limited"), ErrorCode::RateLimited);
        }

        #[test]
        fn maps_500_to_server_error() {
            assert_eq!(status_to_error_code(500, "Internal error"), ErrorCode::ServerError);
        }

        #[test]
        fn maps_502_to_server_error() {
            assert_eq!(status_to_error_code(502, "Bad gateway"), ErrorCode::ServerError);
        }

        #[test]
        fn maps_503_to_service_unavailable() {
            assert_eq!(status_to_error_code(503, "Service unavailable"), ErrorCode::ServiceUnavailable);
        }

        #[test]
        fn maps_504_to_timeout() {
            assert_eq!(status_to_error_code(504, "Gateway timeout"), ErrorCode::Timeout);
        }

        #[test]
        fn maps_5xx_to_server_error() {
            assert_eq!(status_to_error_code(505, "HTTP error"), ErrorCode::ServerError);
            assert_eq!(status_to_error_code(599, "Unknown error"), ErrorCode::ServerError);
        }

        #[test]
        fn maps_4xx_to_invalid_params() {
            assert_eq!(status_to_error_code(418, "I'm a teapot"), ErrorCode::InvalidParams);
        }

        #[test]
        fn maps_2xx_to_unknown() {
            assert_eq!(status_to_error_code(200, "OK"), ErrorCode::Unknown);
        }
    }

    mod nansen_error {
        use super::*;

        #[test]
        fn creates_with_message_and_code() {
            let error = NansenError::new("Test", ErrorCode::InvalidAddress);
            assert_eq!(error.message, "Test");
            assert_eq!(error.code, ErrorCode::InvalidAddress);
        }

        #[test]
        fn defaults_status_to_none() {
            let error = NansenError::new("Test", ErrorCode::Unknown);
            assert!(error.status.is_none());
        }

        #[test]
        fn defaults_data_to_none() {
            let error = NansenError::new("Test", ErrorCode::Unknown);
            assert!(error.data.is_none());
        }

        #[test]
        fn with_status_sets_status() {
            let error = NansenError::new("Test", ErrorCode::RateLimited).with_status(429);
            assert_eq!(error.status, Some(429));
        }

        #[test]
        fn with_data_sets_data() {
            let data = json!({"retry_after": 60});
            let error = NansenError::new("Test", ErrorCode::RateLimited).with_data(data.clone());
            assert_eq!(error.data, Some(data));
        }

        #[test]
        fn to_json_includes_all_fields() {
            let error = NansenError::new("Test", ErrorCode::RateLimited)
                .with_status(429)
                .with_data(json!({"retry_after": 60}));
            
            let json = error.to_json();
            assert_eq!(json["success"], false);
            assert_eq!(json["error"], "Test");
            assert_eq!(json["code"], "RATE_LIMITED");
            assert_eq!(json["status"], 429);
            assert_eq!(json["details"]["retry_after"], 60);
        }

        #[test]
        fn display_shows_message() {
            let error = NansenError::new("My error message", ErrorCode::Unknown);
            assert_eq!(format!("{}", error), "My error message");
        }
    }

    mod error_code_enum {
        use super::*;

        #[test]
        fn default_is_unknown() {
            assert_eq!(ErrorCode::default(), ErrorCode::Unknown);
        }

        #[test]
        fn display_unauthorized() {
            assert_eq!(ErrorCode::Unauthorized.to_string(), "UNAUTHORIZED");
        }

        #[test]
        fn display_forbidden() {
            assert_eq!(ErrorCode::Forbidden.to_string(), "FORBIDDEN");
        }

        #[test]
        fn display_credits_exhausted() {
            assert_eq!(ErrorCode::CreditsExhausted.to_string(), "CREDITS_EXHAUSTED");
        }

        #[test]
        fn display_rate_limited() {
            assert_eq!(ErrorCode::RateLimited.to_string(), "RATE_LIMITED");
        }

        #[test]
        fn display_invalid_address() {
            assert_eq!(ErrorCode::InvalidAddress.to_string(), "INVALID_ADDRESS");
        }

        #[test]
        fn display_invalid_token() {
            assert_eq!(ErrorCode::InvalidToken.to_string(), "INVALID_TOKEN");
        }

        #[test]
        fn display_invalid_chain() {
            assert_eq!(ErrorCode::InvalidChain.to_string(), "INVALID_CHAIN");
        }

        #[test]
        fn display_invalid_params() {
            assert_eq!(ErrorCode::InvalidParams.to_string(), "INVALID_PARAMS");
        }

        #[test]
        fn display_missing_param() {
            assert_eq!(ErrorCode::MissingParam.to_string(), "MISSING_PARAM");
        }

        #[test]
        fn display_unsupported_filter() {
            assert_eq!(ErrorCode::UnsupportedFilter.to_string(), "UNSUPPORTED_FILTER");
        }

        #[test]
        fn display_not_found() {
            assert_eq!(ErrorCode::NotFound.to_string(), "NOT_FOUND");
        }

        #[test]
        fn display_token_not_found() {
            assert_eq!(ErrorCode::TokenNotFound.to_string(), "TOKEN_NOT_FOUND");
        }

        #[test]
        fn display_address_not_found() {
            assert_eq!(ErrorCode::AddressNotFound.to_string(), "ADDRESS_NOT_FOUND");
        }

        #[test]
        fn display_server_error() {
            assert_eq!(ErrorCode::ServerError.to_string(), "SERVER_ERROR");
        }

        #[test]
        fn display_service_unavailable() {
            assert_eq!(ErrorCode::ServiceUnavailable.to_string(), "SERVICE_UNAVAILABLE");
        }

        #[test]
        fn display_network_error() {
            assert_eq!(ErrorCode::NetworkError.to_string(), "NETWORK_ERROR");
        }

        #[test]
        fn display_timeout() {
            assert_eq!(ErrorCode::Timeout.to_string(), "TIMEOUT");
        }

        #[test]
        fn display_unknown() {
            assert_eq!(ErrorCode::Unknown.to_string(), "UNKNOWN");
        }
    }
}
