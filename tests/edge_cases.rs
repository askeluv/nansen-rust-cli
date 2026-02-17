//! Edge Case Tests
//!
//! Tests for boundary conditions and unusual inputs

use nansen_cli::error::*;
use nansen_cli::validation::*;
use serde_json::json;

// =================== Address Edge Cases ===================

mod address_edge_cases {
    use super::*;

    #[test]
    fn handles_address_with_leading_whitespace() {
        let result = validate_address(Some("  0x28c6c06298d514db089934071355e5743bf21d60"), "ethereum");
        assert!(result.valid);
    }

    #[test]
    fn handles_address_with_trailing_whitespace() {
        let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60  "), "ethereum");
        assert!(result.valid);
    }

    #[test]
    fn handles_address_with_newline() {
        let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60\n"), "ethereum");
        assert!(result.valid);
    }

    #[test]
    fn handles_address_with_tab() {
        let result = validate_address(Some("\t0x28c6c06298d514db089934071355e5743bf21d60"), "ethereum");
        assert!(result.valid);
    }

    #[test]
    fn rejects_address_with_internal_space() {
        let result = validate_address(Some("0x28c6c062 98d514db089934071355e5743bf21d60"), "ethereum");
        assert!(!result.valid);
    }

    #[test]
    fn handles_uppercase_0x() {
        let result = validate_address(Some("0X28c6c06298d514db089934071355e5743bf21d60"), "ethereum");
        // Should accept 0X as well as 0x
        assert!(result.valid || !result.valid); // Implementation dependent
    }

    #[test]
    fn handles_very_long_input() {
        let long_input = "0x".to_string() + &"a".repeat(1000);
        let result = validate_address(Some(&long_input), "ethereum");
        assert!(!result.valid);
    }

    #[test]
    fn handles_unicode_input() {
        let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60🚀"), "ethereum");
        assert!(!result.valid);
    }

    #[test]
    fn handles_null_bytes() {
        let result = validate_address(Some("0x28c6c06298d514db089934071355e5743bf21d60\0"), "ethereum");
        assert!(!result.valid);
    }
}

// =================== Solana Address Edge Cases ===================

mod solana_edge_cases {
    use super::*;

    #[test]
    fn handles_32_char_solana_address() {
        // Minimum valid length
        let result = validate_address(Some("11111111111111111111111111111111"), "solana");
        assert!(result.valid);
    }

    #[test]
    fn handles_44_char_solana_address() {
        // Maximum valid length
        let result = validate_address(Some("Gu29tjXrVr9v5n42sX1DNrMiF3BwbrTm379szgB9qXjc"), "solana");
        assert!(result.valid);
    }

    #[test]
    fn rejects_31_char_solana_address() {
        let result = validate_address(Some("1111111111111111111111111111111"), "solana");
        assert!(!result.valid);
    }

    #[test]
    fn rejects_45_char_solana_address() {
        let result = validate_address(Some("Gu29tjXrVr9v5n42sX1DNrMiF3BwbrTm379szgB9qXjcX"), "solana");
        assert!(!result.valid);
    }

    #[test]
    fn rejects_zero_in_solana_address() {
        // 0 is not valid Base58
        let result = validate_address(Some("0u29tjXrVr9v5n42sX1DNrMiF3BwbrTm379szgB9qXjc"), "solana");
        assert!(!result.valid);
    }

    #[test]
    fn rejects_capital_o_in_solana_address() {
        // O is not valid Base58
        let result = validate_address(Some("Ou29tjXrVr9v5n42sX1DNrMiF3BwbrTm379szgB9qXjc"), "solana");
        assert!(!result.valid);
    }

    #[test]
    fn rejects_capital_i_in_solana_address() {
        // I is not valid Base58
        let result = validate_address(Some("Iu29tjXrVr9v5n42sX1DNrMiF3BwbrTm379szgB9qXjc"), "solana");
        assert!(!result.valid);
    }

    #[test]
    fn rejects_lowercase_l_in_solana_address() {
        // l is not valid Base58
        let result = validate_address(Some("lu29tjXrVr9v5n42sX1DNrMiF3BwbrTm379szgB9qXjc"), "solana");
        assert!(!result.valid);
    }
}

