//! CLI Module - Command parsing and execution

use crate::api::*;
use crate::error::*;
use serde_json::{json, Value};
use std::collections::HashMap;

/// Parsed CLI arguments
#[derive(Debug, Default)]
pub struct CliArgs {
    pub command: Option<String>,
    pub subcommand: Option<String>,
    pub positional: Vec<String>,
    pub flags: HashMap<String, bool>,
    pub options: HashMap<String, Value>,
}

impl CliArgs {
    /// Parse command-line arguments
    pub fn parse(args: &[String]) -> Self {
        let mut cli = CliArgs::default();
        let mut iter = args.iter().peekable();
        
        while let Some(arg) = iter.next() {
            if arg.starts_with("--") {
                let key = arg[2..].to_string();
                // Check if next arg is a value
                if let Some(next) = iter.peek() {
                    if !next.starts_with('-') {
                        let value = iter.next().unwrap();
                        // Try to parse as JSON first
                        if let Ok(v) = serde_json::from_str::<Value>(value) {
                            cli.options.insert(key, v);
                        } else if let Ok(n) = value.parse::<i64>() {
                            cli.options.insert(key, json!(n));
                        } else if let Ok(f) = value.parse::<f64>() {
                            cli.options.insert(key, json!(f));
                        } else if value == "true" {
                            cli.options.insert(key, json!(true));
                        } else if value == "false" {
                            cli.options.insert(key, json!(false));
                        } else {
                            cli.options.insert(key, json!(value));
                        }
                        continue;
                    }
                }
                cli.flags.insert(key, true);
            } else if arg.starts_with('-') && arg.len() == 2 {
                let key = arg[1..].to_string();
                cli.flags.insert(key, true);
            } else {
                cli.positional.push(arg.clone());
            }
        }
        
        // Extract command and subcommand from positional args
        if !cli.positional.is_empty() {
            cli.command = Some(cli.positional.remove(0));
        }
        if !cli.positional.is_empty() {
            cli.subcommand = Some(cli.positional.remove(0));
        }
        
        cli
    }
    
    /// Get a string option
    pub fn get_string(&self, key: &str) -> Option<String> {
        self.options.get(key).and_then(|v| v.as_str().map(|s| s.to_string()))
    }
    
    /// Get an integer option
    pub fn get_int(&self, key: &str) -> Option<i64> {
        self.options.get(key).and_then(|v| v.as_i64())
    }
    
    /// Get a boolean flag
    pub fn get_flag(&self, key: &str) -> bool {
        self.flags.get(key).copied().unwrap_or(false)
    }
    
    /// Get JSON option
    pub fn get_json(&self, key: &str) -> Option<&Value> {
        self.options.get(key)
    }
    
    /// Get chains array
    pub fn get_chains(&self) -> Option<Vec<String>> {
        self.options.get("chains").and_then(|v| {
            v.as_array().map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
        })
    }
}

/// CLI Runner
pub struct Cli {
    api: NansenAPI,
    args: CliArgs,
    pretty: bool,
    table: bool,
    stream: bool,
    csv: bool,
    fields: Option<Vec<String>>,
}

impl Cli {
    /// Create a new CLI instance
    pub fn new(api: NansenAPI, args: CliArgs) -> Self {
        let pretty = args.get_flag("pretty") || args.get_flag("p");
        let table = args.get_flag("table") || args.get_flag("t");
        let stream = args.get_flag("stream") || args.get_flag("s");
        let csv = args.get_string("format").map(|f| f == "csv").unwrap_or(false);
        let fields = args.get_string("fields").map(|f| {
            f.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        });
        
        Self { api, args, pretty, table, stream, csv, fields }
    }
    
    /// Run the CLI command
    pub async fn run(&self) -> Result<Value> {
        let command = self.args.command.as_deref().unwrap_or("help");
        
        match command {
            "smart-money" | "sm" => self.run_smart_money().await,
            "profiler" | "profile" | "p" => self.run_profiler().await,
            "token" | "t" => self.run_token().await,
            "portfolio" => self.run_portfolio().await,
            _ => Err(NansenError::new(
                &format!("Unknown command: {}", command),
                ErrorCode::InvalidParams,
            )),
        }
    }
    
