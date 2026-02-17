//! Address and parameter validation utilities

use crate::error::{ErrorCode, NansenError, Result};
use regex::Regex;
use std::sync::LazyLock;

/// EVM address pattern: 0x followed by 40 hex chars
static EVM_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^0x[a-fA-F0-9]{40}$").unwrap()
});

/// Solana address pattern: Base58, 32-44 chars (no 0, O, I, l)
static SOLANA_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[1-9A-HJ-NP-Za-km-z]{32,44}$").unwrap()
});

/// Bitcoin address pattern
static BITCOIN_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(1|3|bc1)[a-zA-HJ-NP-Z0-9]{25,62}$").unwrap()
});

/// EVM-compatible chains
pub const EVM_CHAINS: &[&str] = &[
    "ethereum", "arbitrum", "base", "bnb", "polygon", "optimism",
    "avalanche", "linea", "scroll", "mantle", "ronin",
    "sei", "plasma", "sonic", "monad", "hyperevm", "iotaevm"
];

/// All supported chains
pub const SUPPORTED_CHAINS: &[&str] = &[
    "ethereum", "solana", "base", "bnb", "arbitrum",
    "polygon", "optimism", "avalanche", "linea", "scroll",
    "zksync", "mantle", "ronin", "sei", "plasma",
    "sonic", "unichain", "monad", "hyperevm", "iotaevm"
];

/// Smart money labels
pub const SMART_MONEY_LABELS: &[&str] = &[
    "Fund",
    "Smart Trader",
    "30D Smart Trader",
    "90D Smart Trader",
    "180D Smart Trader",
    "Smart HL Perps Trader",
];

/// Validation result with optional error details
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub valid: bool,
    pub error: Option<String>,
    pub code: Option<ErrorCode>,
}

impl ValidationResult {
    pub fn ok() -> Self {
        Self {
            valid: true,
            error: None,
            code: None,
        }
    }

    pub fn err(error: impl Into<String>, code: ErrorCode) -> Self {
        Self {
            valid: false,
            error: Some(error.into()),
            code: Some(code),
        }
    }
}

/// Validate address format for a given chain
pub fn validate_address(address: Option<&str>, chain: &str) -> ValidationResult {
    let address = match address {
        Some(a) if !a.trim().is_empty() => a.trim(),
        _ => return ValidationResult::err("Address is required", ErrorCode::MissingParam),
    };

    if EVM_CHAINS.contains(&chain) {
        if !EVM_PATTERN.is_match(address) {
            return ValidationResult::err(
                "Invalid EVM address format. Expected 0x followed by 40 hex characters.",
                ErrorCode::InvalidAddress,
            );
        }
    } else if chain == "solana" {
        if !SOLANA_PATTERN.is_match(address) {
            return ValidationResult::err(
                "Invalid Solana address format. Expected Base58 string (32-44 chars).",
                ErrorCode::InvalidAddress,
            );
        }
    } else if chain == "bitcoin" {
        if !BITCOIN_PATTERN.is_match(address) {
            return ValidationResult::err(
                "Invalid Bitcoin address format.",
                ErrorCode::InvalidAddress,
            );
        }
    }
    // For unknown chains, allow any non-empty string (API will validate)

    ValidationResult::ok()
}

/// Validate token address (same rules as wallet address)
pub fn validate_token_address(address: Option<&str>, chain: &str) -> ValidationResult {
    validate_address(address, chain)
}

/// Validate address and return Result for use in API methods
pub fn require_valid_address(address: &str, chain: &str) -> Result<()> {
    let result = validate_address(Some(address), chain);
    if result.valid {
        Ok(())
    } else {
        Err(NansenError::new(
            result.error.unwrap_or_else(|| "Invalid address".to_string()),
            result.code.unwrap_or(ErrorCode::InvalidAddress),
        ))
    }
}

/// Validate token address and return Result
pub fn require_valid_token(address: &str, chain: &str) -> Result<()> {
    require_valid_address(address, chain)
}

#[cfg(test)]
mod tests {
    use super::*;

    // =================== EVM Address Tests ===================

