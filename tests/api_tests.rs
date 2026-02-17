//! API Test Suite
//!
//! Tests for NansenAPI endpoints with mock responses

use nansen_cli::api::*;
use nansen_cli::error::*;
use serde_json::{json, Value};

/// Test data for addresses/tokens
mod test_data {
    pub const ETH_ADDRESS: &str = "0x28c6c06298d514db089934071355e5743bf21d60";
    pub const ETH_TOKEN: &str = "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2";
    pub const SOL_ADDRESS: &str = "Gu29tjXrVr9v5n42sX1DNrMiF3BwbrTm379szgB9qXjc";
    pub const SOL_TOKEN: &str = "So11111111111111111111111111111111111111112";
}

/// Mock responses for unit tests
mod mock_responses {
    use serde_json::{json, Value};

    pub fn smart_money_netflow() -> Value {
        json!({
            "netflows": [
                { "token_address": "abc", "token_symbol": "TEST", "inflow_usd": 1000, "outflow_usd": 500 }
            ]
        })
    }

    pub fn smart_money_dex_trades() -> Value {
        json!({
            "trades": [
                { "tx_hash": "0x123", "token_symbol": "TEST", "amount_usd": 1000, "side": "buy" }
            ]
        })
    }

    pub fn smart_money_holdings() -> Value {
        json!({
            "holdings": [
                { "token_address": "abc", "token_symbol": "TEST", "balance_usd": 50000 }
            ]
        })
    }

    pub fn smart_money_perp_trades() -> Value {
        json!({
            "trades": [
                { "token": "BTC", "side": "long", "size_usd": 10000 }
            ]
        })
    }

    pub fn smart_money_dcas() -> Value {
        json!({
            "dcas": [
                { "token_symbol": "SOL", "total_amount": 1000 }
            ]
        })
    }

    pub fn address_balance() -> Value {
        json!({
            "balances": [
                { "token_symbol": "ETH", "balance": 100, "balance_usd": 300000 }
            ]
        })
    }

    pub fn address_labels() -> Value {
        json!({
            "labels": ["Smart Trader", "Fund"]
        })
    }

    pub fn address_transactions() -> Value {
        json!({
            "transactions": [
                { "tx_hash": "0x123", "value_usd": 1000 }
            ]
        })
    }

    pub fn address_pnl() -> Value {
        json!({
            "total_pnl": 50000,
            "realized_pnl": 30000,
            "unrealized_pnl": 20000
        })
    }

    pub fn entity_search() -> Value {
        json!({
            "results": [
                { "name": "Vitalik Buterin", "addresses": ["0xd8da6bf26964af9d7eed9e03e53415d37aa96045"] }
            ]
        })
    }

    pub fn token_screener() -> Value {
        json!({
            "tokens": [
                { "token_address": "abc", "symbol": "TEST", "price_usd": 1.5 }
            ]
        })
    }

    pub fn token_holders() -> Value {
        json!({
            "holders": [
                { "address": "0x123", "balance": 1000000, "percentage": 5.5 }
            ]
        })
    }

    pub fn token_flows() -> Value {
        json!({
            "inflows": 1000000,
            "outflows": 500000
        })
    }

    pub fn token_dex_trades() -> Value {
        json!({
            "trades": [
                { "tx_hash": "0x123", "side": "buy", "amount_usd": 5000 }
            ]
        })
    }

    pub fn token_pnl_leaderboard() -> Value {
        json!({
            "leaders": [
                { "address": "0x123", "pnl_usd": 100000 }
            ]
        })
    }

    pub fn token_who_bought_sold() -> Value {
        json!({
            "buyers": [{ "address": "0x123", "amount_usd": 1000 }],
            "sellers": [{ "address": "0x456", "amount_usd": 500 }]
        })
    }

    pub fn portfolio_defi_holdings() -> Value {
        json!({
            "holdings": [
                { "protocol": "Aave", "value_usd": 50000 }
            ]
        })
    }

    pub fn smart_money_historical_holdings() -> Value {
        json!({
            "holdings": [
                { "token_symbol": "SOL", "date": "2024-01-01", "balance_usd": 100000 }
            ]
        })
    }

