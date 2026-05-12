import React, { useState } from "react";
import { useFreighter } from "../hooks/useFreighter";
import { useVault } from "../hooks/useVault";

const ASSETS = [
  { symbol: "XLM", apy: 4.8, contractId: process.env.REACT_APP_ORACLE_CONTRACT_ID },
  { symbol: "USDC", apy: 6.2, contractId: process.env.REACT_APP_POOL_CONTRACT_ID },
  { symbol: "EURC", apy: 5.5, contractId: process.env.REACT_APP_LIQUIDATION_CONTRACT_ID },
];

function VaultCard({ asset, address }) {
  const [tab, setTab] = useState("deposit");
  const [amount, setAmount] = useState("");
  const { deposit, withdraw, loading, txError, txHash } = useVault(address);

  const handleSubmit = async (e) => {
    e.preventDefault();
    const val = parseFloat(amount);
    if (!val || val <= 0) return;
    if (tab === "deposit") {
      await deposit(asset.contractId, val);
    } else {
      await withdraw(asset.contractId, val);
    }
    setAmount("");
  };

  return (
    <div className="bg-white/5 rounded-2xl p-6 space-y-4">
      {/* Header */}
      <div className="flex justify-between items-center">
        <div>
          <h3 className="font-bold text-lg">{asset.symbol}</h3>
          <span className="text-stellar-green text-sm font-medium">{asset.apy}% APY</span>
        </div>
        <span className="text-white/30 text-xs font-mono">{asset.contractId?.slice(0, 8) || "—"}…</span>
      </div>

      {/* Tabs */}
      <div className="flex rounded-lg overflow-hidden border border-white/10 text-sm">
        {["deposit", "withdraw"].map((t) => (
          <button
            key={t}
            onClick={() => setTab(t)}
            className={`flex-1 py-2 capitalize transition-colors ${
              tab === t ? "bg-stellar-purple text-white" : "text-white/50 hover:text-white"
            }`}
          >
            {t}
          </button>
        ))}
      </div>

      {/* Form */}
      <form onSubmit={handleSubmit} className="space-y-3">
        <input
          type="number"
          min="0"
          step="any"
          placeholder={`Amount (${asset.symbol})`}
          value={amount}
          onChange={(e) => setAmount(e.target.value)}
          className="w-full bg-white/10 rounded-lg px-4 py-2 text-white placeholder-white/30 outline-none focus:ring-1 focus:ring-stellar-cyan"
        />
        <button
          type="submit"
          disabled={loading || !amount}
          className="w-full bg-stellar-cyan text-stellar-blue font-semibold py-2 rounded-lg hover:opacity-90 disabled:opacity-40 transition-opacity"
        >
          {loading ? "Processing…" : tab === "deposit" ? "Deposit" : "Withdraw"}
        </button>
      </form>

      {txError && <p className="text-stellar-red text-xs">{txError}</p>}
      {txHash && (
        <p className="text-stellar-green text-xs break-all">
          ✓ Tx: {txHash.slice(0, 16)}…
        </p>
      )}
    </div>
  );
}

export default function Save() {
  const { connected, connect } = useFreighter();
  const { address } = useFreighter();

  if (!connected) {
    return (
      <div className="flex flex-col items-center justify-center py-24 gap-4 text-white/50">
        <span className="text-4xl">💰</span>
        <p>Connect your wallet to start saving.</p>
        <button
          onClick={connect}
          className="bg-stellar-purple text-white px-6 py-2 rounded-full text-sm"
        >
          Connect Wallet
        </button>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <h1 className="text-2xl font-bold">Save & Earn</h1>
      <p className="text-white/50 text-sm">
        Deposit assets into yield-bearing vaults and earn yTokens redeemable 1:1 + interest.
      </p>
      <div className="grid md:grid-cols-3 gap-4">
        {ASSETS.map((a) => (
          <VaultCard key={a.symbol} asset={a} address={address} />
        ))}
      </div>
    </div>
  );
}
