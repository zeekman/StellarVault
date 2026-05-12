#![no_std]

//! VaultContract — non-custodial yield-bearing savings vault.
//!
//! Each (user, asset) position is tracked as a share of the pool.
//! Shares represent yTokens (yXLM, yUSDC, etc.).
//! Interest accrues per ledger via a simple per-ledger rate stored in state.
//!
//! Storage keys
//! ─────────────
//! "ADMIN"                          → Address
//! ("TOTAL_SHARES", asset)          → i128   total yToken supply
//! ("TOTAL_DEPOSITS", asset)        → i128   total underlying deposited
//! ("SHARES", user, asset)          → i128   user's yToken balance
//! ("LAST_ACCRUAL", asset)          → u32    ledger of last interest accrual
//! ("RATE_PER_LEDGER", asset)       → i128   interest rate × 1e9 per ledger

use soroban_sdk::{
    contract, contractimpl, contracttype,
    token::Client as TokenClient,
    Address, Env, Symbol,
};

// ── Storage key types ────────────────────────────────────────────────────────

#[contracttype]
pub enum DataKey {
    Admin,
    TotalShares(Address),
    TotalDeposits(Address),
    Shares(Address, Address), // (user, asset)
    LastAccrual(Address),
    RatePerLedger(Address),
}

// ── Constants ────────────────────────────────────────────────────────────────

/// Fixed-point precision for rate calculations (1e9).
const PRECISION: i128 = 1_000_000_000;

/// Default per-ledger interest rate: ~5 % APY.
/// Stellar produces ~1 ledger / 5 s → ~6_307_200 ledgers/year.
/// rate = 0.05 / 6_307_200 ≈ 7.93e-9 → stored as 8 (× 1e9).
const DEFAULT_RATE: i128 = 8;

// ── Contract ─────────────────────────────────────────────────────────────────

#[contract]
pub struct VaultContract;

#[contractimpl]
impl VaultContract {
    // ── Initialisation ───────────────────────────────────────────────────────

    /// Initialise the vault with an admin address.
    /// Must be called once before any other function.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialised");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    // ── Admin helpers ────────────────────────────────────────────────────────

    /// Set the per-ledger interest rate for an asset (× 1e9).
    /// Only callable by admin.
    pub fn set_rate(env: Env, asset: Address, rate: i128) {
        Self::require_admin(&env);
        assert!(rate >= 0, "rate must be non-negative");
        env.storage()
            .persistent()
            .set(&DataKey::RatePerLedger(asset), &rate);
    }

    // ── Core vault operations ────────────────────────────────────────────────

    /// Deposit `amount` of `asset` on behalf of `user`.
    /// Mints yTokens proportional to the user's share of the pool.
    /// Emits a `deposit` event.
    pub fn deposit(env: Env, user: Address, asset: Address, amount: i128) {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");

        // Accrue interest before changing pool state.
        Self::_accrue(&env, &asset);

        let total_deposits = Self::_total_deposits(&env, &asset);
        let total_shares = Self::_total_shares(&env, &asset);

        // Shares to mint: proportional to pool, or 1:1 on first deposit.
        let shares_to_mint = if total_shares == 0 || total_deposits == 0 {
            amount
        } else {
            amount
                .checked_mul(total_shares)
                .expect("overflow")
                .checked_div(total_deposits)
                .expect("div zero")
        };

        // Pull tokens from user into this contract.
        TokenClient::new(&env, &asset).transfer(&user, &env.current_contract_address(), &amount);

        // Update state.
        env.storage().persistent().set(
            &DataKey::TotalDeposits(asset.clone()),
            &(total_deposits + amount),
        );
        env.storage().persistent().set(
            &DataKey::TotalShares(asset.clone()),
            &(total_shares + shares_to_mint),
        );
        let user_shares = Self::_shares(&env, &user, &asset);
        env.storage().persistent().set(
            &DataKey::Shares(user.clone(), asset.clone()),
            &(user_shares + shares_to_mint),
        );

        // Emit event.
        env.events().publish(
            (Symbol::new(&env, "deposit"), user, asset),
            (amount, shares_to_mint),
        );
    }

