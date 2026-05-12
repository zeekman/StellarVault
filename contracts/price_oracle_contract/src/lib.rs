#![no_std]

//! PriceOracleContract — mock USD price feed for testnet.
//!
//! Prices are stored as USD × 1e7 (7 decimal places, matching Stellar's
//! native precision).  Example: XLM = $0.12 → stored as 1_200_000.
//!
//! Pre-seeded defaults (set during `initialize`):
//!   XLM  → $0.12  (1_200_000)
//!   USDC → $1.00  (10_000_000)
//!   EURC → $1.08  (10_800_000)
//!
//! Only the admin may call `update_price`.
//! Anyone may call `get_price`.

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol};

// ── Storage keys ─────────────────────────────────────────────────────────────

#[contracttype]
pub enum DataKey {
    Admin,
    Price(Address),
}

// ── Contract ─────────────────────────────────────────────────────────────────

#[contract]
pub struct PriceOracleContract;

#[contractimpl]
impl PriceOracleContract {
    /// Initialise the oracle with an admin.
    /// Optionally seed default prices for well-known testnet assets by
    /// passing their contract addresses; pass `zero_address` to skip.
    pub fn initialize(
        env: Env,
        admin: Address,
        xlm_asset: Address,
        usdc_asset: Address,
        eurc_asset: Address,
    ) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialised");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);

        // Seed mock prices (USD × 1e7).
        env.storage()
            .persistent()
            .set(&DataKey::Price(xlm_asset), &1_200_000_i128); // $0.12
        env.storage()
            .persistent()
            .set(&DataKey::Price(usdc_asset), &10_000_000_i128); // $1.00
        env.storage()
            .persistent()
            .set(&DataKey::Price(eurc_asset), &10_800_000_i128); // $1.08
    }

    /// Return the USD price (× 1e7) for `asset`.
    /// Panics if no price has been set.
    pub fn get_price(env: Env, asset: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Price(asset))
            .expect("price not set")
    }

    /// Update the price for `asset`.  Admin only.
    pub fn update_price(env: Env, asset: Address, price: i128) {
        Self::require_admin(&env);
        assert!(price > 0, "price must be positive");
        env.storage()
            .persistent()
            .set(&DataKey::Price(asset.clone()), &price);

        env.events()
            .publish((Symbol::new(&env, "price_updated"), asset), price);
    }

    // ── Internal ─────────────────────────────────────────────────────────────

    fn require_admin(env: &Env) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("not initialised");
        admin.require_auth();
    }
}

mod tests;