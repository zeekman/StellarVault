import React, { useEffect, useState } from "react";
import { useFreighter } from "../hooks/useFreighter";
import { useVault } from "../hooks/useVault";
import { fetchBalances, streamBalances } from "../utils/horizon";

function StatCard({ label, value, sub, color = "text-white" }) {
  return (
    <div className="bg-white/5 rounded-2xl p-5 flex flex-col gap-1">
      <span className="text-white/50 text-xs uppercase tracking-wider">{label}</span>
      <span className={`text-2xl font-bold ${color}`}>{value}</span>
      {sub && <span className="text-white/40 text-xs">{sub}</span>}
    </div>
  );
}

export default function Dashboard() {
  const { connected, address, connect } = useFreighter();
  const { portfolio } = useVault(address);
  const [balances, setBalances] = useState([]);
  const [balLoading, setBalLoading] = useState(false);

  // Fetch balances and start streaming updates.
  useEffect(() => {
    if (!address) return;
    setBalLoading(true);
    fetchBalances(address)
      .then(setBalances)
      .catch(() => {})
      .finally(() => setBalLoading(false));

    const close = streamBalances(address, setBalances);
    return () => close();
  }, [address]);

  if (!connected) {
    return (
      <div className="flex flex-col items-center justify-center py-24 gap-4 text-white/50">
        <span className="text-4xl">🔒</span>
        <p>Connect your wallet to view your portfolio.</p>
        <button
          onClick={connect}
          className="bg-stellar-purple text-white px-6 py-2 rounded-full text-sm"
        >
          Connect Wallet
        </button>
      </div>
    );
  }

  const healthColor =
    portfolio.healthFactor >= 1.5
      ? "text-stellar-green"
      : portfolio.healthFactor >= 1.1
      ? "text-yellow-400"
      : "text-stellar-red";

  return (
    <div className="space-y-8">
      <h1 className="text-2xl font-bold">Portfolio Overview</h1>

      {/* Summary stats */}
      <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
        <StatCard
          label="Total Deposited"
          value={`$${portfolio.totalDeposited.toFixed(2)}`}
          sub="across all vaults"
          color="text-stellar-cyan"
        />
        <StatCard
          label="Total Borrowed"
          value={`$${portfolio.totalBorrowed.toFixed(2)}`}
          sub="outstanding debt"
        />
        <StatCard
          label="Net APY"
          value={`${portfolio.netApy.toFixed(2)}%`}
          sub="estimated annual yield"
          color="text-stellar-green"
        />
        <StatCard
          label="Health Factor"
          value={portfolio.healthFactor > 0 ? portfolio.healthFactor.toFixed(2) : "—"}
          sub={
            portfolio.healthFactor >= 1.5
              ? "Safe"
              : portfolio.healthFactor >= 1.1
              ? "Caution"
              : "At Risk"
          }
          color={healthColor}
        />
      </div>

      {/* Live wallet balances from Horizon */}
      <div>
        <h2 className="text-lg font-semibold mb-3">
          Wallet Balances
          {balLoading && (
            <span className="text-white/30 text-xs ml-2 font-normal">Loading…</span>
          )}
        </h2>
        {balances.length === 0 && !balLoading ? (
          <p className="text-white/40 text-sm">No balances found.</p>
        ) : (
          <div className="space-y-2">
            {balances.map((b) => (
              <div
                key={b.asset + (b.assetIssuer || "")}
                className="bg-white/5 rounded-xl px-5 py-3 flex justify-between items-center"
              >
                <span className="font-medium">{b.asset}</span>
                <span className="text-stellar-cyan font-semibold font-mono">
                  {parseFloat(b.balance).toFixed(4)}
                </span>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Vault positions */}
      {portfolio.positions.length > 0 && (
        <div>
          <h2 className="text-lg font-semibold mb-3">Vault Positions</h2>
          <div className="space-y-2">
            {portfolio.positions.map((pos) => (
              <div
                key={pos.asset}
                className="bg-white/5 rounded-xl px-5 py-4 flex justify-between items-center"
              >
                <div>
                  <span className="font-medium">{pos.symbol}</span>
                  <span className="text-white/40 text-xs ml-2">
                    {pos.asset.slice(0, 8)}…
                  </span>
                </div>
                <div className="text-right">
                  <div className="text-stellar-cyan font-semibold">
                    {pos.balance.toFixed(4)}
                  </div>
                  <div className="text-white/40 text-xs">${pos.usdValue.toFixed(2)}</div>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
