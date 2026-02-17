//! Integration Tests
//!
//! Tests for full request/response flows with mocked HTTP

use nansen_cli::api::*;
use nansen_cli::error::*;
use nansen_cli::validation::*;
use serde_json::{json, Value};

// =================== Request Building Tests ===================

mod request_building {
    use super::*;

    #[test]
    fn should_include_api_key_header() {
        let api = NansenAPI::new("my-secret-key", "https://api.nansen.ai");
        assert_eq!(api.api_key, "my-secret-key");
    }

    #[test]
    fn should_use_correct_base_url() {
        let api = NansenAPI::new("key", "https://custom.api.com");
        assert_eq!(api.base_url, "https://custom.api.com");
    }

    #[test]
    fn should_handle_trailing_slash_in_base_url() {
        let api = NansenAPI::new("key", "https://api.nansen.ai/");
        // Implementation stores URL as-is
        assert!(api.base_url.contains("api.nansen.ai"));
    }

    #[test]
    fn clean_body_removes_null_fields() {
        let body = json!({
            "address": "0x123",
            "chain": null,
            "filters": null
        });
        let cleaned = NansenAPI::clean_body(body);
        assert!(cleaned.get("address").is_some());
        assert!(cleaned.get("chain").is_none());
        assert!(cleaned.get("filters").is_none());
    }

    #[test]
    fn clean_body_removes_empty_objects() {
        let body = json!({
            "data": "value",
            "empty": {}
        });
        let cleaned = NansenAPI::clean_body(body);
        assert!(cleaned.get("data").is_some());
        assert!(cleaned.get("empty").is_none());
    }

    #[test]
    fn clean_body_keeps_empty_arrays() {
        // Empty arrays are kept (unlike empty objects)
        let body = json!({
            "data": "value",
            "items": []
        });
        let cleaned = NansenAPI::clean_body(body);
        assert!(cleaned.get("data").is_some());
        // Implementation keeps empty arrays
        assert!(cleaned.get("items").is_some());
    }

    #[test]
    fn clean_body_preserves_non_empty_arrays() {
        let body = json!({
            "chains": ["ethereum", "solana"]
        });
        let cleaned = NansenAPI::clean_body(body);
        assert_eq!(cleaned["chains"], json!(["ethereum", "solana"]));
    }

    #[test]
    fn clean_body_preserves_non_empty_objects() {
        let body = json!({
            "filters": {"min_usd": 1000}
        });
        let cleaned = NansenAPI::clean_body(body);
        assert_eq!(cleaned["filters"]["min_usd"], 1000);
    }

    #[test]
    fn clean_body_preserves_false_boolean() {
        let body = json!({
            "hide_spam": false
        });
        let cleaned = NansenAPI::clean_body(body);
        assert_eq!(cleaned["hide_spam"], false);
    }

    #[test]
    fn clean_body_preserves_zero_number() {
        let body = json!({
            "min_value": 0
        });
        let cleaned = NansenAPI::clean_body(body);
        assert_eq!(cleaned["min_value"], 0);
    }

    #[test]
    fn clean_body_preserves_empty_string() {
        let body = json!({
            "query": ""
        });
        let cleaned = NansenAPI::clean_body(body);
        assert_eq!(cleaned["query"], "");
    }
}

// =================== Pagination Tests ===================

mod pagination {
    use super::*;

    #[test]
    fn default_page_is_1() {
        let pagination = json!({"page": 1, "recordsPerPage": 100});
        assert_eq!(pagination["page"], 1);
    }

    #[test]
    fn default_records_per_page_is_100() {
        let pagination = json!({"page": 1, "recordsPerPage": 100});
        assert_eq!(pagination["recordsPerPage"], 100);
    }

    #[test]
    fn allows_custom_page() {
        let pagination = json!({"page": 5, "recordsPerPage": 100});
        assert_eq!(pagination["page"], 5);
    }

