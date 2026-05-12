import { useState, useCallback } from "react";
import { useFreighter } from "./useFreighter";
import {
  invokeContract,
  addressVal,
  i128Val,
  u64Val,
} from "../utils/soroban";

const VAULT_ID = process.env.REACT_APP_VAULT_CONTRACT_ID;
const POOL_ID = process.env.REACT_APP_POOL_CONTRACT_ID;

/**
 * useVault — wraps all StellarVault Soroban contract interactions.
 *
 * @param {string|null} address — connected wallet address
 */
export function useVault(address) {
  const { sign } = useFreighter();
  const [loading, setLoading] = useState(false);
  const [txError, setTxError] = useState(null);
  const [txHash, setTxHash] = useState(null);

  const call = useCallback(
    async (contractId, method, args) => {
      if (!address) throw new Error("Wallet not connected");
      setLoading(true);
      setTxError(null);
      setTxHash(null);
      try {
        const hash = await invokeContract({
          contractId,
          method,
          args,
          source: address,
          sign,
        });
        setTxHash(hash);
        return hash;
      } catch (e) {
        setTxError(e.message || "Transaction failed");
        throw e;
      } finally {
        setLoading(false);
      }
    },
    [address, sign]
  );

  // ── Vault contract ──────────────────────────────────────────────────────────

  /** Deposit `amount` of `assetId` into the vault. */
  const deposit = useCallback(
    (assetId, amount) =>
      call(VAULT_ID, "deposit", [
        addressVal(address),
        addressVal(assetId),
        i128Val(amount),
      ]),
    [call, address]
  );

  /** Withdraw `amount` of `assetId` from the vault. */
  const withdraw = useCallback(
    (assetId, amount) =>
      call(VAULT_ID, "withdraw", [
        addressVal(address),
        addressVal(assetId),
        i128Val(amount),
      ]),
    [call, address]
  );

  // ── Lending pool contract ───────────────────────────────────────────────────

  /** Borrow `borrowAmount` of `borrowAsset` against `collateralAmount` of `collateralAsset`. */
  const borrow = useCallback(
    (collateralAsset, borrowAsset, collateralAmount, borrowAmount) =>
      call(POOL_ID, "borrow", [
        addressVal(address),
        addressVal(collateralAsset),
        addressVal(borrowAsset),
        i128Val(collateralAmount),
        i128Val(borrowAmount),
      ]),
    [call, address]
  );

  /** Repay loan `loanId` with `amount`. */
  const repay = useCallback(
    (loanId, amount) =>
      call(POOL_ID, "repay", [
        addressVal(address),
        u64Val(loanId),
        i128Val(amount),
      ]),
    [call, address]
  );

  /** Provide liquidity to the pool. */
  const provideLiquidity = useCallback(
    (assetId, amount) =>
      call(POOL_ID, "provide_liquidity", [
        addressVal(address),
        addressVal(assetId),
        i128Val(amount),
      ]),
    [call, address]
  );

  // ── Read-only helpers (return mock data until contracts are deployed) ────────

  /** Fetch portfolio summary for the connected user. */
  const portfolio = {
    totalDeposited: 0,
    totalBorrowed: 0,
    netApy: 0,
    healthFactor: 0,
    positions: [],
  };

  /** Fetch pool stats (APY, TVL, utilisation) for all pools. */
  const getPoolStats = useCallback(async () => {
    // Returns placeholder data; replace with actual RPC reads post-deploy.
    return [
      { symbol: "XLM", icon: "⭐", apy: 4.8, tvl: 125_000, utilisation: 42 },
      { symbol: "USDC", icon: "💵", apy: 6.2, tvl: 380_000, utilisation: 67 },
      { symbol: "EURC", icon: "💶", apy: 5.5, tvl: 95_000, utilisation: 55 },
    ];
  }, []);

  return {
    loading,
    txError,
    txHash,
    deposit,
    withdraw,
    borrow,
    repay,
    provideLiquidity,
    portfolio,
    getPoolStats,
  };
}
