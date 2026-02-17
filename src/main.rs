//! Nansen CLI Entry Point

use nansen_cli::{Cli, CliArgs, NansenAPI};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    
    if args.is_empty() || args.iter().any(|a| a == "help" || a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("nansen {}", VERSION);
        return ExitCode::SUCCESS;
    }

    if args.first().map(|s| s.as_str()) == Some("schema") {
        print_schema();
        return ExitCode::SUCCESS;
    }

    if args.first().map(|s| s.as_str()) == Some("login") {
        return handle_login(&args);
    }

    if args.first().map(|s| s.as_str()) == Some("logout") {
        return handle_logout();
    }

    if args.first().map(|s| s.as_str()) == Some("clear-cache") {
        return handle_clear_cache();
    }

    // Parse CLI args first to get options
    let cli_args = CliArgs::parse(&args);
    
    // Build API options from CLI flags
    let mut options = nansen_cli::api::ApiOptions::default();
    
    // Cache options
    if cli_args.get_flag("cache") {
        options.cache.enabled = true;
        if let Some(ttl) = cli_args.get_int("cache-ttl") {
            options.cache.ttl = ttl as u64;
        }
    }
    
    // Retry options
    if cli_args.get_flag("no-retry") {
        options.retry.max_retries = 0;
    } else if let Some(retries) = cli_args.get_int("retries") {
        options.retry.max_retries = retries as u32;
    }

    // Create API client with options
    match NansenAPI::from_config_with_options(options) {
        Ok(api) => {
            let cli = Cli::new(api, cli_args);
            
            match cli.run().await {
                Ok(data) => {
                    println!("{}", cli.format_output(data));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{}", serde_json::to_string(&e.to_json()).unwrap());
                    ExitCode::FAILURE
                }
            }
        }
        Err(e) => {
            eprintln!("{}", serde_json::to_string(&e.to_json()).unwrap());
            ExitCode::FAILURE
        }
    }
}

fn handle_login(args: &[String]) -> ExitCode {
    let _api_key = args.get(1).map(|s| s.as_str()).or_else(|| {
        std::env::var("NANSEN_API_KEY").ok().as_deref().map(|_| {
            // Can't return reference to temporary, so handle differently
            ""
        })
    });
    
    // Try to get API key from args or env
    let key = if let Some(k) = args.get(1) {
        k.clone()
    } else if let Ok(k) = std::env::var("NANSEN_API_KEY") {
        k
    } else {
        eprintln!("Usage: nansen login <API_KEY>");
        eprintln!("Or set NANSEN_API_KEY environment variable");
        return ExitCode::FAILURE;
    };
    
    match nansen_cli::cli::login(&key) {
        Ok(_) => {
            println!("API key saved to ~/.nansen/config.json");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Failed to save config: {}", e);
            ExitCode::FAILURE
        }
    }
}

fn handle_logout() -> ExitCode {
    match nansen_cli::cli::logout() {
        Ok(_) => {
            println!("Credentials removed");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Failed to remove config: {}", e);
            ExitCode::FAILURE
        }
    }
}

fn handle_clear_cache() -> ExitCode {
    let count = nansen_cli::api::clear_cache();
    println!("Cleared {} cached responses", count);
    ExitCode::SUCCESS
}