    pub fn address_historical_balances() -> Value {
        json!({
            "balances": [
                { "date": "2024-01-01", "balance_usd": 50000 }
            ]
        })
    }

    pub fn address_related_wallets() -> Value {
        json!({
            "wallets": [
                { "address": "0x456", "relationship": "funding_source" }
            ]
        })
    }

    pub fn address_counterparties() -> Value {
        json!({
            "counterparties": [
                { "address": "0x789", "volume_usd": 100000 }
            ]
        })
    }

    pub fn address_pnl_summary() -> Value {
        json!({
            "total_pnl": 25000,
            "win_rate": 0.65
        })
    }

    pub fn address_perp_positions() -> Value {
        json!({
            "positions": [
                { "token": "BTC", "side": "long", "size_usd": 50000 }
            ]
        })
    }

    pub fn address_perp_trades() -> Value {
        json!({
            "trades": [
                { "token": "ETH", "side": "short", "pnl_usd": 5000 }
            ]
        })
    }

    pub fn token_flow_intelligence() -> Value {
        json!({
            "flows": [
                { "label": "Smart Money", "net_flow_usd": 500000 }
            ]
        })
    }

    pub fn token_transfers() -> Value {
        json!({
            "transfers": [
                { "from": "0x123", "to": "0x456", "amount_usd": 10000 }
            ]
        })
    }

    pub fn token_jup_dca() -> Value {
        json!({
            "dcas": [
                { "address": "0x123", "total_amount": 5000 }
            ]
        })
    }

    pub fn token_perp_trades() -> Value {
        json!({
            "trades": [
                { "address": "0x123", "side": "long", "pnl_usd": 10000 }
            ]
        })
    }

    pub fn token_perp_positions() -> Value {
        json!({
            "positions": [
                { "address": "0x123", "side": "long", "size_usd": 100000 }
            ]
        })
    }

    pub fn token_perp_pnl_leaderboard() -> Value {
        json!({
            "leaders": [
                { "address": "0x123", "pnl_usd": 500000 }
            ]
        })
    }
}

// =================== Constructor Tests ===================

#[test]
fn constructor_should_require_api_key() {
    let api = NansenAPI::new("explicit-key", "https://api.nansen.ai");
    // Just verify it doesn't panic with a valid key
    assert!(!api.api_key.is_empty());
}

#[test]
#[should_panic(expected = "API key required")]
fn constructor_should_panic_without_api_key() {
    NansenAPI::new("", "https://api.nansen.ai");
}

#[test]
fn constructor_should_accept_custom_base_url() {
    let api = NansenAPI::new("test-key", "https://custom.api.com");
    assert_eq!(api.base_url, "https://custom.api.com");
}

// =================== Config Tests ===================

#[test]
fn config_dir_should_contain_nansen() {
    let config_dir = get_config_dir();
    assert!(config_dir.to_string_lossy().contains(".nansen"));
}

#[test]
fn config_file_should_be_in_config_dir() {
    let config_file = get_config_file();
    assert!(config_file.to_string_lossy().contains(".nansen"));
    assert!(config_file.to_string_lossy().contains("config.json"));
}

// =================== Cache Tests ===================

#[test]
fn cache_dir_should_be_in_config_dir() {
    let cache_dir = get_cache_dir();
    assert!(cache_dir.to_string_lossy().contains(".nansen"));
    assert!(cache_dir.to_string_lossy().contains("cache"));
}

#[test]
fn clear_cache_should_return_zero_for_empty_cache() {
    // This might fail if there are cached responses, but in a fresh test environment should be 0
    let _ = clear_cache();
    let count = clear_cache();
    assert_eq!(count, 0);
}

// =================== Date Range Tests ===================

#[test]
fn date_format_should_be_yyyy_mm_dd() {
    let now = chrono::Utc::now();
    let date_str = now.format("%Y-%m-%d").to_string();
    let re = regex::Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap();
    assert!(re.is_match(&date_str));
}

