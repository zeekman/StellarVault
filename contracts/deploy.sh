#!/usr/bin/env bash
# deploy.sh — Build and deploy all StellarVault contracts to Stellar Testnet.
#
# Prerequisites:
#   - Rust + wasm32-unknown-unknown target installed
#   - soroban-cli installed  (cargo install --locked soroban-cli)
#   - DEPLOYER_SECRET env var set to the deployer's Stellar secret key
#
# Usage:
#   export DEPLOYER_SECRET=S...
#   ./deploy.sh
#
# Output: .soroban/contract-ids.env  (source this to get CONTRACT_* vars)

set -euo pipefail

NETWORK="testnet"
RPC_URL="https://soroban-testnet.stellar.org"
PASSPHRASE="Test SDF Network ; September 2015"
CONTRACTS_DIR="$(cd "$(dirname "$0")" && pwd)"
OUT_FILE="$CONTRACTS_DIR/.soroban/contract-ids.env"

mkdir -p "$CONTRACTS_DIR/.soroban"

# ── 1. Build all contracts ────────────────────────────────────────────────────
echo "==> Building contracts..."
cd "$CONTRACTS_DIR"
cargo build --release --target wasm32-unknown-unknown

# ── 2. Fund deployer via Friendbot if needed ──────────────────────────────────
DEPLOYER_ADDRESS=$(soroban keys address deployer 2>/dev/null || true)
if [ -z "$DEPLOYER_ADDRESS" ]; then
  echo "==> Importing deployer key..."
  echo "$DEPLOYER_SECRET" | soroban keys add deployer --secret-key
  DEPLOYER_ADDRESS=$(soroban keys address deployer)
fi

echo "==> Funding deployer $DEPLOYER_ADDRESS via Friendbot..."
curl -s "https://friendbot.stellar.org?addr=$DEPLOYER_ADDRESS" > /dev/null || true

# ── Helper: deploy one contract ───────────────────────────────────────────────
deploy_contract() {
  local name="$1"
  local wasm="$CONTRACTS_DIR/target/wasm32-unknown-unknown/release/${name}.wasm"
  echo "==> Deploying $name..."
  soroban contract deploy \
    --wasm "$wasm" \
    --source deployer \
    --network "$NETWORK" \
    --rpc-url "$RPC_URL" \
    --network-passphrase "$PASSPHRASE"
}

# ── 3. Deploy contracts ───────────────────────────────────────────────────────
ORACLE_ID=$(deploy_contract price_oracle_contract)
POOL_ID=$(deploy_contract lending_pool_contract)
VAULT_ID=$(deploy_contract vault_contract)
LIQ_ID=$(deploy_contract liquidation_contract)

echo "==> Contract IDs:"
echo "  price_oracle_contract : $ORACLE_ID"
echo "  lending_pool_contract : $POOL_ID"
echo "  vault_contract        : $VAULT_ID"
echo "  liquidation_contract  : $LIQ_ID"

# ── 4. Write IDs to env file ──────────────────────────────────────────────────
cat > "$OUT_FILE" <<EOF
export ORACLE_CONTRACT_ID=$ORACLE_ID
export POOL_CONTRACT_ID=$POOL_ID
export VAULT_CONTRACT_ID=$VAULT_ID
export LIQUIDATION_CONTRACT_ID=$LIQ_ID
export NETWORK=$NETWORK
export RPC_URL=$RPC_URL
export NETWORK_PASSPHRASE="$PASSPHRASE"
EOF

echo "==> Contract IDs written to $OUT_FILE"
echo "    Run: source $OUT_FILE"

# ── 5. Initialise contracts ───────────────────────────────────────────────────
echo "==> Initialising contracts..."

# Testnet mock asset addresses (replace with real SAC addresses for mainnet).
XLM_ASSET="CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC"
USDC_ASSET="CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA"
EURC_ASSET="CDTKPWPLOURQA2SGTKTUQOWRCBZEORB4BWBOMJ3D3ZTQQSGE5F6JGQY"

soroban contract invoke \
  --id "$ORACLE_ID" --source deployer --network "$NETWORK" \
  --rpc-url "$RPC_URL" --network-passphrase "$PASSPHRASE" \
  -- initialize \
  --admin "$DEPLOYER_ADDRESS" \
  --xlm_asset "$XLM_ASSET" \
  --usdc_asset "$USDC_ASSET" \
  --eurc_asset "$EURC_ASSET"

soroban contract invoke \
  --id "$POOL_ID" --source deployer --network "$NETWORK" \
  --rpc-url "$RPC_URL" --network-passphrase "$PASSPHRASE" \
  -- initialize \
  --admin "$DEPLOYER_ADDRESS"

soroban contract invoke \
  --id "$VAULT_ID" --source deployer --network "$NETWORK" \
  --rpc-url "$RPC_URL" --network-passphrase "$PASSPHRASE" \
  -- initialize \
  --admin "$DEPLOYER_ADDRESS"

soroban contract invoke \
  --id "$LIQ_ID" --source deployer --network "$NETWORK" \
  --rpc-url "$RPC_URL" --network-passphrase "$PASSPHRASE" \
  -- initialize \
  --admin "$DEPLOYER_ADDRESS" \
  --oracle_id "$ORACLE_ID" \
  --pool_id "$POOL_ID"

echo "==> All contracts deployed and initialised."
