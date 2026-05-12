#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env};

use crate::{PriceOracleContract, PriceOracleContractClient};

fn setup() -> (Env, Address, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let xlm = Address::generate(&env);
    let usdc = Address::generate(&env);
    let eurc = Address::generate(&env);
    (env, admin, xlm, usdc, eurc)
}

fn deploy_oracle<'a>(
    env: &'a Env,
    admin: &Address,
    xlm: &Address,
    usdc: &Address,
    eurc: &Address,
) -> PriceOracleContractClient<'a> {
    let id = env.register_contract(None, PriceOracleContract);
    let client = PriceOracleContractClient::new(env, &id);
    client.initialize(admin, xlm, usdc, eurc);
    client
}

#[test]
fn test_default_prices() {
    let (env, admin, xlm, usdc, eurc) = setup();
    let oracle = deploy_oracle(&env, &admin, &xlm, &usdc, &eurc);

    assert_eq!(oracle.get_price(&xlm), 1_200_000);
    assert_eq!(oracle.get_price(&usdc), 10_000_000);
    assert_eq!(oracle.get_price(&eurc), 10_800_000);
}

#[test]
fn test_admin_can_update_price() {
    let (env, admin, xlm, usdc, eurc) = setup();
    let oracle = deploy_oracle(&env, &admin, &xlm, &usdc, &eurc);

    oracle.update_price(&xlm, &2_000_000); // $0.20
    assert_eq!(oracle.get_price(&xlm), 2_000_000);
}

#[test]
#[should_panic(expected = "price must be positive")]
fn test_update_price_zero_panics() {
    let (env, admin, xlm, usdc, eurc) = setup();
    let oracle = deploy_oracle(&env, &admin, &xlm, &usdc, &eurc);
    oracle.update_price(&xlm, &0);
}

#[test]
#[should_panic(expected = "price not set")]
fn test_get_unknown_asset_panics() {
    let (env, admin, xlm, usdc, eurc) = setup();
    let oracle = deploy_oracle(&env, &admin, &xlm, &usdc, &eurc);
    let unknown = Address::generate(&env);
    oracle.get_price(&unknown);
}