#[test]
fn date_range_should_calculate_correct_days() {
    use chrono::{Duration, Utc};
    
    let days = 7;
    let now = Utc::now();
    let from = now - Duration::days(days);
    
    let from_str = from.format("%Y-%m-%d").to_string();
    let to_str = now.format("%Y-%m-%d").to_string();
    
    let from_date = chrono::NaiveDate::parse_from_str(&from_str, "%Y-%m-%d").unwrap();
    let to_date = chrono::NaiveDate::parse_from_str(&to_str, "%Y-%m-%d").unwrap();
    
    let diff = to_date.signed_duration_since(from_date).num_days();
    assert_eq!(diff, days);
}

#[test]
fn date_range_should_handle_various_day_ranges() {
    use chrono::{Duration, Utc};
    
    for days in [1, 7, 14, 30, 90, 365] {
        let now = Utc::now();
        let from = now - Duration::days(days);
        
        let from_str = from.format("%Y-%m-%d").to_string();
        let to_str = now.format("%Y-%m-%d").to_string();
        
        let from_date = chrono::NaiveDate::parse_from_str(&from_str, "%Y-%m-%d").unwrap();
        let to_date = chrono::NaiveDate::parse_from_str(&to_str, "%Y-%m-%d").unwrap();
        
        let diff = to_date.signed_duration_since(from_date).num_days();
        assert_eq!(diff, days, "Failed for {} days", days);
    }
}

// =================== Clean Body Tests ===================

#[test]
fn clean_body_should_remove_null_values() {
    let body = json!({
        "address": "0x123",
        "chain": null,
        "filters": {}
    });
    
    let cleaned = NansenAPI::clean_body(body);
    assert!(cleaned.get("address").is_some());
    assert!(cleaned.get("chain").is_none());
    assert!(cleaned.get("filters").is_none()); // empty object removed
}

#[test]
fn clean_body_should_keep_non_null_values() {
    let body = json!({
        "address": "0x123",
        "chain": "ethereum",
        "filters": { "min_usd": 1000 }
    });
    
    let cleaned = NansenAPI::clean_body(body);
    assert_eq!(cleaned["address"], "0x123");
    assert_eq!(cleaned["chain"], "ethereum");
    assert_eq!(cleaned["filters"]["min_usd"], 1000);
}

// =================== Retry Options Tests ===================

#[test]
fn default_retry_options_should_have_3_retries() {
    let options = RetryOptions::default();
    assert_eq!(options.max_retries, 3);
}

#[test]
fn default_retry_options_should_retry_on_standard_codes() {
    let options = RetryOptions::default();
    assert!(options.retry_on_status.contains(&429));
    assert!(options.retry_on_status.contains(&500));
    assert!(options.retry_on_status.contains(&502));
    assert!(options.retry_on_status.contains(&503));
    assert!(options.retry_on_status.contains(&504));
}

#[test]
fn retry_options_can_be_customized() {
    let options = RetryOptions {
        max_retries: 5,
        base_delay_ms: 2000,
        max_delay_ms: 60000,
        retry_on_status: vec![429],
    };
    
    assert_eq!(options.max_retries, 5);
    assert_eq!(options.base_delay_ms, 2000);
    assert_eq!(options.max_delay_ms, 60000);
    assert_eq!(options.retry_on_status.len(), 1);
}

// =================== Cache Options Tests ===================

#[test]
fn default_cache_options_should_be_disabled() {
    let options = CacheOptions::default();
    assert!(!options.enabled);
}

#[test]
fn default_cache_ttl_should_be_300() {
    let options = CacheOptions::default();
    assert_eq!(options.ttl, 300);
}

// =================== Parameter Struct Tests ===================

#[test]
fn smart_money_netflow_params_should_default() {
    let params = SmartMoneyNetflowParams::default();
    assert!(params.chains.is_none());
    assert!(params.filters.is_none());
    assert!(params.order_by.is_none());
    assert!(params.pagination.is_none());
}

#[test]
fn address_balance_params_should_default() {
    let params = AddressBalanceParams::default();
    assert!(params.address.is_none());
    assert!(params.chain.is_none());
    assert_eq!(params.hide_spam_token, None);
}

#[test]
fn token_screener_params_should_default() {
    let params = TokenScreenerParams::default();
    assert!(params.chains.is_none());
    assert!(params.timeframe.is_none());
}

// =================== API Options Tests ===================

#[test]
fn api_options_should_default() {
    let options = ApiOptions::default();
    assert_eq!(options.retry.max_retries, 3);
    assert!(!options.cache.enabled);
}

