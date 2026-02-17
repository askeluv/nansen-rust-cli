//! Nansen API Client
//!
//! Handles all HTTP communication with the Nansen API

use crate::error::{status_to_error_code, ErrorCode, NansenError, Result};
use crate::validation::{require_valid_address, require_valid_token};
use chrono::{Duration, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use std::fs;
use std::path::PathBuf;
use std::time::Duration as StdDuration;

/// Default retry options
pub const DEFAULT_MAX_RETRIES: u32 = 3;
pub const DEFAULT_BASE_DELAY_MS: u64 = 1000;
pub const DEFAULT_MAX_DELAY_MS: u64 = 30000;
pub const DEFAULT_CACHE_TTL: u64 = 300; // 5 minutes

/// Retry configuration
#[derive(Debug, Clone)]
pub struct RetryOptions {
    pub max_retries: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
    pub retry_on_status: Vec<u16>,
}

impl Default for RetryOptions {
    fn default() -> Self {
        Self {
            max_retries: DEFAULT_MAX_RETRIES,
            base_delay_ms: DEFAULT_BASE_DELAY_MS,
            max_delay_ms: DEFAULT_MAX_DELAY_MS,
            retry_on_status: vec![429, 500, 502, 503, 504],
        }
    }
}

/// Cache configuration
#[derive(Debug, Clone)]
pub struct CacheOptions {
    pub enabled: bool,
    pub ttl: u64,
}

impl Default for CacheOptions {
    fn default() -> Self {
        Self {
            enabled: false,
            ttl: DEFAULT_CACHE_TTL,
        }
    }
}

/// API client options
#[derive(Debug, Clone, Default)]
pub struct ApiOptions {
    pub retry: RetryOptions,
    pub cache: CacheOptions,
}

/// Config file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(rename = "apiKey")]
    pub api_key: Option<String>,
    #[serde(rename = "baseUrl")]
    pub base_url: Option<String>,
}

/// Get config directory path (~/.nansen)
pub fn get_config_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".nansen")
}

/// Get config file path
pub fn get_config_file() -> PathBuf {
    get_config_dir().join("config.json")
}

/// Get cache directory path
pub fn get_cache_dir() -> PathBuf {
    get_config_dir().join("cache")
}

/// Save config to file
pub fn save_config(config: &Config) -> std::io::Result<()> {
    let config_dir = get_config_dir();
    fs::create_dir_all(&config_dir)?;
    let config_file = get_config_file();
    let json = serde_json::to_string_pretty(config)?;
    fs::write(config_file, json)
}

/// Delete config file
pub fn delete_config() -> bool {
    let config_file = get_config_file();
    if config_file.exists() {
        fs::remove_file(config_file).is_ok()
    } else {
        false
    }
}

/// Load config from file or environment
fn load_config() -> Config {
    // Priority: 1. Environment variables, 2. ~/.nansen/config.json
    if let Ok(api_key) = std::env::var("NANSEN_API_KEY") {
        return Config {
            api_key: Some(api_key),
            base_url: std::env::var("NANSEN_BASE_URL").ok(),
        };
    }

    let config_file = get_config_file();
    if config_file.exists() {
        if let Ok(content) = fs::read_to_string(&config_file) {
            if let Ok(config) = serde_json::from_str(&content) {
                return config;
            }
        }
    }

    Config {
        api_key: None,
        base_url: None,
    }
}

/// Cache key generation
fn get_cache_key(endpoint: &str, body: &Value) -> String {
    let data = json!({"endpoint": endpoint, "body": body}).to_string();
    format!("{:x}", md5::compute(data.as_bytes()))
}

/// Get cached response if valid
pub fn get_cached_response(endpoint: &str, body: &Value, ttl_seconds: u64) -> Option<Value> {
    let cache_key = get_cache_key(endpoint, body);
    let cache_file = get_cache_dir().join(format!("{}.json", cache_key));

    if !cache_file.exists() {
        return None;
    }

    let content = fs::read_to_string(&cache_file).ok()?;
    let cached: Value = serde_json::from_str(&content).ok()?;

    let timestamp = cached["timestamp"].as_u64()?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;

    let age = (now - timestamp) / 1000;
    if ttl_seconds == 0 || age > ttl_seconds {
        let _ = fs::remove_file(&cache_file);
        return None;
    }

    let mut data = cached["data"].clone();
    data["_meta"] = json!({
        "fromCache": true,
        "cacheAge": age
    });

    Some(data)
}

