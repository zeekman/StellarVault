#![no_std]

//! LiquidationContract — health-factor monitoring and liquidation engine.
//!
//! Health factor = (collateral_value × PRECISION) / (debt_value × LIQ_THRESHOLD)
//!
//! A position is healthy when health_factor >= PRECISION (i.e. ≥ 1.0).
//! Liquidation is triggered when health_factor < PRECISION.
//!
//! This corresponds to the collateral ratio falling below 115 %:
//!   LIQ_THRESHOLD = 115 % → liquidation when collateral < 1.15 × debt.
//!
//! Liquidator bonus: 5 % of seized collateral.
//!
//! This contract is read-only with respect to the lending pool — it calls
//! into the lending pool and oracle via cross-contract calls.  For testnet
//! simplicity the oracle and pool addresses are stored at initialisation.

use soroban_sdk::{
    contract, contractimpl, contracttype,
    token::Client as TokenClient,
    Address, Env, Symbol,
};

// ── External contract interfaces ─────────────────────────────────────────────

mod oracle {
    soroban_sdk::contractimport!(
        file = "../price_oracle_contract/target/wasm32-unknown-unknown/release/price_oracle_contract.wasm"
    );
}

mod pool {
    soroban_sdk::contractimport!(
        file = "../lending_pool_contract/target/wasm32-unknown-unknown/release/lending_pool_contract.wasm"
    );
}

// ── Types ────────────────────────────────────────────────────────────────────

#[contracttype]
pub enum DataKey {
    Admin,
    OracleId,
    PoolId,
}

// ── Constants ────────────────────────────────────────────────────────────────

const PRECISION: i128 = 1_000_000_000;

/// Liquidation threshold: 115 % collateral ratio × PRECISION.
const LIQ_THRESHOLD: i128 = 1_150_000_000;

/// Liquidator bonus: 5 % of seized collateral.
const LIQUIDATOR_BONUS_BPS: i128 = 500; // basis points
const BPS_DENOM: i128 = 10_000;

// ── Contract ─────────────────────────────────────────────────────────────────

#[contract]
pub struct LiquidationContract;

#[contractimpl]
impl LiquidationContract {
    // ── Initialisation ───────────────────────────────────────────────────────

    pub fn initialize(env: Env, admin: Address, oracle_id: Address, pool_id: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialised");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::OracleId, &oracle_id);
        env.storage().instance().set(&DataKey::PoolId, &pool_id);
    }

    // ── Health factor ────────────────────────────────────────────────────────

    /// Return the health factor × PRECISION for a given loan.
    ///
    /// health_factor = (collateral_usd × PRECISION) / (debt_usd × LIQ_THRESHOLD / PRECISION)
    ///
    /// Values ≥ PRECISION (1e9) are healthy; < PRECISION means liquidatable.
    pub fn check_health(env: Env, loan_id: u64) -> i128 {
        let (collateral_usd, debt_usd) = Self::_loan_values(&env, loan_id);
        if debt_usd == 0 {
            return i128::MAX; // no debt → perfectly healthy
        }
        // health = collateral_usd × PRECISION² / (debt_usd × LIQ_THRESHOLD)
        collateral_usd
            .checked_mul(PRECISION)
            .expect("overflow")
            .checked_mul(PRECISION)
            .expect("overflow")
            .checked_div(
                debt_usd
                    .checked_mul(LIQ_THRESHOLD)
                    .expect("overflow"),
            )
            .expect("div zero")
    }

    // ── Liquidation ──────────────────────────────────────────────────────────

    /// Liquidate an undercollateralised loan.
    ///
    /// The liquidator repays the full debt and receives the collateral plus a
    /// 5 % bonus.  Any surplus collateral (after bonus) is returned to the
    /// borrower.
    ///
    /// Steps:
    ///   1. Verify health factor < PRECISION (position is liquidatable).
    ///   2. Pull debt repayment from liquidator.
    ///   3. Send collateral + 5 % bonus to liquidator.
    ///   4. Return any remaining collateral to borrower.
    ///   5. Emit `liquidated` event.
    pub fn liquidate(env: Env, liquidator: Address, loan_id: u64) {
        liquidator.require_auth();

        let health = Self::check_health(env.clone(), loan_id);
        assert!(health < PRECISION, "position is healthy, cannot liquidate");

        let pool_id: Address = env
            .storage()
            .instance()
            .get(&DataKey::PoolId)
            .expect("not initialised");

        let pool_client = pool::Client::new(&env, &pool_id);
        let loan = pool_client.get_loan(&loan_id);

        // Bonus collateral for liquidator (5 %).
        let bonus = loan
            .collateral_amount
            .checked_mul(LIQUIDATOR_BONUS_BPS)
            .expect("overflow")
            .checked_div(BPS_DENOM)
            .expect("div zero");

        let liquidator_receives = loan.collateral_amount + bonus;

        // Pull debt from liquidator.
        TokenClient::new(&env, &loan.borrow_asset).transfer(
            &liquidator,
            &env.current_contract_address(),
            &loan.borrow_amount,
        );

        // Send collateral + bonus to liquidator (capped at total collateral).
        let actual_liquidator_receives = liquidator_receives.min(loan.collateral_amount);
        TokenClient::new(&env, &loan.collateral_asset).transfer(
            &env.current_contract_address(),
            &liquidator,
            &actual_liquidator_receives,
        );

        // Return any remaining collateral to borrower.
        let remainder = loan.collateral_amount - actual_liquidator_receives;
        if remainder > 0 {
            TokenClient::new(&env, &loan.collateral_asset).transfer(
                &env.current_contract_address(),
                &loan.borrower,
                &remainder,
            );
        }

        env.events().publish(
            (Symbol::new(&env, "liquidated"), liquidator, loan.borrower),
            (loan_id, loan.borrow_amount, actual_liquidator_receives),
        );
    }

    // ── Internal helpers ─────────────────────────────────────────────────────

    /// Return (collateral_usd, debt_usd) for a loan, both × oracle precision.
    fn _loan_values(env: &Env, loan_id: u64) -> (i128, i128) {
        let pool_id: Address = env
            .storage()
            .instance()
            .get(&DataKey::PoolId)
            .expect("not initialised");
        let oracle_id: Address = env
            .storage()
            .instance()
            .get(&DataKey::OracleId)
            .expect("not initialised");

        let pool_client = pool::Client::new(env, &pool_id);
        let oracle_client = oracle::Client::new(env, &oracle_id);

        let loan = pool_client.get_loan(&loan_id);

        let collateral_price = oracle_client.get_price(&loan.collateral_asset);
        let borrow_price = oracle_client.get_price(&loan.borrow_asset);

        let collateral_usd = loan
            .collateral_amount
            .checked_mul(collateral_price)
            .expect("overflow");
        let debt_usd = loan
            .borrow_amount
            .checked_mul(borrow_price)
            .expect("overflow");

        (collateral_usd, debt_usd)
    }
}

mod tests;