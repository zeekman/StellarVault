import React, { useEffect, useState, useCallback } from "react";
import { useFreighter } from "../hooks/useFreighter";
import { fetchTransactions } from "../utils/horizon";

const TYPE_LABELS = {
  deposit: { label: "Deposit", color: "text-stellar-green" },
  withdraw: { label: "Withdraw", color: "text-yellow-400" },
  borrow: { label: "Borrow", color: "text-stellar-cyan" },
  repay: { label: "Repay", color: "text-stellar-purple" },
  other: { label: "Other", color: "text-white/50" },
};

function TxRow({ tx }) {
  const type = TYPE_LABELS[tx.type] || TYPE_LABELS.other;
  return (
    <div className="bg-white/5 rounded-xl px-5 py-3 flex items-center justify-between text-sm">
      <div className="flex items-center gap-3">
        <span className={`font-semibold ${type.color}`}>{type.label}</span>
        <span className="text-white/40 font-mono text-xs">
          {tx.hash.slice(0, 8)}…{tx.hash.slice(-4)}
        </span>
      </div>
      <div className="text-right">
        <div className="text-white/80">{tx.amount ? `${tx.amount} ${tx.asset}` : "—"}</div>
        <div className="text-white/30 text-xs">{new Date(tx.created_at).toLocaleString()}</div>
      </div>
    </div>
  );
}

export default function History() {
  const { connected, address, connect } = useFreighter();
  const [txs, setTxs] = useState([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState(null);
  const [cursor, setCursor] = useState(null);
  const [hasMore, setHasMore] = useState(false);

  const load = useCallback(
    async (nextCursor = null) => {
      if (!address) return;
      setLoading(true);
      setError(null);
      try {
        const { records, next } = await fetchTransactions(address, nextCursor);
        setTxs((prev) => (nextCursor ? [...prev, ...records] : records));
        setCursor(next);
        setHasMore(!!next);
      } catch (e) {
        setError(e.message || "Failed to load transactions");
      } finally {
        setLoading(false);
      }
    },
    [address]
  );

  useEffect(() => {
    if (address) load();
  }, [address, load]);

  if (!connected) {
    return (
      <div className="flex flex-col items-center justify-center py-24 gap-4 text-white/50">
        <span className="text-4xl">📜</span>
        <p>Connect your wallet to view transaction history.</p>
        <button onClick={connect} className="bg-stellar-purple text-white px-6 py-2 rounded-full text-sm">
          Connect Wallet
        </button>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <h1 className="text-2xl font-bold">Transaction History</h1>
        <button
          onClick={() => load()}
          disabled={loading}
          className="text-stellar-cyan text-sm hover:underline disabled:opacity-40"
        >
          {loading ? "Loading…" : "Refresh"}
        </button>
      </div>

      {error && <p className="text-stellar-red text-sm">{error}</p>}

      {txs.length === 0 && !loading ? (
        <p className="text-white/40 text-sm py-8 text-center">No transactions found.</p>
      ) : (
        <div className="space-y-2">
          {txs.map((tx) => (
            <TxRow key={tx.hash} tx={tx} />
          ))}
        </div>
      )}

      {hasMore && (
        <button
          onClick={() => load(cursor)}
          disabled={loading}
          className="w-full py-2 text-sm text-white/50 hover:text-white border border-white/10 rounded-xl transition-colors disabled:opacity-40"
        >
          {loading ? "Loading…" : "Load more"}
        </button>
      )}
    </div>
  );
}