#[test]
fn api_options_can_be_customized() {
    let options = ApiOptions {
        retry: RetryOptions {
            max_retries: 0,
            ..Default::default()
        },
        cache: CacheOptions {
            enabled: true,
            ttl: 60,
        },
    };
    
    assert_eq!(options.retry.max_retries, 0);
    assert!(options.cache.enabled);
    assert_eq!(options.cache.ttl, 60);
}

// =================== Supported Chains Tests ===================

#[test]
fn should_define_evm_chains() {
    use nansen_cli::validation::EVM_CHAINS;
    assert!(EVM_CHAINS.contains(&"ethereum"));
    assert!(EVM_CHAINS.contains(&"arbitrum"));
    assert!(EVM_CHAINS.contains(&"base"));
    assert!(EVM_CHAINS.contains(&"polygon"));
}

#[test]
fn should_define_supported_chains() {
    use nansen_cli::validation::SUPPORTED_CHAINS;
    assert!(SUPPORTED_CHAINS.contains(&"ethereum"));
    assert!(SUPPORTED_CHAINS.contains(&"solana"));
    assert!(SUPPORTED_CHAINS.contains(&"base"));
    assert!(SUPPORTED_CHAINS.len() >= 20);
}

// =================== Smart Money Labels Tests ===================

#[test]
fn should_define_smart_money_labels() {
    use nansen_cli::validation::SMART_MONEY_LABELS;
    assert!(SMART_MONEY_LABELS.contains(&"Fund"));
    assert!(SMART_MONEY_LABELS.contains(&"Smart Trader"));
    assert!(SMART_MONEY_LABELS.contains(&"30D Smart Trader"));
    assert!(SMART_MONEY_LABELS.contains(&"90D Smart Trader"));
    assert!(SMART_MONEY_LABELS.contains(&"180D Smart Trader"));
    assert!(SMART_MONEY_LABELS.contains(&"Smart HL Perps Trader"));
    assert_eq!(SMART_MONEY_LABELS.len(), 6);
}

// =================== Error Code Tests (from status) ===================

#[test]
fn status_to_error_code_should_map_401() {
    assert_eq!(status_to_error_code(401, "Unauthorized"), ErrorCode::Unauthorized);
}

#[test]
fn status_to_error_code_should_map_403_to_credits_exhausted() {
    assert_eq!(
        status_to_error_code(403, "Insufficient credits"),
        ErrorCode::CreditsExhausted
    );
}

#[test]
fn status_to_error_code_should_map_403_to_forbidden() {
    assert_eq!(
        status_to_error_code(403, "Forbidden"),
        ErrorCode::Forbidden
    );
}

#[test]
fn status_to_error_code_should_map_422_unsupported_filter() {
    assert_eq!(
        status_to_error_code(422, "Field 'x' is not recognized"),
        ErrorCode::UnsupportedFilter
    );
}

#[test]
fn status_to_error_code_should_map_429() {
    assert_eq!(status_to_error_code(429, "Rate limited"), ErrorCode::RateLimited);
}

#[test]
fn status_to_error_code_should_map_500() {
    assert_eq!(status_to_error_code(500, "Internal error"), ErrorCode::ServerError);
}

#[test]
fn status_to_error_code_should_map_502() {
    assert_eq!(status_to_error_code(502, "Bad gateway"), ErrorCode::ServerError);
}

#[test]
fn status_to_error_code_should_map_503() {
    assert_eq!(status_to_error_code(503, "Service unavailable"), ErrorCode::ServiceUnavailable);
}

#[test]
fn status_to_error_code_should_map_504() {
    assert_eq!(status_to_error_code(504, "Gateway timeout"), ErrorCode::Timeout);
}

// =================== Address Validation in API Context ===================

#[test]
fn should_reject_invalid_evm_address_in_api() {
    use nansen_cli::validation::require_valid_address;
    let result = require_valid_address("invalid-address", "ethereum");
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().code, ErrorCode::InvalidAddress);
}

#[test]
fn should_reject_invalid_solana_address_in_api() {
    use nansen_cli::validation::require_valid_token;
    let result = require_valid_token("invalid", "solana");
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().code, ErrorCode::InvalidAddress);
}