    #[test]
    fn should_accept_valid_evm_addresses() {
        let valid_addresses = [
            "0x28c6c06298d514db089934071355e5743bf21d60",
            "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045",
            "0x0000000000000000000000000000000000000000",
            "0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        ];

        for chain in EVM_CHAINS {
            for address in &valid_addresses {
                let result = validate_address(Some(address), chain);
                assert!(result.valid, "Address {} should be valid for chain {}", address, chain);
                assert!(result.error.is_none());
            }
        }
    }

    #[test]
    fn should_reject_evm_addresses_without_0x_prefix() {
        let result = validate_address(
            Some("28c6c06298d514db089934071355e5743bf21d60"),
            "ethereum"
        );
        assert!(!result.valid);
        assert!(result.error.unwrap().contains("Invalid EVM address"));
    }

    #[test]
    fn should_reject_evm_addresses_with_wrong_length() {
        let short_address = "0x28c6c06298d514db089934071355e5743bf21d6"; // 39 chars
        let long_address = "0x28c6c06298d514db089934071355e5743bf21d600"; // 41 chars

        assert!(!validate_address(Some(short_address), "ethereum").valid);
        assert!(!validate_address(Some(long_address), "ethereum").valid);
    }

    #[test]
    fn should_reject_evm_addresses_with_invalid_characters() {
        let result = validate_address(
            Some("0x28c6c06298d514db089934071355e5743bf21dGG"),
            "ethereum"
        );
        assert!(!result.valid);
    }

    #[test]
    fn should_reject_empty_or_null_addresses() {
        assert!(!validate_address(Some(""), "ethereum").valid);
        assert!(!validate_address(None, "ethereum").valid);
        assert!(!validate_address(Some("   "), "ethereum").valid);
    }

    #[test]
    fn should_trim_whitespace_from_addresses() {
        let result = validate_address(
            Some("  0x28c6c06298d514db089934071355e5743bf21d60  "),
            "ethereum"
        );
        assert!(result.valid);
    }

    // =================== Solana Address Tests ===================

    #[test]
    fn should_accept_valid_solana_addresses() {
        let valid_addresses = [
            "Gu29tjXrVr9v5n42sX1DNrMiF3BwbrTm379szgB9qXjc",
            "So11111111111111111111111111111111111111112",
            "9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM",
        ];

        for address in &valid_addresses {
            let result = validate_address(Some(address), "solana");
            assert!(result.valid, "Solana address {} should be valid", address);
        }
    }

    #[test]
    fn should_reject_solana_addresses_that_are_too_short() {
        let result = validate_address(Some("abc123"), "solana");
        assert!(!result.valid);
        assert!(result.error.unwrap().contains("Invalid Solana address"));
    }

    #[test]
    fn should_reject_solana_addresses_with_invalid_base58_characters() {
        // 0, O, I, l are not valid Base58 characters
        let result = validate_address(
            Some("0o1lIGu29tjXrVr9v5n42sX1DNrMiF3BwbrTm379szg"),
            "solana"
        );
        assert!(!result.valid);
    }

    // =================== Token Address Tests ===================

    #[test]
    fn token_validation_should_use_same_rules_as_wallet_validation() {
        let solana_token = "So11111111111111111111111111111111111111112";
        let eth_token = "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2";

        assert!(validate_token_address(Some(solana_token), "solana").valid);
        assert!(validate_token_address(Some(eth_token), "ethereum").valid);
    }

    // =================== Unknown Chains ===================

    #[test]
    fn should_allow_any_non_empty_string_for_unknown_chains() {
        let result = validate_address(Some("any-address-format"), "unknown-chain");
        assert!(result.valid);
    }

    // =================== Error Codes ===================

    #[test]
    fn should_return_invalid_address_code_for_bad_evm_address() {
        let result = validate_address(Some("invalid"), "ethereum");
        assert!(!result.valid);
        assert_eq!(result.code, Some(ErrorCode::InvalidAddress));
    }

    #[test]
    fn should_return_invalid_address_code_for_bad_solana_address() {
        let result = validate_address(Some("short"), "solana");
        assert!(!result.valid);
        assert_eq!(result.code, Some(ErrorCode::InvalidAddress));
    }

    #[test]
    fn should_return_missing_param_code_for_empty_address() {
        let result = validate_address(Some(""), "ethereum");
        assert!(!result.valid);
        assert_eq!(result.code, Some(ErrorCode::MissingParam));
    }

    #[test]
    fn should_return_missing_param_code_for_null_address() {
        let result = validate_address(None, "ethereum");
        assert!(!result.valid);
        assert_eq!(result.code, Some(ErrorCode::MissingParam));
    }

    #[test]
    fn should_not_include_code_for_valid_addresses() {
        let result = validate_address(
            Some("0x28c6c06298d514db089934071355e5743bf21d60"),
            "ethereum"
        );
        assert!(result.valid);
        assert!(result.code.is_none());
    }

    // =================== Error Messages ===================

    #[test]
    fn should_provide_helpful_error_for_invalid_evm_address() {
        let result = validate_address(Some("invalid"), "ethereum");
        let error = result.error.unwrap();
        assert!(error.contains("0x"));
        assert!(error.contains("40"));
    }

    #[test]
    fn should_provide_helpful_error_for_invalid_solana_address() {
        let result = validate_address(Some("short"), "solana");
        let error = result.error.unwrap();
        assert!(error.contains("Base58"));
        assert!(error.contains("32-44"));
    }

    #[test]
    fn should_provide_helpful_error_for_missing_address() {
        let result = validate_address(Some(""), "ethereum");
        let error = result.error.unwrap();
        assert!(error.contains("required"));
    }

    // =================== Constants Tests ===================

    #[test]
    fn supported_chains_should_include_major_chains() {
        assert!(SUPPORTED_CHAINS.contains(&"ethereum"));
        assert!(SUPPORTED_CHAINS.contains(&"solana"));
        assert!(SUPPORTED_CHAINS.contains(&"base"));
        assert!(SUPPORTED_CHAINS.len() >= 20);
    }

    #[test]
    fn smart_money_labels_should_include_expected_labels() {
        assert!(SMART_MONEY_LABELS.contains(&"Fund"));
        assert!(SMART_MONEY_LABELS.contains(&"Smart Trader"));
        assert!(SMART_MONEY_LABELS.len() >= 6);
    }

    // =================== require_valid_address Tests ===================

    #[test]
    fn require_valid_address_should_return_ok_for_valid() {
        let result = require_valid_address(
            "0x28c6c06298d514db089934071355e5743bf21d60",
            "ethereum"
        );
        assert!(result.is_ok());
    }

    #[test]
    fn require_valid_address_should_return_err_for_invalid() {
        let result = require_valid_address("invalid", "ethereum");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.code, ErrorCode::InvalidAddress);
    }
}