    /// Run smart-money commands
    async fn run_smart_money(&self) -> Result<Value> {
        let subcommand = self.args.subcommand.as_deref().unwrap_or("netflow");
        
        match subcommand {
            "netflow" | "nf" => {
                let params = SmartMoneyNetflowParams {
                    chains: self.args.get_chains().or_else(|| {
                        self.args.get_string("chain").map(|c| vec![c])
                    }),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.smart_money_netflow(params).await
            }
            "holdings" | "h" => {
                let params = SmartMoneyHoldingsParams {
                    chains: self.args.get_chains().or_else(|| {
                        self.args.get_string("chain").map(|c| vec![c])
                    }),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.smart_money_holdings(params).await
            }
            "dex-trades" | "trades" | "dt" => {
                let params = SmartMoneyDexTradesParams {
                    chains: self.args.get_chains().or_else(|| {
                        self.args.get_string("chain").map(|c| vec![c])
                    }),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.smart_money_dex_trades(params).await
            }
            "perp-trades" | "pt" => {
                let params = SmartMoneyPerpTradesParams {
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.smart_money_perp_trades(params).await
            }
            "dcas" | "dca" => {
                let params = SmartMoneyDcasParams {
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.smart_money_dcas(params).await
            }
            "historical-holdings" | "hh" => {
                let params = SmartMoneyHistoricalHoldingsParams {
                    chains: self.args.get_chains().or_else(|| {
                        self.args.get_string("chain").map(|c| vec![c])
                    }),
                    days: self.args.get_int("days"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.smart_money_historical_holdings(params).await
            }
            _ => Err(NansenError::new(
                &format!("Unknown smart-money subcommand: {}", subcommand),
                ErrorCode::InvalidParams,
            )),
        }
    }
    
    /// Run profiler commands
    async fn run_profiler(&self) -> Result<Value> {
        let subcommand = self.args.subcommand.as_deref().unwrap_or("balance");
        
        match subcommand {
            "balance" | "bal" | "b" => {
                let params = AddressBalanceParams {
                    address: self.args.get_string("address"),
                    entity_name: self.args.get_string("entity"),
                    chain: self.args.get_string("chain"),
                    hide_spam_token: self.args.flags.get("hide-spam").copied(),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                };
                self.api.address_balance(params).await
            }
            "labels" | "l" => {
                let params = AddressLabelsParams {
                    address: self.args.get_string("address"),
                    chain: self.args.get_string("chain"),
                    pagination: self.build_pagination(),
                };
                self.api.address_labels(params).await
            }
            "transactions" | "txs" | "tx" => {
                let params = AddressTransactionsParams {
                    address: self.args.get_string("address"),
                    chain: self.args.get_string("chain"),
                    days: self.args.get_int("days"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.address_transactions(params).await
            }
            "pnl" => {
                let params = AddressPnlParams {
                    address: self.args.get_string("address"),
                    chain: self.args.get_string("chain"),
                    days: self.args.get_int("days"),
                    pagination: self.build_pagination(),
                };
                self.api.address_pnl(params).await
            }
            "search" | "s" => {
                let query = self.args.get_string("query")
                    .or_else(|| self.args.positional.first().cloned())
                    .ok_or_else(|| NansenError::new("Query required", ErrorCode::MissingParam))?;
                let params = EntitySearchParams { query };
                self.api.entity_search(params).await
            }
            "historical-balances" | "hb" => {
                let params = AddressHistoricalBalancesParams {
                    address: self.args.get_string("address"),
                    chain: self.args.get_string("chain"),
                    days: self.args.get_int("days"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.address_historical_balances(params).await
            }
            "related-wallets" | "related" | "rw" => {
                let params = AddressRelatedWalletsParams {
                    address: self.args.get_string("address"),
                    chain: self.args.get_string("chain"),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.address_related_wallets(params).await
            }
            "counterparties" | "cp" => {
                let params = AddressCounterpartiesParams {
                    address: self.args.get_string("address"),
                    chain: self.args.get_string("chain"),
                    days: self.args.get_int("days"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.address_counterparties(params).await
            }
            "pnl-summary" | "ps" => {
                let params = AddressPnlSummaryParams {
                    address: self.args.get_string("address"),
                    chain: self.args.get_string("chain"),
                    days: self.args.get_int("days"),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.address_pnl_summary(params).await
            }
            "perp-positions" | "pp" => {
                let params = AddressPerpPositionsParams {
                    address: self.args.get_string("address"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                };
                self.api.address_perp_positions(params).await
            }
            "perp-trades" | "pt" => {
                let params = AddressPerpTradesParams {
                    address: self.args.get_string("address"),
                    days: self.args.get_int("days"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.address_perp_trades(params).await
            }
            _ => Err(NansenError::new(
                &format!("Unknown profiler subcommand: {}", subcommand),
                ErrorCode::InvalidParams,
            )),
        }
    }
    
    /// Run token commands
    async fn run_token(&self) -> Result<Value> {
        let subcommand = self.args.subcommand.as_deref().unwrap_or("screener");
        
        match subcommand {
            "screener" | "screen" | "sc" => {
                let params = TokenScreenerParams {
                    chains: self.args.get_chains().or_else(|| {
                        self.args.get_string("chain").map(|c| vec![c])
                    }),
                    timeframe: self.args.get_string("timeframe"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.token_screener(params).await
            }
            "holders" | "h" => {
                let params = TokenHoldersParams {
                    token_address: self.args.get_string("token"),
                    chain: self.args.get_string("chain"),
                    label_type: self.args.get_string("label-type"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.token_holders(params).await
            }
            "flows" | "f" => {
                let params = TokenFlowsParams {
                    token_address: self.args.get_string("token"),
                    chain: self.args.get_string("chain"),
                    days: self.args.get_int("days"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.token_flows(params).await
            }
            "dex-trades" | "trades" | "dt" => {
                let params = TokenDexTradesParams {
                    token_address: self.args.get_string("token"),
                    chain: self.args.get_string("chain"),
                    days: self.args.get_int("days"),
                    only_smart_money: self.args.flags.get("smart-money").copied(),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.token_dex_trades(params).await
            }
            "pnl" | "pnl-leaderboard" => {
                let params = TokenPnlLeaderboardParams {
                    token_address: self.args.get_string("token"),
                    chain: self.args.get_string("chain"),
                    days: self.args.get_int("days"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.token_pnl_leaderboard(params).await
            }
            "who-bought-sold" | "wbs" => {
                let params = TokenWhoBoughtSoldParams {
                    token_address: self.args.get_string("token"),
                    chain: self.args.get_string("chain"),
                    days: self.args.get_int("days"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.token_who_bought_sold(params).await
            }
            "flow-intelligence" | "fi" => {
                let params = TokenFlowIntelligenceParams {
                    token_address: self.args.get_string("token"),
                    chain: self.args.get_string("chain"),
                };
                self.api.token_flow_intelligence(params).await
            }
            "transfers" | "tr" => {
                let params = TokenTransfersParams {
                    token_address: self.args.get_string("token"),
                    chain: self.args.get_string("chain"),
                    days: self.args.get_int("days"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.token_transfers(params).await
            }
            "jup-dca" | "dca" => {
                let params = TokenJupDcaParams {
                    token_address: self.args.get_string("token"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.token_jup_dca(params).await
            }
            "perp-trades" | "pt" => {
                let params = TokenPerpTradesParams {
                    token_symbol: self.args.get_string("token"),
                    days: self.args.get_int("days"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.token_perp_trades(params).await
            }
            "perp-positions" | "pp" => {
                let params = TokenPerpPositionsParams {
                    token_symbol: self.args.get_string("token"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.token_perp_positions(params).await
            }
            "perp-pnl-leaderboard" | "ppl" => {
                let params = TokenPerpPnlLeaderboardParams {
                    token_symbol: self.args.get_string("token"),
                    days: self.args.get_int("days"),
                    filters: self.args.get_json("filters").cloned(),
                    order_by: self.build_order_by(),
                    pagination: self.build_pagination(),
                };
                self.api.token_perp_pnl_leaderboard(params).await
            }
            _ => Err(NansenError::new(
                &format!("Unknown token subcommand: {}", subcommand),
                ErrorCode::InvalidParams,
            )),
        }
    }
    
    /// Run portfolio commands
    async fn run_portfolio(&self) -> Result<Value> {
        let subcommand = self.args.subcommand.as_deref().unwrap_or("defi");
        
        match subcommand {
            "defi" | "defi-holdings" => {
                let params = PortfolioDefiHoldingsParams {
                    wallet_address: self.args.get_string("address"),
                };
                self.api.portfolio_defi_holdings(params).await
            }
            _ => Err(NansenError::new(
                &format!("Unknown portfolio subcommand: {}", subcommand),
                ErrorCode::InvalidParams,
            )),
        }
    }
    
    /// Build order_by from --sort option
    fn build_order_by(&self) -> Option<Value> {
        self.args.get_string("sort").map(|sort| {
            let parts: Vec<&str> = sort.splitn(2, ':').collect();
            let field = parts[0];
            let direction = if parts.len() > 1 {
                parts[1].to_uppercase()
            } else {
                "DESC".to_string()
            };
            json!([{"field": field, "direction": direction}])
        }).or_else(|| self.args.get_json("order-by").cloned())
    }
    
    /// Build pagination from --page and --limit options
    fn build_pagination(&self) -> Option<Value> {
        let page = self.args.get_int("page");
        let limit = self.args.get_int("limit");
        
        if page.is_some() || limit.is_some() {
            Some(json!({
                "page": page.unwrap_or(1),
                "recordsPerPage": limit.unwrap_or(100)
            }))
        } else {
            None
        }
    }
    
    /// Format output based on flags
    pub fn format_output(&self, data: Value) -> String {
        let data = self.filter_fields(data);
        
        if self.stream {
            self.format_stream(&data)
        } else if self.csv {
            self.format_csv(&data)
        } else if self.table {
            self.format_table(&data)
        } else if self.pretty {
            serde_json::to_string_pretty(&data).unwrap_or_default()
        } else {
            serde_json::to_string(&data).unwrap_or_default()
        }
    }
    
    /// Filter fields if --fields specified
    fn filter_fields(&self, data: Value) -> Value {
        let fields = match &self.fields {
            Some(f) if !f.is_empty() => f,
            _ => return data,
        };
        
        self.filter_fields_recursive(data, fields)
    }
    
    fn filter_fields_recursive(&self, value: Value, fields: &[String]) -> Value {
        match value {
            Value::Array(arr) => {
                Value::Array(arr.into_iter().map(|v| self.filter_fields_recursive(v, fields)).collect())
            }
            Value::Object(obj) => {
                // Check for nested data/results
                if let Some(results) = obj.get("results") {
                    if results.is_array() {
                        let mut new_obj = obj.clone();
                        new_obj.insert("results".to_string(), self.filter_fields_recursive(results.clone(), fields));
                        return Value::Object(new_obj);
                    }
                }
                if let Some(data) = obj.get("data") {
                    if data.is_array() {
                        let mut new_obj = obj.clone();
                        new_obj.insert("data".to_string(), self.filter_fields_recursive(data.clone(), fields));
                        return Value::Object(new_obj);
                    }
                }
                
                // Filter object fields
                let filtered: serde_json::Map<String, Value> = obj
                    .iter()
                    .filter(|(k, _)| fields.iter().any(|f| f == *k))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                Value::Object(filtered)
            }
            other => other,
        }
    }
    
    /// Format as NDJSON stream
    fn format_stream(&self, data: &Value) -> String {
        let arr = self.extract_array(data);
        if arr.is_empty() {
            return String::new();
        }
        
        arr.iter()
            .map(|item| serde_json::to_string(item).unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n")
    }
    
    /// Format as CSV
    fn format_csv(&self, data: &Value) -> String {
        let arr = self.extract_array(data);
        if arr.is_empty() {
            return String::new();
        }
        
        // Get headers from first object
        let headers: Vec<String> = arr[0].as_object()
            .map(|obj| obj.keys().cloned().collect())
            .unwrap_or_default();
        
        let mut lines = vec![headers.join(",")];
        
        for item in &arr {
            let row: Vec<String> = headers.iter().map(|h| {
                match item.get(h) {
                    Some(Value::String(s)) => self.escape_csv(s),
                    Some(Value::Number(n)) => n.to_string(),
                    Some(Value::Bool(b)) => b.to_string(),
                    Some(Value::Null) | None => String::new(),
                    Some(v) => self.escape_csv(&v.to_string()),
                }
            }).collect();
            lines.push(row.join(","));
        }
        
        lines.join("\n")
    }
    
    fn escape_csv(&self, value: &str) -> String {
        if value.contains(',') || value.contains('"') || value.contains('\n') {
            format!("\"{}\"", value.replace('"', "\"\""))
        } else {
            value.to_string()
        }
    }
    
    /// Format as table
    fn format_table(&self, data: &Value) -> String {
        let arr = self.extract_array(data);
        if arr.is_empty() {
            return "No data".to_string();
        }
        
        // Get headers
        let headers: Vec<String> = arr[0].as_object()
            .map(|obj| obj.keys().cloned().collect())
            .unwrap_or_default();
        
        if headers.is_empty() {
            return "No data".to_string();
        }
        
        // Calculate column widths
        let mut widths: Vec<usize> = headers.iter().map(|h| h.len()).collect();
        for item in &arr {
            for (i, h) in headers.iter().enumerate() {
                let val = self.format_value(item.get(h));
                widths[i] = widths[i].max(val.len());
            }
        }
        
        // Build table
        let mut lines = Vec::new();
        
        // Header
        let header: Vec<String> = headers.iter().enumerate()
            .map(|(i, h)| format!("{:width$}", h, width = widths[i]))
            .collect();
        lines.push(header.join(" | "));
        
        // Separator
        let sep: Vec<String> = widths.iter().map(|w| "-".repeat(*w)).collect();
        lines.push(sep.join("-+-"));
        
        // Rows
        for item in &arr {
            let row: Vec<String> = headers.iter().enumerate()
                .map(|(i, h)| {
                    let val = self.format_value(item.get(h));
                    format!("{:width$}", val, width = widths[i])
                })
                .collect();
            lines.push(row.join(" | "));
        }
        
        lines.join("\n")
    }
    
    fn format_value(&self, value: Option<&Value>) -> String {
        match value {
            None | Some(Value::Null) => String::new(),
            Some(Value::Number(n)) => {
                if let Some(f) = n.as_f64() {
                    let abs = f.abs();
                    if abs >= 1_000_000.0 {
                        format!("{:.2}M", f / 1_000_000.0)
                    } else if abs >= 1_000.0 {
                        format!("{:.2}K", f / 1_000.0)
                    } else if abs == 0.0 {
                        "0".to_string()
                    } else if abs < 1.0 {
                        format!("{:.4}", f)
                    } else {
                        format!("{:.2}", f)
                    }
                } else {
                    n.to_string()
                }
            }
            Some(Value::String(s)) => s.clone(),
            Some(Value::Bool(b)) => b.to_string(),
            Some(v) => v.to_string(),
        }
    }
    
    /// Extract array from response (handles nested data/results)
    fn extract_array(&self, data: &Value) -> Vec<Value> {
        match data {
            Value::Array(arr) => arr.clone(),
            Value::Object(obj) => {
                if let Some(Value::Array(arr)) = obj.get("data") {
                    return arr.clone();
                }
                if let Some(Value::Array(arr)) = obj.get("results") {
                    return arr.clone();
                }
                if let Some(Value::Object(inner)) = obj.get("data") {
                    if let Some(Value::Array(arr)) = inner.get("results") {
                        return arr.clone();
                    }
                }
                vec![data.clone()]
            }
            _ => vec![],
        }
    }
}

// =================== Config Commands ===================

/// Save API key to config
pub fn login(api_key: &str) -> Result<()> {
    let config = Config {
        api_key: Some(api_key.to_string()),
        base_url: None,
    };
    save_config(&config).map_err(|e| NansenError::new(&e.to_string(), ErrorCode::Unknown))?;
    Ok(())
}

/// Delete saved config
pub fn logout() -> Result<()> {
    if delete_config() {
        Ok(())
    } else {
        Err(NansenError::new("No config file found", ErrorCode::NotFound))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_args_command_only() {
        let args = vec!["smart-money".to_string()];
        let cli = CliArgs::parse(&args);
        assert_eq!(cli.command, Some("smart-money".to_string()));
        assert_eq!(cli.subcommand, None);
    }
    
    #[test]
    fn test_parse_args_with_subcommand() {
        let args = vec!["smart-money".to_string(), "netflow".to_string()];
        let cli = CliArgs::parse(&args);
        assert_eq!(cli.command, Some("smart-money".to_string()));
        assert_eq!(cli.subcommand, Some("netflow".to_string()));
    }
    
    #[test]
    fn test_parse_args_with_options() {
        let args = vec![
            "token".to_string(),
            "screener".to_string(),
            "--chain".to_string(),
            "solana".to_string(),
            "--limit".to_string(),
            "10".to_string(),
        ];
        let cli = CliArgs::parse(&args);
        assert_eq!(cli.get_string("chain"), Some("solana".to_string()));
        assert_eq!(cli.get_int("limit"), Some(10));
    }
    
    #[test]
    fn test_parse_args_with_flags() {
        let args = vec![
            "smart-money".to_string(),
            "netflow".to_string(),
            "--pretty".to_string(),
            "--table".to_string(),
        ];
        let cli = CliArgs::parse(&args);
        assert!(cli.get_flag("pretty"));
        assert!(cli.get_flag("table"));
    }
    
    #[test]
    fn test_parse_args_json_value() {
        let args = vec![
            "smart-money".to_string(),
            "netflow".to_string(),
            "--filters".to_string(),
            r#"{"only_smart_money":true}"#.to_string(),
        ];
        let cli = CliArgs::parse(&args);
        let filters = cli.get_json("filters").unwrap();
        assert_eq!(filters["only_smart_money"], true);
    }
}
