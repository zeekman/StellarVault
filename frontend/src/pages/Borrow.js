import React, { useState } from "react";
import { useFreighter } from "../hooks/useFreighter";
import { useVault } from "../hooks/useVault";

const ASSETS = ["XLM", "USDC", "EURC"];

/** Visual LTV health bar */
function LtvMeter({ ltv }) {
  const pct = Math.min(ltv, 100);
  const color =
    pct < 60 ? "bg-stellar-green" : pct < 80 ? "bg-yellow-400" : "bg-stellar-red";
  return (
    <div className="space-y-1">
      <div className="flex justify-between text-xs text-white/50">
        <span>LTV</span>
        <span className={pct >= 80 ? "text-stellar-red font-bold" : ""}>{pct.toFixed(1)}%</span>
      </div>
      <div className="h-2 bg-white/10 rounded-full overflow-hidden">
        <div className={`h-full rounded-full transition-all ${color}`} style={{ width: `${pct}%` }} />
      </div>
      <div className="flex justify-between text-xs text-white/30">
        <span>Safe</span>
        <span>Max 76.9%</span>
        <span>Liquidation</span>
      </div>
    </div>
  );
}

export default function Borrow() {
  const { connected, connect, address } = useFreighter();
  const { borrow, repay, loading, txError, txHash } = useVault(address);

  const [collateralAsset, setCollateralAsset] = useState("XLM");
  const [borrowAsset, setBorrowAsset] = useState("USDC");
  const [collateralAmt, setCollateralAmt] = useState("");
  const [borrowAmt, setBorrowAmt] = useState("");
  const [loanId, setLoanId] = useState("");
  const [repayAmt, setRepayAmt] = useState("");
  const [tab, setTab] = useState("borrow");

  // Compute live LTV (price parity assumed for UI preview).
  const ltv =
    collateralAmt && borrowAmt
      ? (parseFloat(borrowAmt) / parseFloat(collateralAmt)) * 100
      : 0;

  const handleBorrow = async (e) => {
    e.preventDefault();
    await borrow(collateralAsset, borrowAsset, parseFloat(collateralAmt), parseFloat(borrowAmt));
    setCollateralAmt("");
    setBorrowAmt("");
  };

  const handleRepay = async (e) => {
    e.preventDefault();
    await repay(parseInt(loanId, 10), parseFloat(repayAmt));
    setLoanId("");
    setRepayAmt("");
  };

  if (!connected) {
    return (
      <div className="flex flex-col items-center justify-center py-24 gap-4 text-white/50">
        <span className="text-4xl">🏦</span>
        <p>Connect your wallet to borrow.</p>
        <button onClick={connect} className="bg-stellar-purple text-white px-6 py-2 rounded-full text-sm">
          Connect Wallet
        </button>
      </div>
    );
  }

  return (
    <div className="space-y-6 max-w-lg">
      <h1 className="text-2xl font-bold">Borrow</h1>

      {/* Tabs */}
      <div className="flex rounded-lg overflow-hidden border border-white/10 text-sm">
        {["borrow", "repay"].map((t) => (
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

      {tab === "borrow" ? (
        <form onSubmit={handleBorrow} className="bg-white/5 rounded-2xl p-6 space-y-4">
          {/* Collateral */}
          <div className="space-y-1">
            <label className="text-xs text-white/50 uppercase">Collateral Asset</label>
            <select
              value={collateralAsset}
              onChange={(e) => setCollateralAsset(e.target.value)}
              className="w-full bg-white/10 rounded-lg px-4 py-2 text-white outline-none"
            >
              {ASSETS.map((a) => <option key={a} value={a}>{a}</option>)}
            </select>
          </div>
          <input
            type="number" min="0" step="any" placeholder="Collateral amount"
            value={collateralAmt} onChange={(e) => setCollateralAmt(e.target.value)}
            className="w-full bg-white/10 rounded-lg px-4 py-2 text-white placeholder-white/30 outline-none focus:ring-1 focus:ring-stellar-cyan"
          />

          {/* Borrow */}
          <div className="space-y-1">
            <label className="text-xs text-white/50 uppercase">Borrow Asset</label>
            <select
              value={borrowAsset}
              onChange={(e) => setBorrowAsset(e.target.value)}
              className="w-full bg-white/10 rounded-lg px-4 py-2 text-white outline-none"
            >
              {ASSETS.filter((a) => a !== collateralAsset).map((a) => (
                <option key={a} value={a}>{a}</option>
              ))}
            </select>
          </div>
          <input
            type="number" min="0" step="any" placeholder="Borrow amount"
            value={borrowAmt} onChange={(e) => setBorrowAmt(e.target.value)}
            className="w-full bg-white/10 rounded-lg px-4 py-2 text-white placeholder-white/30 outline-none focus:ring-1 focus:ring-stellar-cyan"
          />

          {/* LTV meter */}
          {ltv > 0 && <LtvMeter ltv={ltv} />}

          {ltv > 76.9 && (
            <p className="text-stellar-red text-xs">
              ⚠ LTV exceeds 76.9% — reduce borrow amount or add more collateral.
            </p>
          )}

          <button
            type="submit"
            disabled={loading || !collateralAmt || !borrowAmt || ltv > 76.9}
            className="w-full bg-stellar-cyan text-stellar-blue font-semibold py-2 rounded-lg hover:opacity-90 disabled:opacity-40 transition-opacity"
          >
            {loading ? "Processing…" : "Borrow"}
          </button>
        </form>
      ) : (
        <form onSubmit={handleRepay} className="bg-white/5 rounded-2xl p-6 space-y-4">
          <input
            type="number" min="0" step="1" placeholder="Loan ID"
            value={loanId} onChange={(e) => setLoanId(e.target.value)}
            className="w-full bg-white/10 rounded-lg px-4 py-2 text-white placeholder-white/30 outline-none focus:ring-1 focus:ring-stellar-cyan"
          />
          <input
            type="number" min="0" step="any" placeholder="Repay amount"
            value={repayAmt} onChange={(e) => setRepayAmt(e.target.value)}
            className="w-full bg-white/10 rounded-lg px-4 py-2 text-white placeholder-white/30 outline-none focus:ring-1 focus:ring-stellar-cyan"
          />
          <button
            type="submit"
            disabled={loading || !loanId || !repayAmt}
            className="w-full bg-stellar-purple text-white font-semibold py-2 rounded-lg hover:opacity-90 disabled:opacity-40 transition-opacity"
          >
            {loading ? "Processing…" : "Repay Loan"}
          </button>
        </form>
      )}

      {txError && <p className="text-stellar-red text-xs">{txError}</p>}
      {txHash && <p className="text-stellar-green text-xs break-all">✓ Tx: {txHash.slice(0, 16)}…</p>}
    </div>
  );
}