fn print_help() {
    println!(r#"Nansen CLI v{} - Command-line interface for Nansen API

USAGE:
  nansen <command> [subcommand] [options]

COMMANDS:
  smart-money   Smart Money endpoints (netflow, holdings, dex-trades, etc.)
  profiler      Address profiler (balance, labels, transactions, pnl, etc.)
  token         Token God Mode (screener, holders, flows, etc.)
  portfolio     Portfolio endpoints (defi-holdings)
  login         Save API key to ~/.nansen/config.json
  logout        Remove saved credentials
  clear-cache   Clear cached responses
  schema        Output command schema as JSON
  help          Show this help message

SMART-MONEY SUBCOMMANDS:
  netflow              Token netflows from Smart Money wallets
  holdings             Current token holdings
  dex-trades           Recent DEX trades
  perp-trades          Perpetual futures trades (Hyperliquid)
  dcas                 Jupiter DCA orders
  historical-holdings  Historical holdings over time

PROFILER SUBCOMMANDS:
  balance              Current token balances
  labels               Address labels and tags
  transactions         Transaction history
  pnl                  Profit and loss data
  search               Search for entities by name
  historical-balances  Historical balance data
  related-wallets      Related wallet addresses
  counterparties       Transaction counterparties
  pnl-summary          PnL summary statistics
  perp-positions       Current perp positions
  perp-trades          Perp trade history

TOKEN SUBCOMMANDS:
  screener             Token screener with filters
  holders              Token holder breakdown
  flows                Token flow data
  dex-trades           DEX trades for token
  pnl                  PnL leaderboard
  who-bought-sold      Recent buyers and sellers
  flow-intelligence    Flow intelligence data
  transfers            Token transfers
  jup-dca              Jupiter DCA orders for token
  perp-trades          Perp trades for token
  perp-positions       Perp positions for token
  perp-pnl-leaderboard Perp PnL leaderboard

GLOBAL OPTIONS:
  --pretty, -p    Pretty-print JSON output
  --table, -t     Format output as table
  --stream, -s    Output as NDJSON (one JSON object per line)
  --format csv    Output as CSV
  --fields        Comma-separated list of fields to include
  --chain         Blockchain to query (default varies by command)
  --chains        Multiple chains as JSON array
  --limit         Number of results
  --page          Page number for pagination
  --sort          Sort field:direction (e.g., value_usd:desc)
  --filters       Additional filters as JSON
  --no-retry      Disable automatic retry on failures
  --retries N     Set max retry attempts (default: 3)
  --cache         Enable response caching
  --cache-ttl N   Cache TTL in seconds (default: 300)

EXAMPLES:
  nansen smart-money netflow --chain solana
  nansen smart-money holdings --chain ethereum --limit 50
  nansen profiler balance --address 0x... --chain ethereum
  nansen profiler search --query "Vitalik"
  nansen token screener --chain solana --timeframe 1h
  nansen token holders --token So11... --chain solana --smart-money

SUPPORTED CHAINS:
  ethereum, solana, base, bnb, arbitrum, polygon, optimism,
  avalanche, linea, scroll, zksync, mantle, ronin, sei,
  plasma, sonic, unichain, monad, hyperevm, iotaevm

SMART MONEY LABELS:
  Fund, Smart Trader, 30D Smart Trader, 90D Smart Trader,
  180D Smart Trader, Smart HL Perps Trader

For more info: https://docs.nansen.ai"#, VERSION);
}

fn print_schema() {
    let schema = serde_json::json!({
        "version": VERSION,
        "commands": {
            "smart-money": {
                "description": "Smart Money endpoints",
                "aliases": ["sm"],
                "subcommands": {
                    "netflow": {"description": "Token netflows from Smart Money wallets", "aliases": ["nf"]},
                    "holdings": {"description": "Current token holdings", "aliases": ["h"]},
                    "dex-trades": {"description": "Recent DEX trades", "aliases": ["trades", "dt"]},
                    "perp-trades": {"description": "Perpetual futures trades", "aliases": ["pt"]},
                    "dcas": {"description": "Jupiter DCA orders", "aliases": ["dca"]},
                    "historical-holdings": {"description": "Historical holdings over time", "aliases": ["hh"]}
                }
            },
            "profiler": {
                "description": "Address profiler endpoints",
                "aliases": ["profile", "p"],
                "subcommands": {
                    "balance": {"description": "Current token balances", "aliases": ["bal", "b"]},
                    "labels": {"description": "Address labels and tags", "aliases": ["l"]},
                    "transactions": {"description": "Transaction history", "aliases": ["txs", "tx"]},
                    "pnl": {"description": "Profit and loss data"},
                    "search": {"description": "Search for entities by name", "aliases": ["s"]},
                    "historical-balances": {"description": "Historical balance data", "aliases": ["hb"]},
                    "related-wallets": {"description": "Related wallet addresses", "aliases": ["related", "rw"]},
                    "counterparties": {"description": "Transaction counterparties", "aliases": ["cp"]},
                    "pnl-summary": {"description": "PnL summary statistics", "aliases": ["ps"]},
                    "perp-positions": {"description": "Current perp positions", "aliases": ["pp"]},
                    "perp-trades": {"description": "Perp trade history", "aliases": ["pt"]}
                }
            },
            "token": {
                "description": "Token God Mode endpoints",
                "aliases": ["t"],
                "subcommands": {
                    "screener": {"description": "Token screener with filters", "aliases": ["screen", "sc"]},
                    "holders": {"description": "Token holder breakdown", "aliases": ["h"]},
                    "flows": {"description": "Token flow data", "aliases": ["f"]},
                    "dex-trades": {"description": "DEX trades for token", "aliases": ["trades", "dt"]},
                    "pnl": {"description": "PnL leaderboard", "aliases": ["pnl-leaderboard"]},
                    "who-bought-sold": {"description": "Recent buyers and sellers", "aliases": ["wbs"]},
                    "flow-intelligence": {"description": "Flow intelligence data", "aliases": ["fi"]},
                    "transfers": {"description": "Token transfers", "aliases": ["tr"]},
                    "jup-dca": {"description": "Jupiter DCA orders for token", "aliases": ["dca"]},
                    "perp-trades": {"description": "Perp trades for token", "aliases": ["pt"]},
                    "perp-positions": {"description": "Perp positions for token", "aliases": ["pp"]},
                    "perp-pnl-leaderboard": {"description": "Perp PnL leaderboard", "aliases": ["ppl"]}
                }
            },
            "portfolio": {
                "description": "Portfolio endpoints",
                "subcommands": {
                    "defi": {"description": "DeFi holdings across protocols", "aliases": ["defi-holdings"]}
                }
            }
        },
        "globalOptions": {
            "pretty": {"type": "boolean", "short": "p", "description": "Pretty-print JSON output"},
            "table": {"type": "boolean", "short": "t", "description": "Format output as table"},
            "stream": {"type": "boolean", "short": "s", "description": "Output as NDJSON"},
            "format": {"type": "string", "enum": ["json", "csv"], "description": "Output format"},
            "fields": {"type": "string", "description": "Comma-separated fields to include"},
            "chain": {"type": "string", "description": "Blockchain to query"},
            "chains": {"type": "array", "description": "Multiple chains as JSON array"},
            "limit": {"type": "number", "description": "Number of results"},
            "page": {"type": "number", "description": "Page number"},
            "sort": {"type": "string", "description": "Sort field:direction"},
            "filters": {"type": "object", "description": "Additional filters as JSON"},
            "no-retry": {"type": "boolean", "description": "Disable retries"},
            "retries": {"type": "number", "description": "Max retry attempts"},
            "cache": {"type": "boolean", "description": "Enable caching"},
            "cache-ttl": {"type": "number", "description": "Cache TTL in seconds"}
        },
        "chains": [
            "ethereum", "solana", "base", "bnb", "arbitrum",
            "polygon", "optimism", "avalanche", "linea", "scroll",
            "zksync", "mantle", "ronin", "sei", "plasma",
            "sonic", "unichain", "monad", "hyperevm", "iotaevm"
        ],
        "smartMoneyLabels": [
            "Fund", "Smart Trader", "30D Smart Trader",
            "90D Smart Trader", "180D Smart Trader", "Smart HL Perps Trader"
        ]
    });
    println!("{}", serde_json::to_string(&schema).unwrap());
}