/// Save response to cache
pub fn set_cached_response(endpoint: &str, body: &Value, data: &Value) {
    let cache_dir = get_cache_dir();
    let _ = fs::create_dir_all(&cache_dir);

    let cache_key = get_cache_key(endpoint, body);
    let cache_file = cache_dir.join(format!("{}.json", cache_key));

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;

    let cached = json!({
        "timestamp": now,
        "endpoint": endpoint,
        "data": data
    });

    let _ = fs::write(cache_file, cached.to_string());
}

/// Clear all cached responses
pub fn clear_cache() -> usize {
    let cache_dir = get_cache_dir();
    if !cache_dir.exists() {
        return 0;
    }

    let mut count = 0;
    if let Ok(entries) = fs::read_dir(&cache_dir) {
        for entry in entries.flatten() {
            if entry.path().extension().map_or(false, |ext| ext == "json") {
                if fs::remove_file(entry.path()).is_ok() {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Calculate delay with exponential backoff and jitter
fn calculate_backoff(attempt: u32, base_delay_ms: u64, max_delay_ms: u64, retry_after_ms: Option<u64>) -> u64 {
    if let Some(retry_after) = retry_after_ms {
        let jitter = (rand_jitter() * 1000.0) as u64;
        return std::cmp::min(retry_after + jitter, max_delay_ms);
    }

    let exponential_delay = base_delay_ms * 2u64.pow(attempt);
    let jitter = (rand_jitter() * base_delay_ms as f64) as u64;
    std::cmp::min(exponential_delay + jitter, max_delay_ms)
}

/// Simple random jitter (0.0 to 1.0)
fn rand_jitter() -> f64 {
    use std::time::SystemTime;
    let nanos = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    (nanos % 1000) as f64 / 1000.0
}

/// Parse retry-after header
fn parse_retry_after(header_value: Option<&str>) -> Option<u64> {
    let value = header_value?;
    
    // Try parsing as seconds
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(seconds * 1000);
    }

    // Try parsing as HTTP date
    if let Ok(date) = chrono::DateTime::parse_from_rfc2822(value) {
        let now = Utc::now();
        let diff = date.signed_duration_since(now);
        if diff > Duration::zero() {
            return Some(diff.num_milliseconds() as u64);
        }
    }

    None
}

/// Generate date range from days
fn date_range_from_days(days: i64) -> (String, String) {
    let now = Utc::now();
    let from = now - Duration::days(days);
    (
        from.format("%Y-%m-%d").to_string(),
        now.format("%Y-%m-%d").to_string(),
    )
}

/// Nansen API client
pub struct NansenAPI {
    client: Client,
    pub api_key: String,
    pub base_url: String,
    pub retry_options: RetryOptions,
    pub cache_options: CacheOptions,
}

impl NansenAPI {
    /// Create new API client with default config
    pub fn new(api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self::with_options(api_key, base_url, ApiOptions::default())
    }

    /// Create new API client with options
    pub fn with_options(
        api_key: impl Into<String>,
        base_url: impl Into<String>,
        options: ApiOptions,
    ) -> Self {
        let api_key = api_key.into();
        if api_key.is_empty() {
            panic!("API key required. Run `nansen login` or set NANSEN_API_KEY environment variable.");
        }

        Self {
            client: Client::new(),
            api_key,
            base_url: base_url.into(),
            retry_options: options.retry,
            cache_options: options.cache,
        }
    }

    /// Create API client from environment/config
    pub fn from_config() -> Result<Self> {
        Self::from_config_with_options(ApiOptions::default())
    }

    /// Create API client from environment/config with custom options
    pub fn from_config_with_options(options: ApiOptions) -> Result<Self> {
        let config = load_config();
        let api_key = config.api_key.ok_or_else(|| {
            NansenError::new(
                "API key required. Run `nansen login` or set NANSEN_API_KEY environment variable.",
                ErrorCode::Unauthorized,
            )
        })?;
        let base_url = config
            .base_url
            .unwrap_or_else(|| "https://api.nansen.ai".to_string());
        
        Ok(Self::with_options(api_key, base_url, options))
    }

    /// Clean body by removing null/empty values
    pub fn clean_body(body: Value) -> Value {
        match body {
            Value::Object(map) => {
                let filtered: serde_json::Map<String, Value> = map
                    .into_iter()
                    .filter(|(_, v)| {
                        !v.is_null()
                            && !matches!(v, Value::Object(m) if m.is_empty())
                    })
                    .collect();
                Value::Object(filtered)
            }
            other => other,
        }
    }

    /// Make API request with retry logic
    pub async fn request(&self, endpoint: &str, body: Value) -> Result<Value> {
        let url = format!("{}{}", self.base_url, endpoint);
        let RetryOptions {
            max_retries,
            base_delay_ms,
            max_delay_ms,
            ref retry_on_status,
        } = self.retry_options;

        // Check cache first
        if self.cache_options.enabled {
            if let Some(cached) = get_cached_response(endpoint, &body, self.cache_options.ttl) {
                return Ok(cached);
            }
        }

        let cleaned_body = Self::clean_body(body.clone());
        let mut last_error = None;

        for attempt in 0..=max_retries {
            let result = self
                .client
                .post(&url)
                .header("Content-Type", "application/json")
                .header("apikey", &self.api_key)
                .timeout(StdDuration::from_secs(30))
                .json(&cleaned_body)
                .send()
                .await;

            let response = match result {
                Ok(r) => r,
                Err(e) => {
                    let error = NansenError::new(
                        format!("Network error: {}", e),
                        ErrorCode::NetworkError,
                    )
                    .with_data(json!({"originalError": e.to_string(), "attempt": attempt + 1}));

                    if attempt < max_retries {
                        let delay = calculate_backoff(attempt, base_delay_ms, max_delay_ms, None);
                        tokio::time::sleep(StdDuration::from_millis(delay)).await;
                        last_error = Some(error);
                        continue;
                    }
                    return Err(error);
                }
            };

            let status = response.status().as_u16();
            let retry_after = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| parse_retry_after(Some(s)));

            let data: Value = match response.json().await {
                Ok(d) => d,
                Err(e) => {
                    let code = if status >= 500 {
                        ErrorCode::ServerError
                    } else {
                        ErrorCode::Unknown
                    };
                    let error = NansenError::new(
                        format!("Invalid response from API (status {})", status),
                        code,
                    )
                    .with_status(status)
                    .with_data(json!({"parseError": e.to_string(), "attempt": attempt + 1}));

                    if attempt < max_retries && status >= 500 {
                        let delay = calculate_backoff(attempt, base_delay_ms, max_delay_ms, None);
                        tokio::time::sleep(StdDuration::from_millis(delay)).await;
                        last_error = Some(error);
                        continue;
                    }
                    return Err(error);
                }
            };

            if status >= 400 {
                let message = data["message"]
                    .as_str()
                    .or_else(|| data["error"].as_str())
                    .unwrap_or("API error")
                    .to_string();

                let code = status_to_error_code(status, &message);
                
                // Enhance messages for specific error codes
                let enhanced_message = match code {
                    ErrorCode::UnsupportedFilter => {
                        format!("{}. This filter is not supported for this token/chain combination. Do not retry.", message.trim_end_matches('.'))
                    }
                    ErrorCode::CreditsExhausted => {
                        format!("{}. No retry will help. Check your Nansen dashboard for credit balance.", message.trim_end_matches('.'))
                    }
                    _ => message,
                };

                let mut error_data = data.clone();
                error_data["attempt"] = json!(attempt + 1);
                if let Some(ra) = retry_after {
                    error_data["retryAfterMs"] = json!(ra);
                }

                let error = NansenError::new(enhanced_message, code)
                    .with_status(status)
                    .with_data(error_data);

                if attempt < max_retries && retry_on_status.contains(&status) {
                    let delay = calculate_backoff(attempt, base_delay_ms, max_delay_ms, retry_after);
                    tokio::time::sleep(StdDuration::from_millis(delay)).await;
                    last_error = Some(error);
                    continue;
                }

                return Err(error);
            }

            // Success
            let mut result = data;
            if attempt > 0 {
                result["_meta"] = json!({"retriedAttempts": attempt});
            }

            // Cache successful response
            if self.cache_options.enabled {
                set_cached_response(endpoint, &body, &result);
            }

            return Ok(result);
        }

        Err(last_error.unwrap_or_else(|| {
            NansenError::new("Request failed after retries", ErrorCode::Unknown)
        }))
    }

    // ============= Smart Money Endpoints =============

    pub async fn smart_money_netflow(&self, params: SmartMoneyNetflowParams) -> Result<Value> {
        let body = json!({
            "chains": params.chains.unwrap_or_else(|| vec!["solana".to_string()]),
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/smart-money/netflow", body).await
    }

    pub async fn smart_money_dex_trades(&self, params: SmartMoneyDexTradesParams) -> Result<Value> {
        let body = json!({
            "chains": params.chains.unwrap_or_else(|| vec!["solana".to_string()]),
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/smart-money/dex-trades", body).await
    }

    pub async fn smart_money_perp_trades(&self, params: SmartMoneyPerpTradesParams) -> Result<Value> {
        let body = json!({
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/smart-money/perp-trades", body).await
    }

    pub async fn smart_money_holdings(&self, params: SmartMoneyHoldingsParams) -> Result<Value> {
        let body = json!({
            "chains": params.chains.unwrap_or_else(|| vec!["solana".to_string()]),
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/smart-money/holdings", body).await
    }

    pub async fn smart_money_dcas(&self, params: SmartMoneyDcasParams) -> Result<Value> {
        let body = json!({
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/smart-money/dcas", body).await
    }

    pub async fn smart_money_historical_holdings(&self, params: SmartMoneyHistoricalHoldingsParams) -> Result<Value> {
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "chains": params.chains.unwrap_or_else(|| vec!["solana".to_string()]),
            "date_range": { "from": from, "to": to },
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/smart-money/historical-holdings", body).await
    }

    // ============= Profiler Endpoints =============

    pub async fn address_balance(&self, params: AddressBalanceParams) -> Result<Value> {
        if let Some(ref address) = params.address {
            require_valid_address(address, &params.chain.as_deref().unwrap_or("ethereum"))?;
        }
        let body = json!({
            "address": params.address,
            "entity_name": params.entity_name,
            "chain": params.chain.unwrap_or_else(|| "ethereum".to_string()),
            "hide_spam_token": params.hide_spam_token.unwrap_or(true),
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by
        });
        self.request("/api/v1/profiler/address/current-balance", body).await
    }

    pub async fn address_labels(&self, params: AddressLabelsParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("ethereum");
        if let Some(ref address) = params.address {
            require_valid_address(address, chain)?;
        }
        let body = json!({
            "parameters": {
                "address": params.address,
                "chain": chain
            },
            "pagination": params.pagination.unwrap_or_else(|| json!({"page": 1, "recordsPerPage": 100}))
        });
        self.request("/api/beta/profiler/address/labels", body).await
    }

    pub async fn address_transactions(&self, params: AddressTransactionsParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("ethereum");
        if let Some(ref address) = params.address {
            require_valid_address(address, chain)?;
        }
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "address": params.address,
            "chain": chain,
            "date": { "from": from, "to": to },
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/profiler/address/transactions", body).await
    }

    pub async fn address_pnl(&self, params: AddressPnlParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("ethereum");
        if let Some(ref address) = params.address {
            require_valid_address(address, chain)?;
        }
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "address": params.address,
            "chain": chain,
            "date": { "from": from, "to": to },
            "pagination": params.pagination
        });
        self.request("/api/v1/profiler/address/pnl", body).await
    }

    pub async fn entity_search(&self, params: EntitySearchParams) -> Result<Value> {
        let body = json!({
            "search_query": params.query
        });
        self.request("/api/v1/search/entity-name", body).await
    }

    pub async fn address_historical_balances(&self, params: AddressHistoricalBalancesParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("ethereum");
        if let Some(ref address) = params.address {
            require_valid_address(address, chain)?;
        }
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "address": params.address,
            "chain": chain,
            "date": { "from": from, "to": to },
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/profiler/address/historical-balances", body).await
    }

    pub async fn address_related_wallets(&self, params: AddressRelatedWalletsParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("ethereum");
        if let Some(ref address) = params.address {
            require_valid_address(address, chain)?;
        }
        let body = json!({
            "address": params.address,
            "chain": chain,
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/profiler/address/related-wallets", body).await
    }

    pub async fn address_counterparties(&self, params: AddressCounterpartiesParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("ethereum");
        if let Some(ref address) = params.address {
            require_valid_address(address, chain)?;
        }
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "address": params.address,
            "chain": chain,
            "date": { "from": from, "to": to },
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/profiler/address/counterparties", body).await
    }

    pub async fn address_pnl_summary(&self, params: AddressPnlSummaryParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("ethereum");
        if let Some(ref address) = params.address {
            require_valid_address(address, chain)?;
        }
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "address": params.address,
            "chain": chain,
            "date": { "from": from, "to": to },
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/profiler/address/pnl-summary", body).await
    }

    pub async fn address_perp_positions(&self, params: AddressPerpPositionsParams) -> Result<Value> {
        let body = json!({
            "address": params.address,
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by
        });
        self.request("/api/v1/profiler/perp-positions", body).await
    }

    pub async fn address_perp_trades(&self, params: AddressPerpTradesParams) -> Result<Value> {
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "address": params.address,
            "date": { "from": from, "to": to },
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/profiler/perp-trades", body).await
    }

    // ============= Token God Mode Endpoints =============

    pub async fn token_screener(&self, params: TokenScreenerParams) -> Result<Value> {
        let body = json!({
            "chains": params.chains.unwrap_or_else(|| vec!["solana".to_string()]),
            "timeframe": params.timeframe.unwrap_or_else(|| "24h".to_string()),
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/token-screener", body).await
    }

    pub async fn token_holders(&self, params: TokenHoldersParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("solana");
        if let Some(ref token) = params.token_address {
            require_valid_token(token, chain)?;
        }
        let body = json!({
            "token_address": params.token_address,
            "chain": chain,
            "label_type": params.label_type.unwrap_or_else(|| "all_holders".to_string()),
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/tgm/holders", body).await
    }

    pub async fn token_flows(&self, params: TokenFlowsParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("solana");
        if let Some(ref token) = params.token_address {
            require_valid_token(token, chain)?;
        }
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "token_address": params.token_address,
            "chain": chain,
            "date": { "from": from, "to": to },
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/tgm/flows", body).await
    }

    pub async fn token_dex_trades(&self, params: TokenDexTradesParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("solana");
        if let Some(ref token) = params.token_address {
            require_valid_token(token, chain)?;
        }
        let days = params.days.unwrap_or(7);
        let (from, to) = date_range_from_days(days);
        
        let mut filters = params.filters.unwrap_or_default();
        if params.only_smart_money.unwrap_or(false) {
            filters["include_smart_money_labels"] = json!([
                "Fund", "Smart Trader", "30D Smart Trader", "90D Smart Trader", "180D Smart Trader"
            ]);
        }
        
        let body = json!({
            "token_address": params.token_address,
            "chain": chain,
            "date": { "from": from, "to": to },
            "filters": filters,
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/tgm/dex-trades", body).await
    }

    pub async fn token_pnl_leaderboard(&self, params: TokenPnlLeaderboardParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("solana");
        if let Some(ref token) = params.token_address {
            require_valid_token(token, chain)?;
        }
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "token_address": params.token_address,
            "chain": chain,
            "date": { "from": from, "to": to },
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/tgm/pnl-leaderboard", body).await
    }

    pub async fn token_who_bought_sold(&self, params: TokenWhoBoughtSoldParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("solana");
        if let Some(ref token) = params.token_address {
            require_valid_token(token, chain)?;
        }
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "token_address": params.token_address,
            "chain": chain,
            "date": { "from": from, "to": to },
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/tgm/who-bought-sold", body).await
    }

    pub async fn token_flow_intelligence(&self, params: TokenFlowIntelligenceParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("solana");
        if let Some(ref token) = params.token_address {
            require_valid_token(token, chain)?;
        }
        let body = json!({
            "token_address": params.token_address,
            "chain": chain
        });
        self.request("/api/v1/tgm/flow-intelligence", body).await
    }

    pub async fn token_transfers(&self, params: TokenTransfersParams) -> Result<Value> {
        let chain = params.chain.as_deref().unwrap_or("solana");
        if let Some(ref token) = params.token_address {
            require_valid_token(token, chain)?;
        }
        let days = params.days.unwrap_or(7);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "token_address": params.token_address,
            "chain": chain,
            "date": { "from": from, "to": to },
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/tgm/transfers", body).await
    }

    pub async fn token_jup_dca(&self, params: TokenJupDcaParams) -> Result<Value> {
        if let Some(ref token) = params.token_address {
            require_valid_token(token, "solana")?;
        }
        let body = json!({
            "token_address": params.token_address,
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/tgm/jup-dca", body).await
    }

    pub async fn token_perp_trades(&self, params: TokenPerpTradesParams) -> Result<Value> {
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "token_symbol": params.token_symbol,
            "date": { "from": from, "to": to },
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/tgm/perp-trades", body).await
    }

    pub async fn token_perp_positions(&self, params: TokenPerpPositionsParams) -> Result<Value> {
        let body = json!({
            "token_symbol": params.token_symbol,
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/tgm/perp-positions", body).await
    }

    pub async fn token_perp_pnl_leaderboard(&self, params: TokenPerpPnlLeaderboardParams) -> Result<Value> {
        let days = params.days.unwrap_or(30);
        let (from, to) = date_range_from_days(days);
        let body = json!({
            "token_symbol": params.token_symbol,
            "date": { "from": from, "to": to },
            "filters": params.filters.unwrap_or_default(),
            "order_by": params.order_by,
            "pagination": params.pagination
        });
        self.request("/api/v1/tgm/perp-pnl-leaderboard", body).await
    }

    // ============= Portfolio Endpoints =============

    pub async fn portfolio_defi_holdings(&self, params: PortfolioDefiHoldingsParams) -> Result<Value> {
        let body = json!({
            "wallet_address": params.wallet_address
        });
        self.request("/api/v1/portfolio/defi-holdings", body).await
    }
}

// ============= Parameter Structs =============

#[derive(Debug, Default)]
pub struct SmartMoneyNetflowParams {
    pub chains: Option<Vec<String>>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct SmartMoneyDexTradesParams {
    pub chains: Option<Vec<String>>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct SmartMoneyPerpTradesParams {
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct SmartMoneyHoldingsParams {
    pub chains: Option<Vec<String>>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct SmartMoneyDcasParams {
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct SmartMoneyHistoricalHoldingsParams {
    pub chains: Option<Vec<String>>,
    pub days: Option<i64>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct AddressBalanceParams {
    pub address: Option<String>,
    pub entity_name: Option<String>,
    pub chain: Option<String>,
    pub hide_spam_token: Option<bool>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
}

#[derive(Debug, Default)]
pub struct AddressLabelsParams {
    pub address: Option<String>,
    pub chain: Option<String>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct AddressTransactionsParams {
    pub address: Option<String>,
    pub chain: Option<String>,
    pub days: Option<i64>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct AddressPnlParams {
    pub address: Option<String>,
    pub chain: Option<String>,
    pub days: Option<i64>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct EntitySearchParams {
    pub query: String,
}

#[derive(Debug, Default)]
pub struct AddressHistoricalBalancesParams {
    pub address: Option<String>,
    pub chain: Option<String>,
    pub days: Option<i64>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct AddressRelatedWalletsParams {
    pub address: Option<String>,
    pub chain: Option<String>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct AddressCounterpartiesParams {
    pub address: Option<String>,
    pub chain: Option<String>,
    pub days: Option<i64>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct AddressPnlSummaryParams {
    pub address: Option<String>,
    pub chain: Option<String>,
    pub days: Option<i64>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct AddressPerpPositionsParams {
    pub address: Option<String>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
}

#[derive(Debug, Default)]
pub struct AddressPerpTradesParams {
    pub address: Option<String>,
    pub days: Option<i64>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct TokenScreenerParams {
    pub chains: Option<Vec<String>>,
    pub timeframe: Option<String>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct TokenHoldersParams {
    pub token_address: Option<String>,
    pub chain: Option<String>,
    pub label_type: Option<String>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct TokenFlowsParams {
    pub token_address: Option<String>,
    pub chain: Option<String>,
    pub days: Option<i64>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct TokenDexTradesParams {
    pub token_address: Option<String>,
    pub chain: Option<String>,
    pub days: Option<i64>,
    pub only_smart_money: Option<bool>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct TokenPnlLeaderboardParams {
    pub token_address: Option<String>,
    pub chain: Option<String>,
    pub days: Option<i64>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct TokenWhoBoughtSoldParams {
    pub token_address: Option<String>,
    pub chain: Option<String>,
    pub days: Option<i64>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct TokenFlowIntelligenceParams {
    pub token_address: Option<String>,
    pub chain: Option<String>,
}

#[derive(Debug, Default)]
pub struct TokenTransfersParams {
    pub token_address: Option<String>,
    pub chain: Option<String>,
    pub days: Option<i64>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct TokenJupDcaParams {
    pub token_address: Option<String>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct TokenPerpTradesParams {
    pub token_symbol: Option<String>,
    pub days: Option<i64>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct TokenPerpPositionsParams {
    pub token_symbol: Option<String>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct TokenPerpPnlLeaderboardParams {
    pub token_symbol: Option<String>,
    pub days: Option<i64>,
    pub filters: Option<Value>,
    pub order_by: Option<Value>,
    pub pagination: Option<Value>,
}

#[derive(Debug, Default)]
pub struct PortfolioDefiHoldingsParams {
    pub wallet_address: Option<String>,
}
