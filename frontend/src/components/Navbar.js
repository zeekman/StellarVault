import React from "react";
import { NavLink } from "react-router-dom";
import { useFreighter } from "../hooks/useFreighter";

const NAV_LINKS = [
  { to: "/dashboard", label: "Dashboard" },
  { to: "/save", label: "Save" },
  { to: "/borrow", label: "Borrow" },
  { to: "/pools", label: "Pools" },
  { to: "/history", label: "History" },
];

export default function Navbar() {
  const { connected, address, wrongNetwork, error, connect, disconnect } =
    useFreighter();

  const short = address
    ? `${address.slice(0, 4)}…${address.slice(-4)}`
    : null;

  return (
    <nav className="bg-stellar-blue border-b border-white/10 px-4 py-3 flex items-center justify-between">
      {/* Logo */}
      <span className="text-stellar-cyan font-bold text-xl tracking-tight">
        ✦ StellarVault
      </span>

      {/* Links */}
      <ul className="hidden md:flex gap-6 text-sm">
        {NAV_LINKS.map(({ to, label }) => (
          <li key={to}>
            <NavLink
              to={to}
              className={({ isActive }) =>
                isActive
                  ? "text-stellar-cyan font-semibold"
                  : "text-white/70 hover:text-white transition-colors"
              }
            >
              {label}
            </NavLink>
          </li>
        ))}
      </ul>

      {/* Wallet */}
      <div className="flex items-center gap-3 text-sm">
        {wrongNetwork && (
          <span className="text-stellar-red text-xs font-medium">
            Wrong network
          </span>
        )}
        {error && (
          <span className="text-stellar-red text-xs" title={error}>
            Wallet error
          </span>
        )}
        {connected ? (
          <div className="flex items-center gap-2">
            <span className="bg-white/10 rounded-full px-3 py-1 font-mono text-xs">
              {short}
            </span>
            <button
              onClick={disconnect}
              className="text-white/50 hover:text-white text-xs transition-colors"
            >
              Disconnect
            </button>
          </div>
        ) : (
          <button
            onClick={connect}
            className="bg-stellar-purple hover:bg-stellar-purple/80 text-white px-4 py-1.5 rounded-full text-sm font-medium transition-colors"
          >
            Connect Wallet
          </button>
        )}
      </div>
    </nav>
  );
}
