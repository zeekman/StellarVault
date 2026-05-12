/**
 * StellarVault Indexer — Node.js Horizon event listener.
 *
 * Streams all transactions from Horizon and indexes those that interact
 * with the StellarVault contracts.  Exposes a simple REST API so the
 * frontend can query indexed events without hitting Horizon directly.
 *
 * Endpoints:
 *   GET /events              — all indexed events (newest first)
 *   GET /events/:account     — events for a specific account
 *   GET /health              — liveness check
 */

"use strict";

require("dotenv").config();

const express = require("express");
const { Horizon } = require("@stellar/stellar-sdk");

const HORIZON_URL = process.env.HORIZON_URL || "https://horizon-testnet.stellar.org";
const PORT = parseInt(process.env.PORT || "3001", 10);

const CONTRACT_IDS = new Set(
  [
    process.env.VAULT_CONTRACT_ID,
    process.env.POOL_CONTRACT_ID,
    process.env.ORACLE_CONTRACT_ID,
    process.env.LIQUIDATION_CONTRACT_ID,
  ].filter(Boolean)
);

const horizon = new Horizon.Server(HORIZON_URL, { allowHttp: false });

// ── In-memory event store (replace with a DB for production) ─────────────────

/** @type {Array<IndexedEvent>} */
const events = [];
const MAX_EVENTS = 10_000;

/**
 * @typedef {Object} IndexedEvent
 * @property {string} hash
 * @property {string} created_at
 * @property {string} type        — deposit | withdraw | borrow | repay | other
 * @property {string|null} account
 * @property {string|null} memo
 */

// ── Event classification ──────────────────────────────────────────────────────

function classifyMemo(memo) {
  const m = (memo || "").toLowerCase();
  if (m.includes("deposit")) return "deposit";
  if (m.includes("withdraw")) return "withdraw";
  if (m.includes("borrow")) return "borrow";
  if (m.includes("repay")) return "repay";
  return "other";
}

function isVaultTx(tx) {
  // A transaction is relevant if its memo references a known contract ID,
  // or if it contains an invoke_host_function operation (Soroban call).
  if (CONTRACT_IDS.size === 0) return true; // index everything if no IDs configured
  const memo = tx.memo || "";
  for (const id of CONTRACT_IDS) {
    if (memo.includes(id)) return true;
  }
  // Also index Soroban transactions (operation_count > 0 and fee > base).
  return tx.operation_count > 0 && parseInt(tx.fee_charged, 10) > 100;
}

// ── Horizon streaming ─────────────────────────────────────────────────────────

let streamCursor = "now";

function startStream() {
  console.log(`[indexer] Starting Horizon transaction stream (cursor=${streamCursor})…`);

  horizon
    .transactions()
    .cursor(streamCursor)
    .stream({
      onmessage(tx) {
        streamCursor = tx.paging_token;

        if (!isVaultTx(tx)) return;

        const event = {
          hash: tx.hash,
          created_at: tx.created_at,
          type: classifyMemo(tx.memo),
          account: tx.source_account,
          memo: tx.memo || null,
        };

        events.unshift(event); // newest first
        if (events.length > MAX_EVENTS) events.pop();

        console.log(`[indexer] ${event.type.padEnd(8)} ${event.hash.slice(0, 12)}… ${event.account.slice(0, 8)}…`);
      },
      onerror(err) {
        console.error("[indexer] Stream error:", err.message || err);
        // Reconnect after a short delay.
        setTimeout(startStream, 5_000);
      },
    });
}

// ── REST API ──────────────────────────────────────────────────────────────────

const app = express();
app.use(express.json());

// CORS for local frontend dev.
app.use((req, res, next) => {
  res.setHeader("Access-Control-Allow-Origin", "*");
  next();
});

/** GET /health */
app.get("/health", (_req, res) => {
  res.json({ status: "ok", indexed: events.length, cursor: streamCursor });
});

/** GET /events?limit=50&type=deposit */
app.get("/events", (req, res) => {
  const limit = Math.min(parseInt(req.query.limit || "50", 10), 500);
  const type = req.query.type;
  const filtered = type ? events.filter((e) => e.type === type) : events;
  res.json(filtered.slice(0, limit));
});

/** GET /events/:account */
app.get("/events/:account", (req, res) => {
  const { account } = req.params;
  const limit = Math.min(parseInt(req.query.limit || "50", 10), 500);
  const filtered = events.filter((e) => e.account === account);
  res.json(filtered.slice(0, limit));
});

// ── Bootstrap ─────────────────────────────────────────────────────────────────

app.listen(PORT, () => {
  console.log(`[indexer] REST API listening on http://localhost:${PORT}`);
  startStream();
});