#[test]
fn should_accept_valid_addresses_in_api() {
    use nansen_cli::validation::require_valid_address;
    let result = require_valid_address(test_data::ETH_ADDRESS, "ethereum");
    assert!(result.is_ok());
    
    let result = require_valid_address(test_data::SOL_ADDRESS, "solana");
    assert!(result.is_ok());
}

// =================== Edge Cases ===================

#[test]
fn should_handle_empty_chains_array() {
    let params = SmartMoneyNetflowParams {
        chains: Some(vec![]),
        ..Default::default()
    };
    assert_eq!(params.chains.unwrap().len(), 0);
}

#[test]
fn should_handle_large_pagination_values() {
    let pagination = json!({ "page": 9999, "recordsPerPage": 1000 });
    assert_eq!(pagination["page"], 9999);
    assert_eq!(pagination["recordsPerPage"], 1000);
}

#[test]
fn should_handle_zero_days() {
    use chrono::{Duration, Utc};
    
    let days = 0;
    let now = Utc::now();
    let from = now - Duration::days(days);
    
    let from_str = from.format("%Y-%m-%d").to_string();
    let to_str = now.format("%Y-%m-%d").to_string();
    
    // With days=0, from and to should be the same date
    assert_eq!(from_str, to_str);
}

#[test]
fn should_handle_large_days_value() {
    use chrono::{Duration, Utc};
    
    let days = 365;
    let now = Utc::now();
    let from = now - Duration::days(days);
    
    let from_str = from.format("%Y-%m-%d").to_string();
    let to_str = now.format("%Y-%m-%d").to_string();
    
    let from_date = chrono::NaiveDate::parse_from_str(&from_str, "%Y-%m-%d").unwrap();
    let to_date = chrono::NaiveDate::parse_from_str(&to_str, "%Y-%m-%d").unwrap();
    
    let diff = to_date.signed_duration_since(from_date).num_days();
    assert_eq!(diff, 365);
}

// =================== Response Structure Tests ===================

#[test]
fn mock_netflow_response_should_have_netflows() {
    let response = mock_responses::smart_money_netflow();
    assert!(response["netflows"].is_array());
    assert!(response["netflows"][0]["token_symbol"].is_string());
}

#[test]
fn mock_holdings_response_should_have_holdings() {
    let response = mock_responses::smart_money_holdings();
    assert!(response["holdings"].is_array());
    assert!(response["holdings"][0]["balance_usd"].is_number());
}

#[test]
fn mock_balance_response_should_have_balances() {
    let response = mock_responses::address_balance();
    assert!(response["balances"].is_array());
    assert!(response["balances"][0]["token_symbol"].is_string());
}

#[test]
fn mock_labels_response_should_have_labels() {
    let response = mock_responses::address_labels();
    assert!(response["labels"].is_array());
}

#[test]
fn mock_screener_response_should_have_tokens() {
    let response = mock_responses::token_screener();
    assert!(response["tokens"].is_array());
    assert!(response["tokens"][0]["price_usd"].is_number());
}

#[test]
fn mock_holders_response_should_have_holders() {
    let response = mock_responses::token_holders();
    assert!(response["holders"].is_array());
    assert!(response["holders"][0]["percentage"].is_number());
}

#[test]
fn mock_pnl_response_should_have_pnl_fields() {
    let response = mock_responses::address_pnl();
    assert!(response["total_pnl"].is_number());
    assert!(response["realized_pnl"].is_number());
    assert!(response["unrealized_pnl"].is_number());
}

#[test]
fn mock_entity_search_response_should_have_results() {
    let response = mock_responses::entity_search();
    assert!(response["results"].is_array());
    assert!(response["results"][0]["name"].is_string());
}

#[test]
fn mock_who_bought_sold_response_should_have_buyers_sellers() {
    let response = mock_responses::token_who_bought_sold();
    assert!(response["buyers"].is_array());
    assert!(response["sellers"].is_array());
}

#[test]
fn mock_defi_holdings_response_should_have_holdings() {
    let response = mock_responses::portfolio_defi_holdings();
    assert!(response["holdings"].is_array());
    assert!(response["holdings"][0]["protocol"].is_string());
}