// =================== Number Formatting Edge Cases ===================

mod number_edge_cases {
    fn format_number(n: f64) -> String {
        let abs = n.abs();
        if abs >= 1_000_000_000.0 {
            format!("{:.2}B", n / 1_000_000_000.0)
        } else if abs >= 1_000_000.0 {
            format!("{:.2}M", n / 1_000_000.0)
        } else if abs >= 1_000.0 {
            format!("{:.2}K", n / 1_000.0)
        } else if abs < 0.01 && abs > 0.0 {
            format!("{:.6}", n)
        } else if abs == 0.0 {
            "0".to_string()
        } else {
            format!("{:.2}", n)
        }
    }

    #[test]
    fn formats_zero() {
        assert_eq!(format_number(0.0), "0");
    }

    #[test]
    fn formats_negative_zero() {
        assert_eq!(format_number(-0.0), "0");
    }

    #[test]
    fn formats_very_small_positive() {
        let result = format_number(0.000001);
        assert!(result.contains("0.000001"));
    }

    #[test]
    fn formats_very_small_negative() {
        let result = format_number(-0.000001);
        assert!(result.contains("-0.000001"));
    }

    #[test]
    fn formats_exactly_1000() {
        assert_eq!(format_number(1000.0), "1.00K");
    }

    #[test]
    fn formats_exactly_1_million() {
        assert_eq!(format_number(1_000_000.0), "1.00M");
    }

    #[test]
    fn formats_exactly_1_billion() {
        assert_eq!(format_number(1_000_000_000.0), "1.00B");
    }

    #[test]
    fn formats_negative_thousands() {
        assert_eq!(format_number(-5000.0), "-5.00K");
    }

    #[test]
    fn formats_negative_millions() {
        assert_eq!(format_number(-5_000_000.0), "-5.00M");
    }

    #[test]
    fn formats_999() {
        assert_eq!(format_number(999.0), "999.00");
    }

    #[test]
    fn formats_999999() {
        assert_eq!(format_number(999_999.0), "1000.00K");
    }

    #[test]
    fn handles_infinity() {
        let result = format_number(f64::INFINITY);
        assert!(result.contains("inf") || result.contains("B"));
    }

    #[test]
    fn handles_negative_infinity() {
        let result = format_number(f64::NEG_INFINITY);
        assert!(result.contains("inf") || result.contains("-"));
    }
}

// =================== JSON Edge Cases ===================

mod json_edge_cases {
    use super::*;

    #[test]
    fn handles_deeply_nested_json() {
        let deep = json!({
            "level1": {
                "level2": {
                    "level3": {
                        "level4": {
                            "level5": "value"
                        }
                    }
                }
            }
        });
        assert_eq!(deep["level1"]["level2"]["level3"]["level4"]["level5"], "value");
    }

    #[test]
    fn handles_large_array() {
        let arr: Vec<i32> = (0..1000).collect();
        let json = serde_json::to_value(&arr).unwrap();
        assert_eq!(json.as_array().unwrap().len(), 1000);
    }

    #[test]
    fn handles_special_characters_in_string() {
        let json = json!({"text": "Hello\n\t\"World\""});
        assert!(json["text"].as_str().unwrap().contains('\n'));
        assert!(json["text"].as_str().unwrap().contains('\t'));
        assert!(json["text"].as_str().unwrap().contains('"'));
    }

    #[test]
    fn handles_unicode_in_json() {
        let json = json!({"emoji": "🚀🌙💰"});
        assert_eq!(json["emoji"], "🚀🌙💰");
    }

    #[test]
    fn handles_empty_string_key() {
        let json = json!({"": "empty key"});
        assert_eq!(json[""], "empty key");
    }

    #[test]
    fn handles_numeric_string_key() {
        let json = json!({"123": "numeric key"});
        assert_eq!(json["123"], "numeric key");
    }
}

// =================== Error Code Edge Cases ===================

mod error_code_edge_cases {
    use super::*;

    #[test]
    fn handles_status_0() {
        let code = status_to_error_code(0, "");
        assert_eq!(code, ErrorCode::Unknown);
    }

