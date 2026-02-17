# CLAUDE.md - Agent Instructions for nansen-rust-cli

## What is this?

A Rust CLI for the Nansen API. Use it to query blockchain analytics data: Smart Money flows, wallet profiling, token metrics.

## Quick Reference

```bash
# Get schema (discover all commands)
nansen schema

# Smart Money
nansen smart-money netflow --chain solana --limit 10
nansen smart-money holdings --chain ethereum

# Wallet lookup
nansen profiler balance --address 0x... --chain ethereum
nansen profiler labels --address 0x...
nansen profiler search --query "Binance"

# Token analysis
nansen token screener --chain solana --timeframe 24h
nansen token holders --token TOKEN_ADDRESS --chain solana
```

## Key Options

- `--cache` — Cache responses (3ms vs 800ms)
- `--pretty` — Human-readable JSON
- `--table` — ASCII table output
- `--fields X,Y,Z` — Only include specific fields
- `--limit N` — Number of results
- `--chain X` — ethereum, solana, base, etc.

## Supported Chains

ethereum, solana, base, bnb, arbitrum, polygon, optimism, avalanche, linea, scroll, zksync, mantle, ronin, sei, plasma, sonic, unichain, monad, hyperevm, iotaevm

## Error Handling

Errors return JSON with `success: false`, `error`, and `code`. Common codes:
- `UNAUTHORIZED` — Bad/missing API key
- `RATE_LIMITED` — Too many requests (auto-retries)
- `INVALID_ADDRESS` — Bad wallet address format
- `CREDITS_EXHAUSTED` — No API credits left

## Tips

1. Use `--cache` for repeated queries (240x faster)
2. Use `nansen schema` to discover available endpoints
3. Validation errors return instantly without hitting network
4. Use `--fields` to reduce output size