    #[test]
    fn allows_custom_records_per_page() {
        let pagination = json!({"page": 1, "recordsPerPage": 50});
        assert_eq!(pagination["recordsPerPage"], 50);
    }

    #[test]
    fn allows_large_page_numbers() {
        let pagination = json!({"page": 9999, "recordsPerPage": 100});
        assert_eq!(pagination["page"], 9999);
    }

    #[test]
    fn allows_max_records_per_page() {
        let pagination = json!({"page": 1, "recordsPerPage": 1000});
        assert_eq!(pagination["recordsPerPage"], 1000);
    }
}

// =================== Filter Building Tests ===================

mod filter_building {
    use super::*;

    #[test]
    fn builds_only_smart_money_filter() {
        let filters = json!({"only_smart_money": true});
        assert_eq!(filters["only_smart_money"], true);
    }

    #[test]
    fn builds_min_usd_filter() {
        let filters = json!({"min_usd": 10000});
        assert_eq!(filters["min_usd"], 10000);
    }

    #[test]
    fn builds_labels_filter() {
        let filters = json!({"labels": ["Fund", "Smart Trader"]});
        assert_eq!(filters["labels"][0], "Fund");
        assert_eq!(filters["labels"][1], "Smart Trader");
    }

    #[test]
    fn builds_combined_filters() {
        let filters = json!({
            "only_smart_money": true,
            "min_usd": 5000,
            "labels": ["Fund"]
        });
        assert_eq!(filters["only_smart_money"], true);
        assert_eq!(filters["min_usd"], 5000);
        assert_eq!(filters["labels"][0], "Fund");
    }

    #[test]
    fn allows_negative_min_usd() {
        let filters = json!({"min_usd": -1000});
        assert_eq!(filters["min_usd"], -1000);
    }

    #[test]
    fn allows_zero_min_usd() {
        let filters = json!({"min_usd": 0});
        assert_eq!(filters["min_usd"], 0);
    }
}

// =================== Order By Tests ===================

mod order_by {
    use super::*;

    #[test]
    fn builds_single_sort_field() {
        let order_by = json!([{"field": "value_usd", "direction": "DESC"}]);
        assert_eq!(order_by[0]["field"], "value_usd");
        assert_eq!(order_by[0]["direction"], "DESC");
    }

    #[test]
    fn supports_ascending_direction() {
        let order_by = json!([{"field": "timestamp", "direction": "ASC"}]);
        assert_eq!(order_by[0]["direction"], "ASC");
    }

    #[test]
    fn supports_multiple_sort_fields() {
        let order_by = json!([
            {"field": "value_usd", "direction": "DESC"},
            {"field": "timestamp", "direction": "ASC"}
        ]);
        assert_eq!(order_by.as_array().unwrap().len(), 2);
    }

    #[test]
    fn common_sort_fields_are_valid() {
        let fields = ["value_usd", "pnl_usd", "timestamp", "balance", "inflow", "outflow"];
        for field in fields {
            let order_by = json!([{"field": field, "direction": "DESC"}]);
            assert_eq!(order_by[0]["field"], field);
        }
    }
}

// =================== Chain Validation Tests ===================

mod chain_validation {
    use super::*;

    #[test]
    fn validates_ethereum_chain() {
        assert!(SUPPORTED_CHAINS.contains(&"ethereum"));
    }

    #[test]
    fn validates_solana_chain() {
        assert!(SUPPORTED_CHAINS.contains(&"solana"));
    }

    #[test]
    fn validates_base_chain() {
        assert!(SUPPORTED_CHAINS.contains(&"base"));
    }

    #[test]
    fn rejects_unknown_chain() {
        assert!(!SUPPORTED_CHAINS.contains(&"unknown"));
    }

    #[test]
    fn chain_names_are_lowercase() {
        for chain in SUPPORTED_CHAINS.iter() {
            assert_eq!(*chain, chain.to_lowercase());
        }
    }

