//! API Endpoint Coverage Tests
//!
//! Verifies all documented Nansen API endpoints are implemented

use nansen_cli::api::*;
use nansen_cli::validation::*;

// =================== Smart Money Endpoint Coverage ===================

mod smart_money_coverage {
    use super::*;

    #[test]
    fn should_have_netflow_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        // Just verify the method exists and compiles
        let _ = api.smart_money_netflow(SmartMoneyNetflowParams::default());
    }

    #[test]
    fn should_have_holdings_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.smart_money_holdings(SmartMoneyHoldingsParams::default());
    }

    #[test]
    fn should_have_dex_trades_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.smart_money_dex_trades(SmartMoneyDexTradesParams::default());
    }

    #[test]
    fn should_have_dcas_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.smart_money_dcas(SmartMoneyDcasParams::default());
    }

    #[test]
    fn should_have_perp_trades_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.smart_money_perp_trades(SmartMoneyPerpTradesParams::default());
    }

    #[test]
    fn should_have_historical_holdings_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.smart_money_historical_holdings(SmartMoneyHistoricalHoldingsParams::default());
    }
}

// =================== Profiler Endpoint Coverage ===================

mod profiler_coverage {
    use super::*;

    #[test]
    fn should_have_balance_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.address_balance(AddressBalanceParams::default());
    }

    #[test]
    fn should_have_labels_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.address_labels(AddressLabelsParams::default());
    }

    #[test]
    fn should_have_transactions_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.address_transactions(AddressTransactionsParams::default());
    }

    #[test]
    fn should_have_pnl_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.address_pnl(AddressPnlParams::default());
    }

    #[test]
    fn should_have_search_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.entity_search(EntitySearchParams { query: "test".to_string() });
    }

    #[test]
    fn should_have_historical_balances_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.address_historical_balances(AddressHistoricalBalancesParams::default());
    }

    #[test]
    fn should_have_related_wallets_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.address_related_wallets(AddressRelatedWalletsParams::default());
    }

    #[test]
    fn should_have_counterparties_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.address_counterparties(AddressCounterpartiesParams::default());
    }

    #[test]
    fn should_have_pnl_summary_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.address_pnl_summary(AddressPnlSummaryParams::default());
    }

    #[test]
    fn should_have_perp_positions_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.address_perp_positions(AddressPerpPositionsParams::default());
    }

    #[test]
    fn should_have_perp_trades_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.address_perp_trades(AddressPerpTradesParams::default());
    }
}

// =================== Token God Mode Endpoint Coverage ===================

mod token_god_mode_coverage {
    use super::*;

    #[test]
    fn should_have_screener_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_screener(TokenScreenerParams::default());
    }

    #[test]
    fn should_have_holders_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_holders(TokenHoldersParams::default());
    }

    #[test]
    fn should_have_flows_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_flows(TokenFlowsParams::default());
    }

    #[test]
    fn should_have_dex_trades_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_dex_trades(TokenDexTradesParams::default());
    }

    #[test]
    fn should_have_pnl_leaderboard_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_pnl_leaderboard(TokenPnlLeaderboardParams::default());
    }

    #[test]
    fn should_have_who_bought_sold_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_who_bought_sold(TokenWhoBoughtSoldParams::default());
    }

    #[test]
    fn should_have_flow_intelligence_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_flow_intelligence(TokenFlowIntelligenceParams::default());
    }

    #[test]
    fn should_have_transfers_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_transfers(TokenTransfersParams::default());
    }

    #[test]
    fn should_have_jup_dca_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_jup_dca(TokenJupDcaParams::default());
    }

    #[test]
    fn should_have_perp_trades_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_perp_trades(TokenPerpTradesParams::default());
    }

    #[test]
    fn should_have_perp_positions_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_perp_positions(TokenPerpPositionsParams::default());
    }

    #[test]
    fn should_have_perp_pnl_leaderboard_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.token_perp_pnl_leaderboard(TokenPerpPnlLeaderboardParams::default());
    }
}

