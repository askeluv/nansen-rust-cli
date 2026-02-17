# nansen-rust-cli

A fast, lightweight command-line interface for the [Nansen API](https://docs.nansen.ai), designed for AI agents and automation.

## Features

- ⚡ **Fast**: 3-5ms startup, 4.4MB binary
- 🔄 **Caching**: Skip network calls for repeated queries (`--cache`)
- 🔁 **Retry**: Automatic retry with exponential backoff
- 📊 **Multiple formats**: JSON, pretty JSON, table, CSV, NDJSON
- 🤖 **AI-friendly**: Schema endpoint for agent introspection

## Installation

### From Source

```bash
git clone https://github.com/askeluv/nansen-rust-cli
cd nansen-rust-cli
cargo build --release
cp target/release/nansen ~/.local/bin/
```

### Binary

Download the latest release from [GitHub Releases](https://github.com/askeluv/nansen-rust-cli/releases).

## Quick Start

```bash
# Save your API key
nansen login YOUR_API_KEY

# Or use environment variable
export NANSEN_API_KEY=your_key

# Query Smart Money netflows
nansen smart-money netflow --chain solana

# With caching (240x faster on repeat queries)
nansen smart-money netflow --chain solana --cache

# Pretty output
nansen smart-money netflow --chain solana --pretty

# Table format
nansen token screener --chain solana --table

# Get schema (for AI agents)
nansen schema
```

## Commands

### Smart Money
```bash
nansen smart-money netflow      # Token netflows
nansen smart-money holdings     # Current holdings
nansen smart-money dex-trades   # DEX trading activity
nansen smart-money perp-trades  # Perpetual futures trades
nansen smart-money dcas         # Jupiter DCA orders
nansen smart-money historical-holdings
```

### Profiler (Wallet Analysis)
```bash
nansen profiler balance --address 0x...
nansen profiler labels --address 0x...
nansen profiler transactions --address 0x...
nansen profiler pnl --address 0x...
nansen profiler search --query "Vitalik"
nansen profiler related-wallets --address 0x...
nansen profiler counterparties --address 0x...
```

### Token God Mode
```bash
nansen token screener --chain solana
nansen token holders --token TOKEN_ADDRESS
nansen token flows --token TOKEN_ADDRESS
nansen token dex-trades --token TOKEN_ADDRESS
nansen token pnl --token TOKEN_ADDRESS
nansen token who-bought-sold --token TOKEN_ADDRESS
```

### Portfolio
```bash
nansen portfolio defi --address 0x...
```

## Global Options

| Option | Description |
|--------|-------------|
| `--pretty`, `-p` | Pretty-print JSON output |
| `--table`, `-t` | Format as ASCII table |
| `--stream`, `-s` | Output as NDJSON (newline-delimited JSON) |
| `--format csv` | Output as CSV |
| `--fields` | Comma-separated list of fields to include |
| `--chain` | Blockchain to query (default varies) |
| `--chains` | Multiple chains as JSON array |
| `--limit` | Number of results |
| `--page` | Page number for pagination |
| `--sort` | Sort field:direction (e.g., `value_usd:desc`) |
| `--filters` | Additional filters as JSON |
| `--cache` | Enable response caching |
| `--cache-ttl` | Cache TTL in seconds (default: 300) |
| `--no-retry` | Disable automatic retry |
| `--retries` | Max retry attempts (default: 3) |

## Supported Chains

ethereum, solana, base, bnb, arbitrum, polygon, optimism, avalanche, linea, scroll, zksync, mantle, ronin, sei, plasma, sonic, unichain, monad, hyperevm, iotaevm

## Smart Money Labels

- Fund
- Smart Trader
- 30D Smart Trader
- 90D Smart Trader
- 180D Smart Trader
- Smart HL Perps Trader

## Performance

| Metric | Value |
|--------|-------|
| Startup time | 3-5ms |
| Binary size | 4.4 MB |
| Cached request | 3-4ms |
| Uncached request | ~800ms (network bound) |

## Configuration

Config is stored in `~/.nansen/config.json`:

```json
{
  "apiKey": "your_api_key",
  "baseUrl": "https://api.nansen.ai"
}
```

Cache is stored in `~/.nansen/cache/`.

## For AI Agents

The `nansen schema` command outputs a JSON schema describing all available commands, options, and supported values. This enables AI agents to discover and use the CLI programmatically.

```bash
nansen schema | jq '.commands'
```

## Development

```bash
# Run tests
cargo test

# Build release
cargo build --release

# Run with debug output
RUST_LOG=debug cargo run -- smart-money netflow
```

## License

MIT