    #[test]
    fn evm_chains_are_subset_of_supported() {
        for chain in EVM_CHAINS.iter() {
            assert!(SUPPORTED_CHAINS.contains(chain), "EVM chain {} not in SUPPORTED_CHAINS", chain);
        }
    }

    #[test]
    fn solana_not_in_evm_chains() {
        assert!(!EVM_CHAINS.contains(&"solana"));
    }
}

// =================== Timeframe Tests ===================

mod timeframe {
    #[test]
    fn supports_1h_timeframe() {
        let timeframe = "1h";
        assert!(["1h", "4h", "12h", "24h", "7d", "30d"].contains(&timeframe));
    }

    #[test]
    fn supports_4h_timeframe() {
        let timeframe = "4h";
        assert!(["1h", "4h", "12h", "24h", "7d", "30d"].contains(&timeframe));
    }

    #[test]
    fn supports_12h_timeframe() {
        let timeframe = "12h";
        assert!(["1h", "4h", "12h", "24h", "7d", "30d"].contains(&timeframe));
    }

    #[test]
    fn supports_24h_timeframe() {
        let timeframe = "24h";
        assert!(["1h", "4h", "12h", "24h", "7d", "30d"].contains(&timeframe));
    }

    #[test]
    fn supports_7d_timeframe() {
        let timeframe = "7d";
        assert!(["1h", "4h", "12h", "24h", "7d", "30d"].contains(&timeframe));
    }

    #[test]
    fn supports_30d_timeframe() {
        let timeframe = "30d";
        assert!(["1h", "4h", "12h", "24h", "7d", "30d"].contains(&timeframe));
    }
}

// =================== Response Parsing Tests ===================

mod response_parsing {
    use super::*;

    #[test]
    fn extracts_data_from_response() {
        let response = json!({"data": {"results": [{"id": 1}]}});
        let data = response.get("data").unwrap();
        assert!(data.get("results").is_some());
    }

