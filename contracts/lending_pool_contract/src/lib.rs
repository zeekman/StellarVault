#![no_std]

//! LendingPoolContract — collateralised borrowing with dynamic interest rates.
//!
//! Collateral ratio: minimum 130 % (LTV max ~76.9 %).
//! Liquidation threshold: 115 % collateral ratio.
//!
//! Interest model (utilisation-based, linear):
//!   base_rate  = 2 % APY  (when utilisation = 0)
//!   slope      = 20 % APY (when utilisation = 100 %)
//!   borrow_rate = base_rate + slope × utilisation
//!
//! Storage keys
//! ─────────────
//! "ADMIN"                              → Address
//! ("TOTAL_LIQUIDITY", asset)           → i128   total deposited liquidity
//! ("TOTAL_BORROWED", asset)            → i128   total outstanding borrows
//! ("LOAN", loan_id)                    → Loan   loan record
//! ("NEXT_LOAN_ID")                     → u64    auto-increment
//! ("COLLATERAL", user, asset)          → i128   collateral deposited by user

use soroban_sdk::{
    contract, contractimpl, contracttype,
    token::Client as TokenClient,
    Address, Env, Symbol,
};

// ── Types ────────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone)]
pub struct Loan {
    pub borrower: Address,
    pub collateral_asset: Address,
    pub borrow_asset: Address,
    pub collateral_amount: i128,
    pub borrow_amount: i128,
    /// Ledger at which the loan was opened (for interest accrual).
    pub opened_at: u32,
}

#[contracttype]
pub enum DataKey {
    Admin,
    TotalLiquidity(Address),
    TotalBorrowed(Address),
    Loan(u64),
    NextLoanId,
    Collateral(Address, Address), // (user, asset)
}

// ── Constants ────────────────────────────────────────────────────────────────

const PRECISION: i128 = 1_000_000_000;

/// Minimum collateral ratio × PRECISION (130 %).
const MIN_COLLATERAL_RATIO: i128 = 1_300_000_000;

/// Ledgers per year (1 ledger ≈ 5 s).
const LEDGERS_PER_YEAR: i128 = 6_307_200;

/// Base borrow rate per ledger × PRECISION (2 % APY).
const BASE_RATE: i128 = 3_170; // 0.02 / 6_307_200 × 1e9

/// Rate slope per ledger × PRECISION (20 % APY at 100 % utilisation).
const RATE_SLOPE: i128 = 31_710; // 0.20 / 6_307_200 × 1e9

// ── Contract ─────────────────────────────────────────────────────────────────

#[contract]
pub struct LendingPoolContract;

#[contractimpl]
impl LendingPoolContract {
    // ── Initialisation ───────────────────────────────────────────────────────

    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialised");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    // ── Liquidity management ─────────────────────────────────────────────────

    /// Deposit liquidity into the pool (for lenders / LPs).
    pub fn provide_liquidity(env: Env, provider: Address, asset: Address, amount: i128) {
        provider.require_auth();
        assert!(amount > 0, "amount must be positive");

        TokenClient::new(&env, &asset).transfer(
            &provider,
            &env.current_contract_address(),
            &amount,
        );

        let total = Self::_total_liquidity(&env, &asset);
        env.storage()
            .persistent()
            .set(&DataKey::TotalLiquidity(asset.clone()), &(total + amount));

        env.events().publish(
            (Symbol::new(&env, "provide_liquidity"), provider, asset),
            amount,
        );
    }

    // ── Borrowing ────────────────────────────────────────────────────────────

    /// Open a new loan.
    /// `collateral_amount` of `collateral_asset` is locked; `amount` of
    /// `borrow_asset` is sent to the user.
    /// Enforces minimum 130 % collateral ratio (oracle prices required in
    /// production; here we accept a caller-supplied collateral_amount and
    /// validate the ratio against the borrow amount using 1:1 price parity
    /// for testnet — the liquidation contract uses the oracle).
    pub fn borrow(
        env: Env,
        user: Address,
        collateral_asset: Address,
        borrow_asset: Address,
        collateral_amount: i128,
        borrow_amount: i128,
    ) {
        user.require_auth();
        assert!(borrow_amount > 0 && collateral_amount > 0, "amounts must be positive");

        // Enforce 130 % collateral ratio (price parity assumed for testnet).
        let required_collateral = borrow_amount
            .checked_mul(MIN_COLLATERAL_RATIO)
            .expect("overflow")
            .checked_div(PRECISION)
            .expect("div zero");
        assert!(
            collateral_amount >= required_collateral,
            "insufficient collateral: need 130%"
        );

        // Check pool has enough liquidity.
        let total_liquidity = Self::_total_liquidity(&env, &borrow_asset);
        let total_borrowed = Self::_total_borrowed(&env, &borrow_asset);
        assert!(
            total_liquidity - total_borrowed >= borrow_amount,
            "insufficient pool liquidity"
        );

        // Lock collateral from user.
        TokenClient::new(&env, &collateral_asset).transfer(
            &user,
            &env.current_contract_address(),
            &collateral_amount,
        );

        // Send borrowed asset to user.
        TokenClient::new(&env, &borrow_asset).transfer(
            &env.current_contract_address(),
            &user,
            &borrow_amount,
        );

        // Record loan.
        let loan_id = Self::_next_loan_id(&env);
        let loan = Loan {
            borrower: user.clone(),
            collateral_asset: collateral_asset.clone(),
            borrow_asset: borrow_asset.clone(),
            collateral_amount,
            borrow_amount,
            opened_at: env.ledger().sequence(),
        };
        env.storage()
            .persistent()
            .set(&DataKey::Loan(loan_id), &loan);

        // Update totals.
        env.storage().persistent().set(
            &DataKey::TotalBorrowed(borrow_asset.clone()),
            &(total_borrowed + borrow_amount),
        );

        // Track collateral per user.
        let prev_col = Self::_collateral(&env, &user, &collateral_asset);
        env.storage().persistent().set(
            &DataKey::Collateral(user.clone(), collateral_asset.clone()),
            &(prev_col + collateral_amount),
        );

        env.events().publish(
            (Symbol::new(&env, "borrow"), user, borrow_asset),
            (loan_id, borrow_amount, collateral_amount),
        );
    }

