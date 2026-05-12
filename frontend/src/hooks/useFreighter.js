import { useState, useEffect, useCallback } from "react";
import {
  isConnected,
  getAddress,
  requestAccess,
  getNetwork,
  signTransaction,
} from "@stellar/freighter-api";

const REQUIRED_NETWORK = process.env.REACT_APP_NETWORK || "testnet";

/**
 * useFreighter — manages Freighter wallet state.
 *
 * Returns:
 *   connected      boolean
 *   address        string | null
 *   network        string | null
 *   wrongNetwork   boolean
 *   error          string | null
 *   connect()      async fn
 *   disconnect()   fn
 *   sign(xdr)      async fn → signed XDR string
 */
export function useFreighter() {
  const [connected, setConnected] = useState(false);
  const [address, setAddress] = useState(null);
  const [network, setNetwork] = useState(null);
  const [error, setError] = useState(null);

  // Check if Freighter is already connected on mount.
  useEffect(() => {
    (async () => {
      try {
        const ok = await isConnected();
        if (ok) {
          const { address: addr } = await getAddress();
          const { network: net } = await getNetwork();
          setAddress(addr);
          setNetwork(net);
          setConnected(true);
        }
      } catch {
        // Freighter not installed or not connected — silently ignore.
      }
    })();
  }, []);

  const connect = useCallback(async () => {
    setError(null);
    try {
      const { address: addr, error: err } = await requestAccess();
      if (err) throw new Error(err);
      const { network: net } = await getNetwork();
      setAddress(addr);
      setNetwork(net);
      setConnected(true);
    } catch (e) {
      setError(e.message || "Failed to connect wallet");
    }
  }, []);

  const disconnect = useCallback(() => {
    setConnected(false);
    setAddress(null);
    setNetwork(null);
  }, []);

  /**
   * Sign a Stellar transaction XDR via Freighter.
   * @param {string} xdr — base64-encoded transaction envelope XDR
   * @returns {Promise<string>} signed XDR
   */
  const sign = useCallback(
    async (xdr) => {
      setError(null);
      const { signedTxXdr, error: err } = await signTransaction(xdr, {
        networkPassphrase: process.env.REACT_APP_NETWORK_PASSPHRASE,
      });
      if (err) throw new Error(err);
      return signedTxXdr;
    },
    []
  );

  return {
    connected,
    address,
    network,
    wrongNetwork: connected && network !== REQUIRED_NETWORK,
    error,
    connect,
    disconnect,
    sign,
  };
}