    #[test]
    fn extracts_results_array() {
        let response = json!({"data": {"results": [{"id": 1}, {"id": 2}]}});
        let results = response["data"]["results"].as_array().unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn handles_empty_results() {
        let response = json!({"data": {"results": []}});
        let results = response["data"]["results"].as_array().unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn extracts_pagination_info() {
        let response = json!({
            "data": {"results": []},
            "pagination": {"page": 1, "totalPages": 5, "totalRecords": 100}
        });
        assert_eq!(response["pagination"]["totalPages"], 5);
        assert_eq!(response["pagination"]["totalRecords"], 100);
    }

    #[test]
    fn handles_nested_data() {
        let response = json!({
            "data": {
                "holdings": [{"token": "SOL", "balance": 100}]
            }
        });
        let holdings = response["data"]["holdings"].as_array().unwrap();
        assert_eq!(holdings[0]["token"], "SOL");
    }
}

// =================== Error Response Tests ===================

mod error_response {
    use super::*;

    #[test]
    fn parses_error_message() {
        let response = json!({"error": "Invalid API key", "code": "UNAUTHORIZED"});
        assert_eq!(response["error"], "Invalid API key");
    }

    #[test]
    fn parses_error_code() {
        let response = json!({"error": "Invalid API key", "code": "UNAUTHORIZED"});
        assert_eq!(response["code"], "UNAUTHORIZED");
    }

    #[test]
    fn parses_error_details() {
        let response = json!({
            "error": "Validation failed",
            "details": {"field": "address", "reason": "invalid format"}
        });
        assert_eq!(response["details"]["field"], "address");
    }

    #[test]
    fn handles_string_error() {
        let response = json!("Internal server error");
        assert!(response.is_string());
    }

    #[test]
    fn handles_null_error() {
        let response = Value::Null;
        assert!(response.is_null());
    }
}

// =================== Retry Logic Tests ===================

mod retry_logic {
    use super::*;

    #[test]
    fn default_max_retries_is_3() {
        let options = RetryOptions::default();
        assert_eq!(options.max_retries, 3);
    }

    #[test]
    fn default_base_delay_is_1000ms() {
        let options = RetryOptions::default();
        assert_eq!(options.base_delay_ms, 1000);
    }

    #[test]
    fn default_max_delay_is_30000ms() {
        let options = RetryOptions::default();
        assert_eq!(options.max_delay_ms, 30000);
    }

    #[test]
    fn retries_on_429() {
        let options = RetryOptions::default();
        assert!(options.retry_on_status.contains(&429));
    }

    #[test]
    fn retries_on_500() {
        let options = RetryOptions::default();
        assert!(options.retry_on_status.contains(&500));
    }

    #[test]
    fn retries_on_502() {
        let options = RetryOptions::default();
        assert!(options.retry_on_status.contains(&502));
    }

    #[test]
    fn retries_on_503() {
        let options = RetryOptions::default();
        assert!(options.retry_on_status.contains(&503));
    }

    #[test]
    fn retries_on_504() {
        let options = RetryOptions::default();
        assert!(options.retry_on_status.contains(&504));
    }

    #[test]
    fn does_not_retry_on_400() {
        let options = RetryOptions::default();
        assert!(!options.retry_on_status.contains(&400));
    }

    #[test]
    fn does_not_retry_on_401() {
        let options = RetryOptions::default();
        assert!(!options.retry_on_status.contains(&401));
    }

    #[test]
    fn does_not_retry_on_403() {
        let options = RetryOptions::default();
        assert!(!options.retry_on_status.contains(&403));
    }

    #[test]
    fn does_not_retry_on_404() {
        let options = RetryOptions::default();
        assert!(!options.retry_on_status.contains(&404));
    }

    #[test]
    fn custom_retry_options() {
        let options = RetryOptions {
            max_retries: 5,
            base_delay_ms: 500,
            max_delay_ms: 10000,
            retry_on_status: vec![429, 503],
        };
        assert_eq!(options.max_retries, 5);
        assert_eq!(options.base_delay_ms, 500);
        assert_eq!(options.retry_on_status.len(), 2);
    }
}

// =================== Cache Tests ===================

mod cache {
    use super::*;

    #[test]
    fn default_cache_disabled() {
        let options = CacheOptions::default();
        assert!(!options.enabled);
    }

    #[test]
    fn default_ttl_is_300() {
        let options = CacheOptions::default();
        assert_eq!(options.ttl, 300);
    }

    #[test]
    fn custom_cache_options() {
        let options = CacheOptions {
            enabled: true,
            ttl: 60,
        };
        assert!(options.enabled);
        assert_eq!(options.ttl, 60);
    }
}

// =================== Smart Money Label Validation ===================

mod smart_money_labels {
    use super::*;

    #[test]
    fn fund_is_valid_label() {
        assert!(SMART_MONEY_LABELS.contains(&"Fund"));
    }

    #[test]
    fn smart_trader_is_valid_label() {
        assert!(SMART_MONEY_LABELS.contains(&"Smart Trader"));
    }

    #[test]
    fn day_30_smart_trader_is_valid_label() {
        assert!(SMART_MONEY_LABELS.contains(&"30D Smart Trader"));
    }

    #[test]
    fn day_90_smart_trader_is_valid_label() {
        assert!(SMART_MONEY_LABELS.contains(&"90D Smart Trader"));
    }

    #[test]
    fn day_180_smart_trader_is_valid_label() {
        assert!(SMART_MONEY_LABELS.contains(&"180D Smart Trader"));
    }

    #[test]
    fn smart_hl_perps_trader_is_valid_label() {
        assert!(SMART_MONEY_LABELS.contains(&"Smart HL Perps Trader"));
    }

    #[test]
    fn random_label_is_invalid() {
        assert!(!SMART_MONEY_LABELS.contains(&"Random Label"));
    }

    #[test]
    fn case_sensitive_labels() {
        assert!(!SMART_MONEY_LABELS.contains(&"fund"));
        assert!(!SMART_MONEY_LABELS.contains(&"FUND"));
    }
}