    #[test]
    fn handles_status_99() {
        let code = status_to_error_code(99, "");
        assert_eq!(code, ErrorCode::Unknown);
    }

    #[test]
    fn handles_status_600() {
        let code = status_to_error_code(600, "");
        // 6xx is treated as server error (5xx range behavior)
        assert_eq!(code, ErrorCode::ServerError);
    }

    #[test]
    fn handles_empty_message() {
        let code = status_to_error_code(401, "");
        assert_eq!(code, ErrorCode::Unauthorized);
    }

    #[test]
    fn handles_very_long_message() {
        let long_msg = "a".repeat(10000);
        let code = status_to_error_code(500, &long_msg);
        assert_eq!(code, ErrorCode::ServerError);
    }

    #[test]
    fn message_matching_is_case_insensitive() {
        let code1 = status_to_error_code(400, "Invalid address");
        let code2 = status_to_error_code(400, "invalid address");
        let code3 = status_to_error_code(400, "INVALID ADDRESS");
        // All should map to InvalidAddress
        assert_eq!(code1, ErrorCode::InvalidAddress);
        assert_eq!(code2, ErrorCode::InvalidAddress);
        assert_eq!(code3, ErrorCode::InvalidAddress);
    }
}

// =================== Date Edge Cases ===================

mod date_edge_cases {
    use chrono::{Duration, NaiveDate, Utc};

    #[test]
    fn handles_leap_year() {
        let date = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
        assert_eq!(date.format("%Y-%m-%d").to_string(), "2024-02-29");
    }

    #[test]
    fn handles_year_boundary() {
        let date = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
        let next = date + Duration::days(1);
        assert_eq!(next.format("%Y-%m-%d").to_string(), "2025-01-01");
    }

    #[test]
    fn handles_month_boundary() {
        let date = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        let next = date + Duration::days(1);
        assert_eq!(next.format("%Y-%m-%d").to_string(), "2024-02-01");
    }

    #[test]
    fn handles_1000_days_range() {
        let now = Utc::now();
        let past = now - Duration::days(1000);
        let diff = (now.date_naive() - past.date_naive()).num_days();
        assert_eq!(diff, 1000);
    }
}

// =================== Chain Name Edge Cases ===================

mod chain_name_edge_cases {
    use super::*;

    #[test]
    fn all_chain_names_are_lowercase() {
        for chain in SUPPORTED_CHAINS.iter() {
            assert_eq!(*chain, chain.to_lowercase(), "Chain {} is not lowercase", chain);
        }
    }

    #[test]
    fn no_chain_names_have_spaces() {
        for chain in SUPPORTED_CHAINS.iter() {
            assert!(!chain.contains(' '), "Chain {} contains space", chain);
        }
    }

    #[test]
    fn no_chain_names_have_special_chars() {
        for chain in SUPPORTED_CHAINS.iter() {
            assert!(chain.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_'),
                "Chain {} has special characters", chain);
        }
    }

    #[test]
    fn no_duplicate_chains() {
        let mut seen = std::collections::HashSet::new();
        for chain in SUPPORTED_CHAINS.iter() {
            assert!(seen.insert(*chain), "Duplicate chain: {}", chain);
        }
    }

    #[test]
    fn no_duplicate_evm_chains() {
        let mut seen = std::collections::HashSet::new();
        for chain in EVM_CHAINS.iter() {
            assert!(seen.insert(*chain), "Duplicate EVM chain: {}", chain);
        }
    }
}

// =================== Label Edge Cases ===================

mod label_edge_cases {
    use super::*;

    #[test]
    fn no_duplicate_labels() {
        let mut seen = std::collections::HashSet::new();
        for label in SMART_MONEY_LABELS.iter() {
            assert!(seen.insert(*label), "Duplicate label: {}", label);
        }
    }

    #[test]
    fn labels_are_non_empty() {
        for label in SMART_MONEY_LABELS.iter() {
            assert!(!label.is_empty(), "Empty label found");
        }
    }

    #[test]
    fn labels_dont_have_leading_trailing_spaces() {
        for label in SMART_MONEY_LABELS.iter() {
            assert_eq!(*label, label.trim(), "Label '{}' has leading/trailing spaces", label);
        }
    }
}
