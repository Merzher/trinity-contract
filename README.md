### Overview

The contract subsystem enforces Trinity's escrow rules on Stellar. It
records deal terms, accepts funding in a supported token, controls
milestone approvals and payouts, and applies explicitly defined
cancellation and dispute-resolution rules. The contract is the authority
for custody and release of escrowed funds.

### Product context

Trinity is a Stellar-based escrow and milestone-payment application.
This document is the implementation checklist for one subsystem; it
should be followed in order, with each task completed, tested, and
committed before moving on.

### Scope and responsibilities

Contract responsibilities: deterministic state transitions, token
custody, participant authorization, milestone accounting, event
emission, and narrowly scoped dispute/refund paths. The contract does
not inspect uploaded files or call an AI model. Evidence is represented
by hashes or references; off-chain review must culminate in an
authorized on-chain action.

### Technology

Rust, Cargo, Soroban SDK, Stellar CLI, WebAssembly target, Soroban test
utilities, Stellar Testnet RPC, and a compatible Stellar token contract
for testing.

### Prerequisites

Rust toolchain, `wasm32-unknown-unknown` target, Stellar CLI, Git, and a
Stellar Testnet identity managed securely by the CLI. Check the Soroban
documentation for currently supported versions and install the matching
toolchain.

### Local setup

``` bash
rustup update stable
rustup target add wasm32-unknown-unknown
cargo install --locked stellar-cli
cargo new --lib trinity-escrow
cd trinity-escrow
```

Configure the crate as a Soroban contract using the current official
Soroban SDK and examples. Pin compatible dependency versions and record
toolchain versions.

### Environment configuration

Use a non-secret configuration file for network names, RPC URLs,
contract IDs, and public account IDs. Manage deployer identity through
Stellar CLI's secure identity mechanism or a dedicated secret manager.
Never commit seed phrases, secret keys, or private signing material.

### Development workflow

1.  Pick the next unchecked task and create a focused branch.
2.  Implement only the task's stated scope and keep interfaces aligned
    with the other Trinity subsystems.
3.  Add or update tests before considering the task complete.
4.  Run formatting, linting, type checks, and relevant tests.
5.  Update documentation and `.env.example` when behavior or
    configuration changes.
6.  Commit the completed task with a descriptive message, then continue
    to the next task.

### Testing strategy

Write Rust unit tests with Soroban test utilities for every state
transition, authorization boundary, arithmetic edge case, and token
transfer. Add integration tests using a test token contract. Run wasm
builds and resource measurements in CI, then verify end-to-end behavior
on Testnet.

### Testnet deployment

Build the WASM artifact, deploy to Stellar Testnet with a dedicated
deployer identity, initialize with explicit roles and configuration, and
record contract ID, network passphrase, deployment transaction hash, and
version. Publish reproducible scripts that require users to provide
their own secure identity.

### Security and trust boundaries

Treat every contract entry point as adversarially callable. Require
Soroban authorization for privileged actions, use checked arithmetic,
bound user-controlled inputs, prevent duplicate payouts, and test all
failure paths. Document token issuer, arbitrator, upgrade, and timeout
assumptions. Obtain an independent review before mainnet use.

### Definition of done

-   The feature works in the documented environment.
-   Validation and authorization are enforced by the appropriate trusted
    layer, not only by the UI.
-   Automated tests cover normal, invalid, unauthorized, and failure
    paths where applicable.
-   Errors are actionable and do not leak secrets or sensitive data.
-   Documentation and examples reflect the implemented behavior.
-   No private keys, API secrets, or production credentials are
    committed.
