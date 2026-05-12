import React, { useEffect, useState } from "react";
import { useFreighter } from "../hooks/useFreighter";
import { useVault } from "../hooks/useVault";

const POOL_ASSETS = [
  { symbol: "XLM", icon: "⭐" },
  { symbol: "USDC", icon: "💵" },
  { symbol: "EURC", icon: "💶" },
];

function PoolRow({ pool, address }) {
  const [amount, setAmount] = useState("");
  const { provideLiquidity, loading } = useVault(address);

  const handleProvide = async (e) => {
    e.preventDefault();
    const val = parseFloat(amount);
    if (!val || val <= 0) return;
    await provideLiquidity(pool.symbol, val);
    setAmount("");
  };

  return (
    <div className="bg-white/5 rounded-2xl p-5 flex flex-col md:flex-row md:items-center gap-4">
      {/* Pool info */}
      <div className="flex items-center gap-3 flex-1">
        <span className="text-3xl">{pool.icon}</span>
        <div>
          <div className="font-bold">{pool.symbol} Pool</div>
          <div className="text-white/40 text-xs">Lending liquidity pool</div>
        </div>
      </div>

      {/* Stats */}
      <div className="flex gap-6 text-sm">
        <div className="text-center">
          <div className="text-white/40 text-xs uppercase">APY</div>
          <div className="text-stellar-green font-semibold">{pool.apy}%</div>
        </div>
        <div className="text-center">
          <div className="text-white/40 text-xs uppercase">TVL</div>
          <div className="font-semibold">${pool.tvl.toLocaleString()}</div>
        </div>
        <div className="text-center">
          <div className="text-white/40 text-xs uppercase">Utilisation</div>
          <div className="font-semibold">{pool.utilisation}%</div>
        </div>
      </div>

      {/* Provide liquidity */}
      {address && (
        <form onSubmit={handleProvide} className="flex gap-2">
          <input
            type="number" min="0" step="any" placeholder="Amount"
            value={amount} onChange={(e) => setAmount(e.target.value)}
            className="w-28 bg-white/10 rounded-lg px-3 py-1.5 text-sm text-white placeholder-white/30 outline-none focus:ring-1 focus:ring-stellar-cyan"
          />
          <button
            type="submit"
            disabled={loading || !amount}
            className="bg-stellar-cyan text-stellar-blue text-sm font-semibold px-4 py-1.5 rounded-lg hover:opacity-90 disabled:opacity-40 transition-opacity"
          >
            {loading ? "…" : "Provide"}
          </button>
        </form>
      )}
    </div>
  );
}

export default function Pools() {
  const { address } = useFreighter();
  const { getPoolStats, loading } = useVault(address);
  const [pools, setPools] = useState(
    POOL_ASSETS.map((a) => ({ ...a, apy: 0, tvl: 0, utilisation: 0 }))
  );

  useEffect(() => {
    (async () => {
      const stats = await getPoolStats();
      if (stats) setPools(stats);
    })();
  }, [getPoolStats]);

  return (
    <div className="space-y-6">
      <h1 className="text-2xl font-bold">Liquidity Pools</h1>
      <p className="text-white/50 text-sm">
        Provide liquidity to earn a share of borrowing fees. Rates adjust dynamically with utilisation.
      </p>
      {loading ? (
        <div className="text-white/40 py-8 text-center">Loading pools…</div>
      ) : (
        <div className="space-y-3">
          {pools.map((p) => (
            <PoolRow key={p.symbol} pool={p} address={address} />
          ))}
        </div>
      )}
    </div>
  );
}
