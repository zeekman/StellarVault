#![cfg(test)]

use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

use crate::{VaultContract, VaultContractClient};

// ── Helpers ───────────────────────────────────────────────────────────────────

fn setup() -> (Env, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    // Deploy a mock SAC token.
    let asset_id = env.register_stellar_asset_contract_v2(admin.clone());
    let asset = asset_id.address();

    // Mint tokens to user.
    StellarAssetClient::new(&env, &asset).mint(&user, &1_000_000_000);

    (env, admin, user, asset)
}

fn deploy_vault(env: &Env, admin: &Address) -> VaultContractClient {
    let contract_id = env.register_contract(None, VaultContract);
    let client = VaultContractClient::new(env, &contract_id);
    client.initialize(admin);
    client
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[test]
fn test_deposit_increases_balance() {
    let (env, admin, user, asset) = setup();
    let vault = deploy_vault(&env, &admin);

    // Approve vault to pull tokens.
    TokenClient::new(&env, &asset).approve(
        &user,
        &vault.address,
        &500_000_000,
        &(env.ledger().sequence() + 1000),
    );

    vault.deposit(&user, &asset, &500_000_000);

    assert_eq!(vault.get_balance(&user, &asset), 500_000_000);
}

#[test]
fn test_withdraw_returns_tokens() {
    let (env, admin, user, asset) = setup();
    let vault = deploy_vault(&env, &admin);

    TokenClient::new(&env, &asset).approve(
        &user,
        &vault.address,
        &500_000_000,
        &(env.ledger().sequence() + 1000),
    );
    vault.deposit(&user, &asset, &500_000_000);
    vault.withdraw(&user, &asset, &500_000_000);

    assert_eq!(vault.get_balance(&user, &asset), 0);
    // User should have their tokens back.
    assert_eq!(TokenClient::new(&env, &asset).balance(&user), 1_000_000_000);
}

#[test]
fn test_interest_accrues_over_ledgers() {
    let (env, admin, user, asset) = setup();
    let vault = deploy_vault(&env, &admin);

    TokenClient::new(&env, &asset).approve(
        &user,
        &vault.address,
        &1_000_000_000,
        &(env.ledger().sequence() + 100_000),
    );
    vault.deposit(&user, &asset, &1_000_000_000);

    // Advance 1_000_000 ledgers.
    env.ledger().with_mut(|l| l.sequence_number += 1_000_000);
    vault.accrue_interest(&asset);

    let balance = vault.get_balance(&user, &asset);
    // With DEFAULT_RATE=8 per 1e9 and 1M ledgers: interest = 1e9 × 8 × 1M / 1e9 = 8_000_000
    assert!(balance > 1_000_000_000, "interest should have accrued");
}

#[test]
#[should_panic(expected = "amount must be positive")]
fn test_deposit_zero_panics() {
    let (env, admin, user, asset) = setup();
    let vault = deploy_vault(&env, &admin);
    vault.deposit(&user, &asset, &0);
}

#[test]
#[should_panic(expected = "insufficient balance")]
fn test_withdraw_more_than_deposited_panics() {
    let (env, admin, user, asset) = setup();
    let vault = deploy_vault(&env, &admin);

    TokenClient::new(&env, &asset).approve(
        &user,
        &vault.address,
        &100_000_000,
        &(env.ledger().sequence() + 1000),
    );
    vault.deposit(&user, &asset, &100_000_000);
    vault.withdraw(&user, &asset, &200_000_000);
}

#[test]
fn test_multiple_users_share_pool() {
    let (env, admin, user1, asset) = setup();
    env.mock_all_auths();
    let user2 = Address::generate(&env);
    StellarAssetClient::new(&env, &asset).mint(&user2, &1_000_000_000);

    let vault = deploy_vault(&env, &admin);

    let seq = env.ledger().sequence();
    TokenClient::new(&env, &asset).approve(&user1, &vault.address, &500_000_000, &(seq + 1000));
    TokenClient::new(&env, &asset).approve(&user2, &vault.address, &500_000_000, &(seq + 1000));

    vault.deposit(&user1, &asset, &500_000_000);
    vault.deposit(&user2, &asset, &500_000_000);

    // Each user owns half the pool.
    assert_eq!(vault.get_balance(&user1, &asset), 500_000_000);
    assert_eq!(vault.get_balance(&user2, &asset), 500_000_000);
}