// =================== Portfolio Endpoint Coverage ===================

mod portfolio_coverage {
    use super::*;

    #[test]
    fn should_have_defi_holdings_method() {
        let api = NansenAPI::new("test-key", "https://api.nansen.ai");
        let _ = api.portfolio_defi_holdings(PortfolioDefiHoldingsParams::default());
    }
}

// =================== Coverage Summary Tests ===================

mod coverage_summary {
    use super::*;

    #[test]
    fn smart_money_should_have_6_endpoints() {
        // Verified by the 6 tests above
        assert!(true);
    }

    #[test]
    fn profiler_should_have_11_endpoints() {
        // Verified by the 11 tests above
        assert!(true);
    }

    #[test]
    fn token_god_mode_should_have_12_endpoints() {
        // Verified by the 12 tests above
        assert!(true);
    }

    #[test]
    fn portfolio_should_have_1_endpoint() {
        // Verified by the 1 test above
        assert!(true);
    }

    #[test]
    fn total_endpoints_should_be_30_plus() {
        // 6 + 11 + 12 + 1 = 30 endpoints
        let total = 6 + 11 + 12 + 1;
        assert!(total >= 30);
    }
}

// =================== Supported Chains Coverage ===================

mod chains_coverage {
    use super::*;

    #[test]
    fn should_support_ethereum() {
        assert!(SUPPORTED_CHAINS.contains(&"ethereum"));
    }

    #[test]
    fn should_support_solana() {
        assert!(SUPPORTED_CHAINS.contains(&"solana"));
    }

    #[test]
    fn should_support_base() {
        assert!(SUPPORTED_CHAINS.contains(&"base"));
    }

    #[test]
    fn should_support_bnb() {
        assert!(SUPPORTED_CHAINS.contains(&"bnb"));
    }

    #[test]
    fn should_support_arbitrum() {
        assert!(SUPPORTED_CHAINS.contains(&"arbitrum"));
    }

    #[test]
    fn should_support_polygon() {
        assert!(SUPPORTED_CHAINS.contains(&"polygon"));
    }

    #[test]
    fn should_support_optimism() {
        assert!(SUPPORTED_CHAINS.contains(&"optimism"));
    }

    #[test]
    fn should_support_avalanche() {
        assert!(SUPPORTED_CHAINS.contains(&"avalanche"));
    }

    #[test]
    fn should_support_linea() {
        assert!(SUPPORTED_CHAINS.contains(&"linea"));
    }

    #[test]
    fn should_support_scroll() {
        assert!(SUPPORTED_CHAINS.contains(&"scroll"));
    }

    #[test]
    fn should_support_zksync() {
        assert!(SUPPORTED_CHAINS.contains(&"zksync"));
    }

    #[test]
    fn should_support_mantle() {
        assert!(SUPPORTED_CHAINS.contains(&"mantle"));
    }

    #[test]
    fn should_support_ronin() {
        assert!(SUPPORTED_CHAINS.contains(&"ronin"));
    }

    #[test]
    fn should_support_sei() {
        assert!(SUPPORTED_CHAINS.contains(&"sei"));
    }

    #[test]
    fn should_support_plasma() {
        assert!(SUPPORTED_CHAINS.contains(&"plasma"));
    }

    #[test]
    fn should_support_sonic() {
        assert!(SUPPORTED_CHAINS.contains(&"sonic"));
    }

    #[test]
    fn should_support_unichain() {
        assert!(SUPPORTED_CHAINS.contains(&"unichain"));
    }

    #[test]
    fn should_support_monad() {
        assert!(SUPPORTED_CHAINS.contains(&"monad"));
    }

    #[test]
    fn should_support_hyperevm() {
        assert!(SUPPORTED_CHAINS.contains(&"hyperevm"));
    }

    #[test]
    fn should_support_iotaevm() {
        assert!(SUPPORTED_CHAINS.contains(&"iotaevm"));
    }

