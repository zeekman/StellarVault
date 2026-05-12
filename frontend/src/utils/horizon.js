/**
 * horizon.js — Stellar Horizon API helpers.
 *
 * Uses @stellar/stellar-sdk's Horizon.Server to fetch account data,
 * balances, and transaction history.  Also exposes a streaming helper
 * for real-time balance updates.
 */

import { Horizon } from "@stellar/stellar-sdk";

const HORIZON_URL =
  process.env.REACT_APP_HORIZON_URL || "https://horizon-testnet.stellar.org";

const horizon = new Horizon.Server(HORIZON_URL, { allowHttp: false });

// ── Account & balances ────────────────────────────────────────────────────────

/**
 * Fetch all balances for an account.
 * Returns an array of { asset, balance } objects.
 *
 * @param {string} address — Stellar public key
 * @returns {Promise<Array<{asset: string, balance: string}>>}
 */
export async function fetchBalances(address) {
  const account = await horizon.accounts().accountId(address).call();
  return account.balances.map((b) => ({
    asset: b.asset_type === "native" ? "XLM" : b.asset_code,
    balance: b.balance,
    assetIssuer: b.asset_issuer || null,
  }));
}

// ── Transaction history ───────────────────────────────────────────────────────

const PAGE_SIZE = 20;

/**
 * Fetch paginated transaction history for an account.
 *
 * @param {string} address  — Stellar public key
 * @param {string|null} cursor — paging token for next page
 * @returns {Promise<{records: Array, next: string|null}>}
 */
export async function fetchTransactions(address, cursor = null) {
  let builder = horizon
    .transactions()
    .forAccount(address)
    .order("desc")
    .limit(PAGE_SIZE);

  if (cursor) builder = builder.cursor(cursor);

  const page = await builder.call();

  const records = page.records.map((tx) => ({
    hash: tx.hash,
    created_at: tx.created_at,
    type: classifyTx(tx),
    amount: null, // enriched below if needed
    asset: null,
    memo: tx.memo,
  }));

  const next =
    page.records.length === PAGE_SIZE
      ? page.records[page.records.length - 1].paging_token
      : null;

  return { records, next };
}

/**
 * Classify a transaction by its memo or operation type.
 * Returns one of: "deposit" | "withdraw" | "borrow" | "repay" | "other"
 */
function classifyTx(tx) {
  const memo = (tx.memo || "").toLowerCase();
  if (memo.includes("deposit")) return "deposit";
  if (memo.includes("withdraw")) return "withdraw";
  if (memo.includes("borrow")) return "borrow";
  if (memo.includes("repay")) return "repay";
  return "other";
}

// ── Real-time streaming ───────────────────────────────────────────────────────

/**
 * Stream real-time balance updates for an account.
 *
 * @param {string}   address  — Stellar public key
 * @param {Function} onUpdate — called with updated balances array
 * @returns {Function} close — call to stop the stream
 */
export function streamBalances(address, onUpdate) {
  // Horizon streams payments; re-fetch balances on each new payment.
  const close = horizon
    .payments()
    .forAccount(address)
    .cursor("now")
    .stream({
      onmessage: async () => {
        try {
          const balances = await fetchBalances(address);
          onUpdate(balances);
        } catch {
          // Ignore transient errors in stream.
        }
      },
      onerror: () => {
        // Stream errors are non-fatal; the UI will show stale data.
      },
    });

  return close;
}

// ── Friendbot ─────────────────────────────────────────────────────────────────

/**
 * Fund a testnet account via Friendbot.
 * @param {string} address
 */
export async function fundWithFriendbot(address) {
  const res = await fetch(
    `https://friendbot.stellar.org?addr=${encodeURIComponent(address)}`
  );
  if (!res.ok) throw new Error("Friendbot funding failed");
  return res.json();
}