    /// Withdraw `amount` of underlying `asset` for `user`.
    /// Burns the corresponding yTokens.
    /// Emits a `withdraw` event.
    pub fn withdraw(env: Env, user: Address, asset: Address, amount: i128) {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");

        // Accrue interest so the user gets their fair share.
        Self::_accrue(&env, &asset);

        let total_deposits = Self::_total_deposits(&env, &asset);
        let total_shares = Self::_total_shares(&env, &asset);
        assert!(total_deposits > 0 && total_shares > 0, "empty pool");

        // Shares to burn for the requested underlying amount.
        let shares_to_burn = amount
            .checked_mul(total_shares)
            .expect("overflow")
            .checked_div(total_deposits)
            .expect("div zero");

        let user_shares = Self::_shares(&env, &user, &asset);
        assert!(user_shares >= shares_to_burn, "insufficient balance");

        // Update state.
        env.storage().persistent().set(
            &DataKey::TotalDeposits(asset.clone()),
            &(total_deposits - amount),
        );
        env.storage().persistent().set(
            &DataKey::TotalShares(asset.clone()),
            &(total_shares - shares_to_burn),
        );
        env.storage().persistent().set(
            &DataKey::Shares(user.clone(), asset.clone()),
            &(user_shares - shares_to_burn),
        );

        // Send underlying back to user.
        TokenClient::new(&env, &asset).transfer(&env.current_contract_address(), &user, &amount);

        // Emit event.
        env.events().publish(
            (Symbol::new(&env, "withdraw"), user, asset),
            (amount, shares_to_burn),
        );
    }

    /// Return the underlying balance (principal + accrued interest) for a user.
    pub fn get_balance(env: Env, user: Address, asset: Address) -> i128 {
        let total_deposits = Self::_total_deposits(&env, &asset);
        let total_shares = Self::_total_shares(&env, &asset);
        if total_shares == 0 {
            return 0;
        }
        let user_shares = Self::_shares(&env, &user, &asset);
        user_shares
            .checked_mul(total_deposits)
            .expect("overflow")
            .checked_div(total_shares)
            .expect("div zero")
    }

    /// Return the raw yToken (share) balance for a user.
    pub fn get_shares(env: Env, user: Address, asset: Address) -> i128 {
        Self::_shares(&env, &user, &asset)
    }

    /// Accrue interest for `asset`.
    /// Callable by anyone (e.g., a keeper bot) to keep rates up to date.
    pub fn accrue_interest(env: Env, asset: Address) {
        Self::_accrue(&env, &asset);
    }

    // ── Internal helpers ─────────────────────────────────────────────────────

    fn require_admin(env: &Env) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("not initialised");
        admin.require_auth();
    }

    fn _total_deposits(env: &Env, asset: &Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::TotalDeposits(asset.clone()))
            .unwrap_or(0)
    }

    fn _total_shares(env: &Env, asset: &Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::TotalShares(asset.clone()))
            .unwrap_or(0)
    }

    fn _shares(env: &Env, user: &Address, asset: &Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Shares(user.clone(), asset.clone()))
            .unwrap_or(0)
    }

    /// Apply per-ledger compound interest to `total_deposits`.
    /// interest = total_deposits × rate × ledgers_elapsed / PRECISION
    fn _accrue(env: &Env, asset: &Address) {
        let current_ledger = env.ledger().sequence();
        let last: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::LastAccrual(asset.clone()))
            .unwrap_or(current_ledger);

        let elapsed = current_ledger.saturating_sub(last) as i128;
        if elapsed == 0 {
            return;
        }

        let rate: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::RatePerLedger(asset.clone()))
            .unwrap_or(DEFAULT_RATE);

        let total_deposits = Self::_total_deposits(env, asset);
        if total_deposits > 0 && rate > 0 {
            // Simple interest per period (approximates compound for small rates).
            let interest = total_deposits
                .checked_mul(rate)
                .expect("overflow")
                .checked_mul(elapsed)
                .expect("overflow")
                .checked_div(PRECISION)
                .expect("div zero");

            env.storage().persistent().set(
                &DataKey::TotalDeposits(asset.clone()),
                &(total_deposits + interest),
            );
        }

        env.storage()
            .persistent()
            .set(&DataKey::LastAccrual(asset.clone()), &current_ledger);
    }
}

mod tests;