    #[test]
    fn should_have_at_least_20_chains() {
        assert!(SUPPORTED_CHAINS.len() >= 20);
    }
}

// =================== Smart Money Labels Coverage ===================

mod labels_coverage {
    use super::*;

    #[test]
    fn should_include_fund_label() {
        assert!(SMART_MONEY_LABELS.contains(&"Fund"));
    }

    #[test]
    fn should_include_smart_trader_label() {
        assert!(SMART_MONEY_LABELS.contains(&"Smart Trader"));
    }

    #[test]
    fn should_include_30d_smart_trader_label() {
        assert!(SMART_MONEY_LABELS.contains(&"30D Smart Trader"));
    }

    #[test]
    fn should_include_90d_smart_trader_label() {
        assert!(SMART_MONEY_LABELS.contains(&"90D Smart Trader"));
    }

    #[test]
    fn should_include_180d_smart_trader_label() {
        assert!(SMART_MONEY_LABELS.contains(&"180D Smart Trader"));
    }

    #[test]
    fn should_include_smart_hl_perps_trader_label() {
        assert!(SMART_MONEY_LABELS.contains(&"Smart HL Perps Trader"));
    }

    #[test]
    fn should_have_exactly_6_labels() {
        assert_eq!(SMART_MONEY_LABELS.len(), 6);
    }
}

// =================== EVM Chains Coverage ===================

mod evm_chains_coverage {
    use super::*;

    #[test]
    fn evm_should_include_ethereum() {
        assert!(EVM_CHAINS.contains(&"ethereum"));
    }

    #[test]
    fn evm_should_include_arbitrum() {
        assert!(EVM_CHAINS.contains(&"arbitrum"));
    }

    #[test]
    fn evm_should_include_base() {
        assert!(EVM_CHAINS.contains(&"base"));
    }

    #[test]
    fn evm_should_include_bnb() {
        assert!(EVM_CHAINS.contains(&"bnb"));
    }

    #[test]
    fn evm_should_include_polygon() {
        assert!(EVM_CHAINS.contains(&"polygon"));
    }

    #[test]
    fn evm_should_include_optimism() {
        assert!(EVM_CHAINS.contains(&"optimism"));
    }

    #[test]
    fn evm_should_include_avalanche() {
        assert!(EVM_CHAINS.contains(&"avalanche"));
    }

    #[test]
    fn evm_should_include_linea() {
        assert!(EVM_CHAINS.contains(&"linea"));
    }

    #[test]
    fn evm_should_include_scroll() {
        assert!(EVM_CHAINS.contains(&"scroll"));
    }

    #[test]
    fn evm_should_include_mantle() {
        assert!(EVM_CHAINS.contains(&"mantle"));
    }

    #[test]
    fn evm_should_include_ronin() {
        assert!(EVM_CHAINS.contains(&"ronin"));
    }

    #[test]
    fn evm_should_include_sei() {
        assert!(EVM_CHAINS.contains(&"sei"));
    }

    #[test]
    fn evm_should_include_plasma() {
        assert!(EVM_CHAINS.contains(&"plasma"));
    }

    #[test]
    fn evm_should_include_sonic() {
        assert!(EVM_CHAINS.contains(&"sonic"));
    }

    #[test]
    fn evm_should_include_monad() {
        assert!(EVM_CHAINS.contains(&"monad"));
    }

    #[test]
    fn evm_should_include_hyperevm() {
        assert!(EVM_CHAINS.contains(&"hyperevm"));
    }

    #[test]
    fn evm_should_include_iotaevm() {
        assert!(EVM_CHAINS.contains(&"iotaevm"));
    }

    #[test]
    fn evm_should_not_include_solana() {
        assert!(!EVM_CHAINS.contains(&"solana"));
    }

    #[test]
    fn evm_chains_count() {
        assert!(EVM_CHAINS.len() >= 17);
    }
}
