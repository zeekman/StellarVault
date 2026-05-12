#![cfg(test)]

//! Liquidation contract tests use mock implementations of the oracle and pool
//! contracts to avoid requiring compiled WASM artifacts at test time.
//!
//! The liquidation contract's cross-contract calls (contractimport!) are
//! exercised via the testutils mock environment.

use soroban_sdk::{
    testutils::Address as _,
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

// Re-export the contracts under test.
use crate::{LiquidationContract, LiquidationContractClient};

// Import sibling contracts for mock deployment.
use lending_pool_contract::{LendingPoolContract, LendingPoolContractClient};
use price_oracle_contract::{PriceOracleContract, PriceOracleContractClient};

// ── Helpers ───────────────────────────────────────────────────────────────────

struct TestEnv {
    env: Env,
    admin: Address,
    borrower: Address,
    liquidator: Address,
    col_asset: Address,
    borrow_asset: Address,
    oracle: PriceOracleContractClient<'static>,
    pool: LendingPoolContractClient<'static>,
    liq: LiquidationContractClient<'static>,
}

fn setup() -> TestEnv {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let borrower = Address::generate(&env);
    let liquidator = Address::generate(&env);

    let col_id = env.register_stellar_asset_contract_v2(admin.clone());
    let borrow_id = env.register_stellar_asset_contract_v2(admin.clone());
    let col_asset = col_id.address();
    let borrow_asset = borrow_id.address();

    // Mint tokens.
    StellarAssetClient::new(&env, &col_asset).mint(&borrower, &10_000_000_000);
    StellarAssetClient::new(&env, &borrow_asset).mint(&admin, &10_000_000_000);
    StellarAssetClient::new(&env, &borrow_asset).mint(&liquidator, &10_000_000_000);

    // Deploy oracle.
    let oracle_id = env.register_contract(None, PriceOracleContract);
    let oracle = PriceOracleContractClient::new(&env, &oracle_id);
    oracle.initialize(&admin, &col_asset, &borrow_asset, &borrow_asset);

    // Deploy pool.
    let pool_id = env.register_contract(None, LendingPoolContract);
    let pool = LendingPoolContractClient::new(&env, &pool_id);
    pool.initialize(&admin);

    // Seed pool liquidity.
    TokenClient::new(&env, &borrow_asset).approve(
        &admin,
        &pool_id,
        &5_000_000_000,
        &(env.ledger().sequence() + 10_000),
    );
    pool.provide_liquidity(&admin, &borrow_asset, &5_000_000_000);

    // Deploy liquidation contract.
    let liq_id = env.register_contract(None, LiquidationContract);
    let liq = LiquidationContractClient::new(&env, &liq_id);
    liq.initialize(&admin, &oracle_id, &pool_id);

    // Unsafe transmute lifetimes for test convenience (env lives for test scope).
    let oracle = unsafe {
        core::mem::transmute::<PriceOracleContractClient<'_>, PriceOracleContractClient<'static>>(
            oracle,
        )
    };
    let pool = unsafe {
        core::mem::transmute::<LendingPoolContractClient<'_>, LendingPoolContractClient<'static>>(
            pool,
        )
    };
    let liq = unsafe {
        core::mem::transmute::<LiquidationContractClient<'_>, LiquidationContractClient<'static>>(
            liq,
        )
    };

    TestEnv {
        env,
        admin,
        borrower,
        liquidator,
        col_asset,
        borrow_asset,
        oracle,
        pool,
        liq,
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[test]
fn test_healthy_position_not_liquidatable() {
    let t = setup();

    // Borrow with 130 % collateral — healthy.
    let borrow_amount = 1_000_000_000_i128;
    let collateral_amount = 1_300_000_000_i128;

    TokenClient::new(&t.env, &t.col_asset).approve(
        &t.borrower,
        &t.pool.address,
        &collateral_amount,
        &(t.env.ledger().sequence() + 1000),
    );
    t.pool.borrow(
        &t.borrower,
        &t.col_asset,
        &t.borrow_asset,
        &collateral_amount,
        &borrow_amount,
    );

    // Health factor should be ≥ 1e9.
    let health = t.liq.check_health(&0);
    assert!(health >= 1_000_000_000, "should be healthy: {}", health);
}

#[test]
#[should_panic(expected = "position is healthy")]
fn test_cannot_liquidate_healthy_position() {
    let t = setup();

    let borrow_amount = 1_000_000_000_i128;
    let collateral_amount = 1_300_000_000_i128;

    TokenClient::new(&t.env, &t.col_asset).approve(
        &t.borrower,
        &t.pool.address,
        &collateral_amount,
        &(t.env.ledger().sequence() + 1000),
    );
    t.pool.borrow(
        &t.borrower,
        &t.col_asset,
        &t.borrow_asset,
        &collateral_amount,
        &borrow_amount,
    );

    t.liq.liquidate(&t.liquidator, &0);
}

#[test]
fn test_liquidation_when_collateral_price_drops() {
    let t = setup();

    // Open loan at 130 % collateral.
    let borrow_amount = 1_000_000_000_i128;
    let collateral_amount = 1_300_000_000_i128;

    TokenClient::new(&t.env, &t.col_asset).approve(
        &t.borrower,
        &t.pool.address,
        &collateral_amount,
        &(t.env.ledger().sequence() + 10_000),
    );
    t.pool.borrow(
        &t.borrower,
        &t.col_asset,
        &t.borrow_asset,
        &collateral_amount,
        &borrow_amount,
    );

    // Drop collateral price by 50 % → position becomes undercollateralised.
    // col_asset was seeded as XLM at 1_200_000; drop to 600_000.
    t.oracle.update_price(&t.col_asset, &600_000);

    let health = t.liq.check_health(&0);
    assert!(health < 1_000_000_000, "should be unhealthy: {}", health);

    // Liquidator approves debt repayment.
    TokenClient::new(&t.env, &t.borrow_asset).approve(
        &t.liquidator,
        &t.liq.address,
        &borrow_amount,
        &(t.env.ledger().sequence() + 1000),
    );

    t.liq.liquidate(&t.liquidator, &0);

    // Liquidator should have received collateral (≤ collateral_amount).
    let liq_col_balance = TokenClient::new(&t.env, &t.col_asset).balance(&t.liquidator);
    assert!(liq_col_balance > 0, "liquidator should receive collateral");
}