    /// Repay an outstanding loan (full repayment only).
    /// Calculates accrued interest and returns collateral to borrower.
    pub fn repay(env: Env, user: Address, loan_id: u64, amount: i128) {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");

        let loan: Loan = env
            .storage()
            .persistent()
            .get(&DataKey::Loan(loan_id))
            .expect("loan not found");

        assert!(loan.borrower == user, "not your loan");

        // Calculate interest owed.
        let interest = Self::_accrued_interest(&env, &loan);
        let total_owed = loan.borrow_amount + interest;
        assert!(amount >= total_owed, "amount too low: must repay in full");

        // Accept repayment from user.
        TokenClient::new(&env, &loan.borrow_asset).transfer(
            &user,
            &env.current_contract_address(),
            &total_owed,
        );

        // Return collateral.
        TokenClient::new(&env, &loan.collateral_asset).transfer(
            &env.current_contract_address(),
            &user,
            &loan.collateral_amount,
        );

        // Update totals.
        let total_borrowed = Self::_total_borrowed(&env, &loan.borrow_asset);
        env.storage().persistent().set(
            &DataKey::TotalBorrowed(loan.borrow_asset.clone()),
            &(total_borrowed - loan.borrow_amount),
        );

        let prev_col = Self::_collateral(&env, &user, &loan.collateral_asset);
        env.storage().persistent().set(
            &DataKey::Collateral(user.clone(), loan.collateral_asset.clone()),
            &(prev_col - loan.collateral_amount),
        );

        // Delete loan record.
        env.storage().persistent().remove(&DataKey::Loan(loan_id));

        env.events().publish(
            (Symbol::new(&env, "repay"), user, loan.borrow_asset),
            (loan_id, total_owed),
        );
    }

    // ── Views ────────────────────────────────────────────────────────────────

    /// Utilisation rate × PRECISION (0 – 1e9).
    pub fn get_utilization_rate(env: Env, asset: Address) -> i128 {
        let liquidity = Self::_total_liquidity(&env, &asset);
        if liquidity == 0 {
            return 0;
        }
        let borrowed = Self::_total_borrowed(&env, &asset);
        borrowed
            .checked_mul(PRECISION)
            .expect("overflow")
            .checked_div(liquidity)
            .expect("div zero")
    }

    /// Current borrow APY × PRECISION for an asset.
    pub fn get_borrow_rate(env: Env, asset: Address) -> i128 {
        let util = Self::get_utilization_rate(env.clone(), asset);
        // borrow_rate_per_ledger = BASE_RATE + RATE_SLOPE × util / PRECISION
        let rate_per_ledger = BASE_RATE
            + RATE_SLOPE
                .checked_mul(util)
                .expect("overflow")
                .checked_div(PRECISION)
                .expect("div zero");
        // Convert to APY × PRECISION.
        rate_per_ledger
            .checked_mul(LEDGERS_PER_YEAR)
            .expect("overflow")
    }

    /// Fetch a loan record.
    pub fn get_loan(env: Env, loan_id: u64) -> Loan {
        env.storage()
            .persistent()
            .get(&DataKey::Loan(loan_id))
            .expect("loan not found")
    }

    // ── Internal helpers ─────────────────────────────────────────────────────

    fn _total_liquidity(env: &Env, asset: &Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::TotalLiquidity(asset.clone()))
            .unwrap_or(0)
    }

    fn _total_borrowed(env: &Env, asset: &Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::TotalBorrowed(asset.clone()))
            .unwrap_or(0)
    }

    fn _collateral(env: &Env, user: &Address, asset: &Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Collateral(user.clone(), asset.clone()))
            .unwrap_or(0)
    }

    fn _next_loan_id(env: &Env) -> u64 {
        let id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextLoanId)
            .unwrap_or(0u64);
        env.storage()
            .instance()
            .set(&DataKey::NextLoanId, &(id + 1));
        id
    }

    /// Simple interest accrued on a loan since it was opened.
    fn _accrued_interest(env: &Env, loan: &Loan) -> i128 {
        let elapsed = env
            .ledger()
            .sequence()
            .saturating_sub(loan.opened_at) as i128;

        // Approximate utilisation at time of borrow (use current as proxy).
        let total_liquidity = Self::_total_liquidity(env, &loan.borrow_asset);
        let util = if total_liquidity == 0 {
            0
        } else {
            let borrowed = Self::_total_borrowed(env, &loan.borrow_asset);
            borrowed
                .checked_mul(PRECISION)
                .expect("overflow")
                .checked_div(total_liquidity)
                .expect("div zero")
        };

        let rate_per_ledger = BASE_RATE
            + RATE_SLOPE
                .checked_mul(util)
                .expect("overflow")
                .checked_div(PRECISION)
                .expect("div zero");

        loan.borrow_amount
            .checked_mul(rate_per_ledger)
            .expect("overflow")
            .checked_mul(elapsed)
            .expect("overflow")
            .checked_div(PRECISION)
            .expect("div zero")
    }
}

mod tests;