#![cfg(test)]

use soroban_sdk::{
    testutils::Address as _,
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

use crate::{LendingPoolContract, LendingPoolContractClient};

// ── Helpers ───────────────────────────────────────────────────────────────────

fn setup() -> (Env, Address, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let col_id = env.register_stellar_asset_contract_v2(admin.clone());
    let borrow_id = env.register_stellar_asset_contract_v2(admin.clone());
    let collateral_asset = col_id.address();
    let borrow_asset = borrow_id.address();

    // Mint collateral to user, borrow asset to pool (via admin).
    StellarAssetClient::new(&env, &collateral_asset).mint(&user, &10_000_000_000);
    StellarAssetClient::new(&env, &borrow_asset).mint(&admin, &10_000_000_000);

    (env, admin, user, collateral_asset, borrow_asset)
}

fn deploy_pool(env: &Env, admin: &Address) -> LendingPoolContractClient {
    let id = env.register_contract(None, LendingPoolContract);
    let client = LendingPoolContractClient::new(env, &id);
    client.initialize(admin);
    client
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[test]
fn test_provide_liquidity() {
    let (env, admin, _user, _col, borrow_asset) = setup();
    let pool = deploy_pool(&env, &admin);

    TokenClient::new(&env, &borrow_asset).approve(
        &admin,
        &pool.address,
        &5_000_000_000,
        &(env.ledger().sequence() + 1000),
    );
    pool.provide_liquidity(&admin, &borrow_asset, &5_000_000_000);

    assert_eq!(pool.get_utilization_rate(&borrow_asset), 0);
}

#[test]
fn test_borrow_and_repay() {
    let (env, admin, user, col_asset, borrow_asset) = setup();
    let pool = deploy_pool(&env, &admin);

    // Seed pool with liquidity.
    TokenClient::new(&env, &borrow_asset).approve(
        &admin,
        &pool.address,
        &5_000_000_000,
        &(env.ledger().sequence() + 1000),
    );
    pool.provide_liquidity(&admin, &borrow_asset, &5_000_000_000);

    // User borrows 1000 with 1300 collateral (130 %).
    let borrow_amount = 1_000_000_000_i128;
    let collateral_amount = 1_300_000_000_i128;

    TokenClient::new(&env, &col_asset).approve(
        &user,
        &pool.address,
        &collateral_amount,
        &(env.ledger().sequence() + 1000),
    );
    pool.borrow(&user, &col_asset, &borrow_asset, &collateral_amount, &borrow_amount);

    // Utilisation should be 1000/5000 = 20 % = 200_000_000.
    assert_eq!(pool.get_utilization_rate(&borrow_asset), 200_000_000);

    // Repay: approve total_owed (principal + interest; interest ≈ 0 at same ledger).
    let loan = pool.get_loan(&0);
    assert_eq!(loan.borrow_amount, borrow_amount);

    TokenClient::new(&env, &borrow_asset).approve(
        &user,
        &pool.address,
        &borrow_amount,
        &(env.ledger().sequence() + 1000),
    );
    pool.repay(&user, &0, &borrow_amount);

    // Utilisation back to 0.
    assert_eq!(pool.get_utilization_rate(&borrow_asset), 0);
}

#[test]
#[should_panic(expected = "insufficient collateral")]
fn test_borrow_insufficient_collateral_panics() {
    let (env, admin, user, col_asset, borrow_asset) = setup();
    let pool = deploy_pool(&env, &admin);

    TokenClient::new(&env, &borrow_asset).approve(
        &admin,
        &pool.address,
        &5_000_000_000,
        &(env.ledger().sequence() + 1000),
    );
    pool.provide_liquidity(&admin, &borrow_asset, &5_000_000_000);

    // Only 100 % collateral — should fail.
    TokenClient::new(&env, &col_asset).approve(
        &user,
        &pool.address,
        &1_000_000_000,
        &(env.ledger().sequence() + 1000),
    );
    pool.borrow(&user, &col_asset, &borrow_asset, &1_000_000_000, &1_000_000_000);
}

#[test]
fn test_borrow_rate_increases_with_utilisation() {
    let (env, admin, user, col_asset, borrow_asset) = setup();
    let pool = deploy_pool(&env, &admin);

    TokenClient::new(&env, &borrow_asset).approve(
        &admin,
        &pool.address,
        &2_000_000_000,
        &(env.ledger().sequence() + 1000),
    );
    pool.provide_liquidity(&admin, &borrow_asset, &2_000_000_000);

    let rate_before = pool.get_borrow_rate(&borrow_asset);

    // Borrow 50 % of pool.
    TokenClient::new(&env, &col_asset).approve(
        &user,
        &pool.address,
        &1_300_000_000,
        &(env.ledger().sequence() + 1000),
    );
    pool.borrow(&user, &col_asset, &borrow_asset, &1_300_000_000, &1_000_000_000);

    let rate_after = pool.get_borrow_rate(&borrow_asset);
    assert!(rate_after > rate_before, "rate should increase with utilisation");
}
