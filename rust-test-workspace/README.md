# EMERGE Rust Test Workspace — Experimental Prototype

> **TEST ONLY — NOT A STABLE RELEASE, NOT PRODUCTION SOFTWARE, AND NOT YET THE OFFICIAL EMERGE CORE.**

This directory contains a reconstructed and corrected experimental Rust workspace based on the source snapshot supplied for EMERGE review. It is published to make the prototype inspectable, testable, and open to criticism.

## Scope

The workspace contains six crates: `emerge-core`, `emerge-stores`, `emerge-verifier`, `emerge-abstraction`, `emerge-explorers`, and `emerge-runtime`. It demonstrates a discovery loop with proposal, verification, append-only in-memory records, abstraction, and a runtime scheduler.

## Rust toolchain policy

The minimum supported Rust version (MSRV) for this experimental workspace is **1.87.0**. All six crates inherit `rust-version` from the workspace manifest. Rust 1.87.0 and stable (1.100.1) each passed the four workspace checks locally. GitHub Actions is configured to run those checks on both toolchains; its first automatic run of the new matrix is still pending confirmation.

## Corrections in this test revision

- Replaced overflow-prone primality loop condition `d * d <= v` with `d <= v / d`.
- Added checked arithmetic for the toy polynomial `n²+n+k`; values beyond the prototype's explicit operational ceiling return `Incomplete` rather than overflowing.
- Bounded sieve size, used checked integer conversion, and used fallible reservation before allocation.
- Made the random inclusive range helper handle the full `u64` interval without overflowing its width; reversed bounds are rejected.
- Made pending refinements share the explorer's total output budget and used saturating multiplication for attempt limits.
- Limited runtime dequeue size to the aggregate capacity of the explorers for the current cycle.
- Replaced unchecked `k + 1` and foundations-version increments with overflow-aware operations.
- Added regression tests for arithmetic/resource boundaries and explorer budgets.

## Important limitations

- At the time of the initial publication, the review environment did not have `cargo` or `rustc`; no checks were claimed then. Subsequent local validation passed on Rust 1.87.0 and stable (Rust 1.100.1). The first automatic GitHub Actions run of the newly configured toolchain matrix is pending confirmation. This does not change the workspace's experimental status.
- The in-memory stores are not durable storage.
- `VerifierCap` is a cooperative API discipline, not a security boundary against hostile code in the same process.
- The quorum implementation and auditor still require independent design review.
- Pending-work recovery after process failure, durable tamper evidence, stable cryptographic content IDs, and an actual human approval workflow remain future work.
- The configured arithmetic ceiling is an operational guard for this toy domain, not a mathematical theorem or a general-purpose number-theory limit.

## How to test locally

Install Rust 1.87.0 or a newer stable toolchain, then run from this directory:

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo run -p emerge-runtime --release -- 25 2024
```

Record the Rust toolchain version and complete command output when reporting results. A successful test suite does not establish security, correctness for arbitrary domains, or production readiness.

## Status

**Experimental test workspace, version 0.1.0-test.** Changes must remain traceable. Do not silently replace the original source snapshot or treat this prototype as an approved production integration.
