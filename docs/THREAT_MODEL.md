# Trinity Escrow Contract — Threat Model

## Scope
This document covers the `trinity-escrow` Soroban smart contract that
custodies funds and enforces milestone-based escrow on Stellar. It does
not cover the Trinity web app, backend, or off-chain infrastructure except
where they interact with the contract.

## Assets
- Escrowed token balances held by the contract.
- Deal/milestone state and configuration.
- Authorization decisions (who can fund, approve, release, cancel, dispute).
- Contract upgrade/admin authority (if/when enabled).

## Actors
- **Client (buyer/payer):** funds the escrow and approves milestones.
- **Provider (seller/payee):** delivers work and receives released funds.
- **Arbitrator (optional):** resolves disputes when configured.
- **Admin/Deployer:** deploys and may configure/upgrade the contract.
- **Observer:** any third party reading on-chain state/events.
- **Attacker:** any actor attempting to steal funds, bypass auth, or corrupt state.

## Trust Assumptions
1. **Stellar/Soroban runtime is trusted.** Ledger execution, signature
   verification, and token contract behavior follow protocol rules.
2. **Token contract is trusted but external.** The configured asset
   contract correctly implements the Soroban token interface; a malicious
   or non-standard token can break escrow invariants.
3. **Admin/deployer key is trusted.** Compromise of deployer/admin keys
   compromises upgrade/configuration paths (if enabled).
4. **Arbitrator is trusted when configured.** An arbitrator can resolve
   disputes only as permitted by contract rules; a malicious arbitrator can
   misdirect disputed funds within those rules.
5. **Client and provider are mutually untrusted.** Neither party is trusted
   to act honestly; the contract must enforce authorization and state rules.
6. **Off-chain data is untrusted.** Backend records, AI output, and
   off-chain evidence cannot authorize fund movement; only on-chain
   authorization and contract state do.
7. **Transaction submitters are untrusted.** Any account may invoke public
   entry points; all inputs must be validated.
8. **RPC/indexer/frontend are not authoritative.** They may lie or fail;
   the contract state is the source of truth for custody/release.

## Primary Threats & Mitigations

| Threat | Impact | Mitigation |
|---|---|---|
| Unauthorized release/refund | Loss of escrowed funds | `require_auth` on all privileged actions; role checks against stored participants |
| Reentrancy / unexpected token behavior | Double payout or state corruption | Checks-effects-interactions; pull/push ordering; status guards; tested token flows |
| Arithmetic overflow/underflow | Incorrect payouts / locked funds | Checked arithmetic; bounded amounts; reject zero/negative values |
| Invalid state transition | Funds stuck or released early | Explicit state machine; reject disallowed transitions |
| Duplicate payout (double spend) | Loss of funds | Per-milestone `released` flag; idempotent guards; total accounting invariant |
| Replay / duplicate initialization | Takeover or inconsistent state | One-time initialization guard; immutable deal identity |
| Malicious/fee-on-transfer token | Accounting mismatch | Restrict to vetted token contracts; track actual balances; document assumption |
| Front-running / griefing | Stuck deals / UX harm | Deterministic rules; no secret-dependent logic; bounded user inputs |
| Denial of service (large inputs) | Unusable contract | Bound milestone counts/string sizes; predictable storage access |
| Admin/arbitrator key compromise | Unauthorized config/resolution | Minimal privileged surface; documented roles; prefer multisig/timelock off-chain; emit events |
| Upgrade abuse (if upgradeable) | Malicious code replaces contract | Explicit upgrade gate; documented process; disable or time-lock upgrades where possible |

## Invariants
- The sum of released + refundable + remaining escrowed amounts equals the
  accounted funded amount for the deal asset.
- A milestone can be paid out at most once.
- Only configured participant roles can trigger privileged transitions.
- State transitions follow the allowed lifecycle only.

## Out of Scope
- Compromise of user wallets/devices.
- Stellar network consensus failures.
- Vulnerabilities in third-party token contracts beyond documented assumptions.
- Off-chain evidence authenticity (hashes/references only are anchored).

## Security Review Notes
- All entry points treat callers as adversarial.
- Every failure path must return a stable contract error (no panics on bad input).
- An independent audit is required before mainnet deployment.
