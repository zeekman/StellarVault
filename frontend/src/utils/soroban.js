/**
 * soroban.js — helpers for invoking Soroban smart contracts.
 *
 * Uses @stellar/stellar-sdk to build transactions and the Soroban RPC
 * to simulate + submit them.  Freighter signs the XDR.
 */

import {
  Contract,
  Networks,
  SorobanRpc,
  TransactionBuilder,
  nativeToScVal,
  Address,
  BASE_FEE,
  xdr,
} from "@stellar/stellar-sdk";

const RPC_URL = process.env.REACT_APP_RPC_URL;
const PASSPHRASE =
  process.env.REACT_APP_NETWORK_PASSPHRASE ||
  Networks.TESTNET;

const server = new SorobanRpc.Server(RPC_URL, { allowHttp: false });

/**
 * Build, simulate, sign (via Freighter), and submit a Soroban contract call.
 *
 * @param {object} opts
 * @param {string}   opts.contractId  — Soroban contract address (C…)
 * @param {string}   opts.method      — contract function name
 * @param {xdr.ScVal[]} opts.args     — already-encoded ScVal arguments
 * @param {string}   opts.source      — caller's Stellar public key
 * @param {Function} opts.sign        — Freighter sign(xdr) → signedXdr
 * @returns {Promise<string>}         — transaction hash
 */
export async function invokeContract({ contractId, method, args, source, sign }) {
  // Load source account.
  const account = await server.getAccount(source);

  const contract = new Contract(contractId);

  // Build transaction.
  const tx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: PASSPHRASE,
  })
    .addOperation(contract.call(method, ...args))
    .setTimeout(30)
    .build();

  // Simulate to get resource footprint.
  const simResult = await server.simulateTransaction(tx);
  if (SorobanRpc.Api.isSimulationError(simResult)) {
    throw new Error(`Simulation failed: ${simResult.error}`);
  }

  // Assemble the transaction with the simulation result.
  const assembled = SorobanRpc.assembleTransaction(tx, simResult).build();

  // Sign via Freighter.
  const signedXdr = await sign(assembled.toXDR());

  // Submit.
  const response = await server.sendTransaction(
    TransactionBuilder.fromXDR(signedXdr, PASSPHRASE)
  );

  if (response.status === "ERROR") {
    throw new Error(`Submit failed: ${response.errorResult?.toXDR()}`);
  }

  // Poll for confirmation.
  let result = response;
  while (result.status === "PENDING" || result.status === "NOT_FOUND") {
    await new Promise((r) => setTimeout(r, 1500));
    result = await server.getTransaction(response.hash);
  }

  if (result.status !== "SUCCESS") {
    throw new Error(`Transaction failed: ${result.status}`);
  }

  return response.hash;
}

// ── ScVal helpers ─────────────────────────────────────────────────────────────

/** Encode a Stellar address as ScVal. */
export const addressVal = (addr) =>
  new Address(addr).toScVal();

/** Encode an i128 as ScVal. */
export const i128Val = (n) =>
  nativeToScVal(BigInt(Math.round(n * 1e7)), { type: "i128" });

/** Encode a u64 as ScVal. */
export const u64Val = (n) =>
  nativeToScVal(BigInt(n), { type: "u64" });

/** Parse an i128 ScVal result back to a JS number (÷ 1e7). */
export function parseI128(scVal) {
  try {
    const big = xdr.ScVal.fromXDR(scVal, "base64").i128();
    const lo = BigInt(big.lo().toString());
    const hi = BigInt(big.hi().toString());
    const combined = (hi << 64n) | lo;
    return Number(combined) / 1e7;
  } catch {
    return 0;
  }
}
