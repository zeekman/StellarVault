# 🌟 StellarVault — Savings & Lending Platform on Stellar

> A decentralized savings and lending protocol built on the Stellar blockchain, enabling users to save, borrow, and earn yield on Stellar-based assets with transparency, speed, and minimal fees.

---

## 📌 Table of Contents

- [Overview](#overview)
- [Problem Statement](#problem-statement)
- [Solution](#solution)
- [Key Features](#key-features)
- [How It Works](#how-it-works)
- [Tech Stack](#tech-stack)
- [Smart Contracts (Soroban)](#smart-contracts-soroban)
- [Supported Assets](#supported-assets)
- [Getting Started](#getting-started)
- [Project Structure](#project-structure)
- [Stellar Community Fund (SCF) Alignment](#stellar-community-fund-scf-alignment)
- [Roadmap](#roadmap)
- [Security](#security)
- [Contributing](#contributing)
- [License](#license)
- [Contact](#contact)

---

## 📖 Overview

**StellarVault** is a non-custodial savings and lending platform built natively on the [Stellar Network](https://stellar.org). It leverages **Soroban smart contracts** to provide users — particularly in underbanked regions — access to decentralized financial services: savings accounts with yield, collateralized loans, and liquidity pools.

By building on Stellar, StellarVault benefits from:

- ⚡ **3–5 second transaction finality**
- 💸 **Near-zero transaction fees** (~0.00001 XLM)
- 🌍 **Global accessibility** with no geographic restrictions
- 🔐 **Trust-minimized** smart contract execution via Soroban

---

## ❗ Problem Statement

Millions of people — especially across Africa, Southeast Asia, and Latin America — lack access to basic financial services such as:

- Interest-bearing savings accounts
- Affordable credit and loans
- Transparent yield generation on held assets

Traditional financial systems exclude these users due to high fees, geographic barriers, and documentation requirements. Existing DeFi solutions on other chains are too expensive (high gas fees) or too complex for everyday users.

---

## ✅ Solution

StellarVault bridges this gap by offering a simple, low-cost, and compliant DeFi experience:

| User Need         | StellarVault Feature                        |
|-------------------|---------------------------------------------|
| Save money safely | Yield-bearing deposit vaults                |
| Earn passive income | Liquidity pools with competitive APY      |
| Access credit     | Collateralized borrowing against deposits   |
| Flexibility       | Instant withdrawals with no lock-in periods |
| Transparency      | On-chain interest rates and audit logs      |

---

## 🚀 Key Features

### 💰 1. Savings Vaults
- Deposit XLM, USDC, or other Stellar-native assets
- Earn real-time yield sourced from lending activity
- No minimum deposit — accessible to all wallet sizes
- Auto-compounding interest on deposits

### 🏦 2. Collateralized Lending
- Borrow against deposited collateral (e.g., deposit XLM, borrow USDC)
- Dynamic interest rates determined by pool utilization
- Configurable loan-to-value (LTV) ratios per asset
- No credit checks — permissionless access

### 📈 3. Liquidity Pools
- Provide liquidity and earn a share of protocol fees
- Single-sided and dual-sided deposit support
- Real-time APY tracking dashboard

### 🔒 4. Non-Custodial by Design
- Users retain full control of their private keys
- Smart contracts are immutable and audited
- No admin key able to freeze or move user funds

### 🌐 5. Anchor Integration (On/Off-Ramp)
- Fiat on/off-ramp via SEP-24 and SEP-31 Stellar Anchor Protocol
- Deposit local currency, receive Stellar-native stablecoins
- Withdraw earnings back to mobile money or bank accounts

---

## ⚙️ How It Works

```
User Journey — Saving

1. Connect Wallet (Freighter / Lobstr / Albedo)
        ↓
2. Deposit Asset (XLM / USDC / EURC)
        ↓
3. Funds enter the StellarVault Soroban Smart Contract
        ↓
4. Contract allocates funds to active lending pools
        ↓
5. Interest accrues in real-time based on borrow demand
        ↓
6. User withdraws principal + earned yield at any time
```

```
User Journey — Borrowing

1. Connect Wallet
        ↓
2. Deposit collateral (e.g., 200 XLM)
        ↓
3. Borrow up to 70% of collateral value (e.g., 140 USDC)
        ↓
4. Pay back loan + interest at any time
        ↓
5. Collateral is released once loan is fully repaid
        ↓
6. If LTV exceeds threshold → auto-liquidation protects lenders
```

---

## 🛠️ Tech Stack

| Layer              | Technology                                      |
|--------------------|-------------------------------------------------|
| Blockchain         | Stellar Network (Mainnet & Testnet)             |
| Smart Contracts    | Soroban (Rust-based)                            |
| Frontend           | React.js + Tailwind CSS                         |
| Wallet Integration | Freighter API / WalletConnect                   |
| Backend/Indexer    | Node.js + Stellar Horizon API                   |
| Database           | PostgreSQL (off-chain metadata)                 |
| Stablecoins        | USDC (Circle), EURC, NGNC                       |
| Anchor Protocol    | SEP-24, SEP-31 (fiat on/off-ramp)              |
| Testing            | Soroban CLI + Local Sandbox                     |

---

## 📜 Smart Contracts (Soroban)

StellarVault is powered by the following core Soroban smart contracts:

### `vault_contract`
Handles all deposit and withdrawal logic. Tracks user balances, accrued interest, and vault state.

```rust
// Example: Deposit Function Signature
pub fn deposit(env: Env, user: Address, asset: Address, amount: i128) -> Result<(), Error>
```

### `lending_pool_contract`
Manages the lending side of the protocol — calculates utilization rates, borrow rates, and liquidation thresholds.

### `price_oracle_contract`
Fetches reliable asset prices for collateral valuation. Integrates with trusted on-chain Stellar oracle providers.

### `liquidation_contract`
Automatically triggers liquidation of undercollateralized positions to protect the protocol's solvency.

> 📁 All contracts are located in `/contracts/` and are written in **Rust** for the Soroban runtime.

---

## 💎 Supported Assets

| Asset  | Type            | Role                        |
|--------|-----------------|-----------------------------|
| XLM    | Native          | Collateral, savings         |
| USDC   | Stablecoin      | Borrow target, savings      |
| EURC   | Stablecoin      | Borrow target, savings      |
| NGNC   | Stablecoin (NG) | African market savings      |
| yXLM   | Yield token     | Represents deposited XLM    |
| yUSDC  | Yield token     | Represents deposited USDC   |

> Yield tokens (yAssets) are minted upon deposit and redeemable 1:1 + accrued interest.

---

## 🏁 Getting Started

### Prerequisites

- Node.js v18+
- Rust & Cargo (for Soroban contracts)
- Soroban CLI
- Stellar Testnet account with funded XLM ([Friendbot](https://friendbot.stellar.org))

### Installation

```bash
# Clone the repository
git clone https://github.com/your-org/stellarvault.git
cd stellarvault

# Install frontend dependencies
cd frontend && npm install

# Install contract dependencies
cd ../contracts && cargo build
```

### Deploy Contracts to Testnet

```bash
# Configure Soroban CLI for testnet
soroban config network add testnet \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015"

# Deploy vault contract
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/vault_contract.wasm \
  --source YOUR_SECRET_KEY \
  --network testnet
```

### Run Frontend Locally

```bash
cd frontend
npm run dev
# App running at http://localhost:3000
```

---

## 📁 Project Structure

```
stellarvault/
│
├── contracts/                  # Soroban smart contracts (Rust)
│   ├── vault_contract/
│   ├── lending_pool_contract/
│   ├── price_oracle_contract/
│   └── liquidation_contract/
│
├── frontend/                   # React.js frontend
│   ├── src/
│   │   ├── components/
│   │   ├── pages/
│   │   ├── hooks/              # Stellar/Soroban hooks
│   │   └── utils/
│   └── public/
│
├── backend/                    # Node.js indexer & API
│   ├── horizon/                # Horizon API integration
│   └── routes/
│
├── tests/                      # Unit & integration tests
├── docs/                       # Additional documentation
├── .env.example
├── README.md
└── LICENSE
```

---

## 🌟 Stellar Community Fund (SCF) Alignment

StellarVault is submitted under the **SCF Build Award** and aligns with the following SCF goals:

| SCF Priority                        | StellarVault Contribution                              |
|-------------------------------------|--------------------------------------------------------|
| Financial Inclusion                 | Serving unbanked users in Africa & Southeast Asia      |
| End-User Applications               | Consumer-facing savings & lending dApp                 |
| Soroban Smart Contract Adoption     | Full Soroban-native implementation                     |
| Ecosystem Liquidity Growth          | Liquidity pools deepen Stellar DeFi TVL                |
| Anchor & Stablecoin Integration     | SEP-24 anchor on/off-ramp for local currencies         |

> Submitted under the **Open Track** of SCF Build v7.0. Final award decisions are subject to community vote and SDF review.

---

## 🗺️ Roadmap

### Phase 1 — Foundation (Q2 2025) ✅
- [x] Core vault & lending smart contracts (Soroban)
- [x] Testnet deployment
- [x] Freighter wallet integration
- [x] Basic frontend UI

### Phase 2 — Beta Launch (Q3 2025)
- [ ] Mainnet deployment
- [ ] USDC & XLM savings vaults live
- [ ] Collateralized borrowing (XLM → USDC)
- [ ] Soroban security audit (via SCF Audit Bank)

### Phase 3 — Growth (Q4 2025)
- [ ] Mobile-responsive PWA
- [ ] NGNC (Nigerian Naira stablecoin) support
- [ ] Fiat on/off-ramp via SEP-24 anchor
- [ ] Multi-language support (English, French, Portuguese)

### Phase 4 — Expansion (2026)
- [ ] DAO governance for protocol parameters
- [ ] Additional RWA collateral types
- [ ] Cross-chain bridge integration
- [ ] Institutional lending desk

---

## 🔐 Security

Security is a core pillar of StellarVault.

- **Soroban Audit Bank** — Free audit via SCF for eligible Soroban contracts
- **Immutable contracts** — No admin upgrade keys post-deployment
- **Over-collateralization** — Minimum 130% collateral ratio required to borrow
- **Liquidation buffer** — Automated liquidations triggered at 115% LTV
- **Multi-sig treasury** — Protocol fees held in a 3-of-5 multisig wallet

To report a vulnerability, email: **security@stellarvault.finance**

---

## 🤝 Contributing

We welcome contributions from developers across the Stellar ecosystem.

```bash
# Fork the repo
# Create a feature branch
git checkout -b feature/your-feature-name

# Commit changes
git commit -m "feat: add your feature"

# Push and open a pull request
git push origin feature/your-feature-name
```

Please review our [CONTRIBUTING.md](./docs/CONTRIBUTING.md) and [Code of Conduct](./docs/CODE_OF_CONDUCT.md) before submitting.

---

## 📄 License

This project is licensed under the **Apache 2.0 License**. See [LICENSE](./LICENSE) for details.

---

## 📬 Contact

| Channel       | Link                                          |
|---------------|-----------------------------------------------|
| Website       | https://stellarvault.finance                  |
| Email         | hello@stellarvault.finance                    |
| Twitter/X     | [@StellarVault](https://twitter.com)          |
| Discord       | [Join our server](https://discord.gg)         |
| Stellar Forum | [SCF Submission Thread](#)                    |

---

> *Built with ❤️ on the Stellar Network — empowering financial access for everyone, everywhere.*
