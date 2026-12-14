# EMERGE Rust Core — Preliminary Code Audit

**Document version:** 0.1.0  
**Review status:** Preliminary static review — **not approved for integration yet**  
**Reviewed source:** `emerge-source-completo(1).md`, supplied on 2026-12-12  
**Target workspace:** six-crate Rust workspace described in the source archive  
**Review date:** 2026-12-14

## 1. Purpose and scope

This document records a preliminary review of the Rust implementation proposed for EMERGE. The review examines the source snapshot, its crate boundaries, type-level contracts, runtime behavior, arithmetic safety, resource limits, persistence assumptions, and tests.

The source archive contains the following crates:

- `emerge-core`
- `emerge-stores`
- `emerge-verifier`
- `emerge-abstraction`
- `emerge-explorers`
- `emerge-runtime`

This review is **static**. The source archive was reconstructed into a local workspace for inspection, but `cargo` is not installed in the review environment. Consequently, no claim is made that `cargo test`, `cargo fmt`, or `cargo clippy` passed. The test count stated by the supplied README (14 tests, including compile-fail doctests) remains unverified in this environment.

The Rust source itself was not present in the GitHub repository tree at the time of review. The repository contained the research and architecture documents, but no root `Cargo.toml` or `crates/` workspace. This audit therefore evaluates the supplied source snapshot, not an already integrated repository implementation.

## 2. Executive assessment

The implementation is a useful prototype and a credible starting point for experimentation. Its strongest architectural choices are:

1. Separating exploration from verification and persistence.
2. Using typestate to distinguish unverified and validated hypotheses.
3. Representing validation, refutation, and incomplete work as separate verdicts.
4. Keeping stores append-only at the API level.
5. Recording cycle and foundations-version provenance on stored records.
6. Making the runtime the composition root and exposing replaceable traits for major components.

However, several advertised guarantees are currently stronger than the implementation can enforce. The most important issues concern arithmetic overflow and resource exhaustion in the verifiers, the public construction of the verifier capability, and incomplete enforcement of execution budgets.

**Recommendation:** preserve this source snapshot as a prototype, but do not yet describe it as a secure, independently verifiable, production-ready, or fully deterministic EMERGE core. Resolve the high-priority findings and run the Rust toolchain checks before integration.

## 3. Findings

### RUST-001 — Arithmetic overflow and unchecked numeric conversions

**Severity:** High  
**Affected files:** `crates/verifier/src/lib.rs`, `crates/abstraction/src/lib.rs`, `crates/core/src/foundations.rs`

The verifier computes expressions such as `n * n + n + k` and `m * m + m + k` using `u64`. These operations can overflow for valid values accepted by the public `Claim` constructors. The sieve then casts the result to `usize` without checking whether the value is representable on the target platform.

Trial division also uses `d * d <= v`, which can overflow for sufficiently large values. The abstraction generator uses `k + 1`, which can overflow when `k == u64::MAX`. Foundations versioning uses `self.version + 1` without checking overflow.

**Required action:**
- Use checked arithmetic or a wider intermediate type with explicit range checks.
- Replace `d * d <= v` with an overflow-safe condition such as `d <= v / d`.
- Use `usize::try_from` for conversions.
- Reject claims whose arithmetic cannot be evaluated safely.
- Add boundary tests for zero, maximum values, and values immediately beyond supported limits.

### RUST-002 — The verifier capability is not a security boundary

**Severity:** High  
**Affected files:** `crates/core/src/authority.rs`, `crates/core/src/hypothesis.rs`, `crates/stores/src/lib.rs`

`VerifierCap::mint` is public. Any crate depending on `emerge-core` can construct a capability and pass it to the public store APIs. Likewise, `Hypothesis<Unverified>::validate` is public and accepts any minted capability and caller-supplied evidence.

The comments in the source correctly acknowledge that Rust privacy is crate-scoped and that the current design does not isolate hostile code in the same process. This limitation must remain explicit: the capability currently provides cooperative API discipline, not a security guarantee against untrusted plugins or agents.

**Required action:**
- Do not describe the current capability as preventing arbitrary code from writing or manufacturing validation.
- Define a trust boundary for plugins and agents.
- For adversarial isolation, move verification and write credentials behind a process or sandbox boundary, with a narrow authenticated interface.
- Keep the current typestate design as a useful compile-time invariant, but distinguish it from runtime authorization.

### RUST-003 — The sieve has no effective memory bound

**Severity:** High  
**Affected file:** `crates/verifier/src/lib.rs`

The sieve allocates a vector based on `m * m + m + k`. The configured budget constrains only `m`, not the resulting maximum value or the memory required by the sieve. A claim with a small `m` and an extremely large `k` can therefore request an impractically large allocation or trigger overflow before allocation.

**Required action:**
- Define a maximum supported sieve bound or explicit memory budget.
- Estimate memory before allocation and reject work that exceeds the configured budget.
- Use fallible allocation where appropriate and return `Incomplete` rather than panicking or exhausting the process.
- Include both arithmetic size and memory cost in verifier budgeting.

### RUST-004 — Explorer budgets can be exceeded by pending work

**Severity:** High  
**Affected files:** `crates/explorers/src/lib.rs`, `crates/runtime/src/lib.rs`

`QuadExplorer::explore` adds all assigned pending refinements before checking the new-hypothesis budget. If the pending slice is larger than `ctx.budget`, the explorer can return more hypotheses than its advertised per-cycle budget. In addition, `ctx.budget * 20` can overflow for extreme configuration values.

**Required action:**
- Apply one total output budget to both pending refinements and new proposals.
- Define what happens to pending work that cannot be processed within the current budget.
- Use checked or saturating arithmetic for attempt limits.
- Add tests where pending work alone exceeds the budget.

### RUST-005 — Pending work is removed before successful processing is guaranteed

**Severity:** Medium  
**Affected files:** `crates/stores/src/lib.rs`, `crates/runtime/src/lib.rs`

The runtime removes items from the pending queue using `take` before assigning them to explorers. There is no acknowledgement, lease, or requeue path if an explorer fails to return a refinement, a worker fails, or processing is interrupted.

**Required action:**
- Introduce an explicit pending-work lifecycle (for example, claimed, completed, and retryable).
- Requeue unprocessed items and define retry limits.
- Preserve the original claim and gap when work is retried.
- Test interrupted and unsuccessful processing paths.

### RUST-006 — Quorum semantics allow contradictory verdicts to be treated as refutation

**Severity:** Medium  
**Affected file:** `crates/verifier/src/lib.rs`

The quorum implementation returns `Refuted` as soon as any member returns a refutation, even if another member returns `Validated`. That is a policy choice, but it is not equivalent to resolving disagreement. The current implementation also does not require distinct verifier identities or distinct method names; callers can supply duplicate implementations.

**Required action:**
- Specify the intended policy for contradictory verifier results.
- Consider treating disagreement as `Incomplete` and recording the conflicting results for review.
- Validate verifier identities and prevent accidental duplicate members.
- Document that the current policy is unanimity for validation and refutation-dominates for negative outcomes, rather than a majority quorum.

### RUST-007 — Determinism is not fully established by the current test

**Severity:** Medium  
**Affected files:** `crates/runtime/src/lib.rs`, `crates/stores/src/lib.rs`, `crates/runtime/tests/cycle.rs`

The runtime processes proposals concurrently. When multiple workers enqueue the same pending claim, the first arriving item wins and later duplicates are discarded. If their gaps differ, the retained priority can depend on thread scheduling. The current determinism test compares only a subset of the final state, not complete records, pending contents, evidence, or provenance.

**Required action:**
- Define which parts of a run must be deterministic.
- Make duplicate pending-item merging deterministic (for example, retain the highest priority with a stable tie-break rule).
- Compare normalized complete outputs across repeated runs.
- Avoid claiming full determinism until concurrency-sensitive state is covered.

### RUST-008 — Content identity relies on a non-cryptographic, non-stable hasher

**Severity:** Medium  
**Affected file:** `crates/core/src/id.rs`

The source correctly documents that `DefaultHasher` is not cryptographic and is not guaranteed to remain stable across Rust versions. Since store deduplication relies on this 64-bit identifier, collisions can cause distinct claims to be treated as duplicates, and IDs are unsuitable as durable cross-version identifiers.

**Required action:**
- Before persistent storage or cross-version exchange, replace this identifier with a specified stable digest (the project may evaluate SHA-256, consistent with the repository's selected hash standard).
- Version the identifier format.
- Consider comparing the underlying claim as well as the digest when handling collisions.
- Add compatibility tests with fixed known inputs and expected digests.

### RUST-009 — The human gate is an extension point, not yet a human approval mechanism

**Severity:** Medium  
**Affected file:** `crates/runtime/src/lib.rs`

The `Gate` trait is a useful intervention point, but the supplied `PrintGate` and `SilentGate` implementations both continue automatically. Neither waits for nor records an explicit human decision. Therefore, the current prototype has a replaceable gate interface, not an implemented human approval workflow.

**Required action:**
- Describe this as a future integration point until a real approval mechanism exists.
- When implemented, record the decision, actor, timestamp, scope, and associated cycle or proposal.
- Ensure that stopping, approval, rejection, and timeout behavior are testable.

### RUST-010 — Audit results are reported but not quarantined or reconciled

**Severity:** Medium  
**Affected file:** `crates/runtime/src/lib.rs`

The audit rechecks stored claims and returns those that no longer validate, but it does not mark them as disputed, quarantine them from downstream abstraction, or preserve a structured audit event. A failed audit is visible in the summary, but the knowledge store remains unchanged and the abstraction step may continue using that entry.

**Required action:**
- Preserve the original record and append an audit event rather than silently modifying history.
- Exclude disputed entries from trusted knowledge until resolved.
- Record auditor identity, method, result, and the exact record version reviewed.
- Define a review and reinstatement process.

### RUST-011 — Pending-queue duplicate handling is linear and arrival-sensitive

**Severity:** Medium  
**Affected file:** `crates/stores/src/lib.rs`

The pending queue scans the entire vector to detect duplicates. This is linear per insertion and retains whichever duplicate arrives first, even if a later duplicate carries a higher priority or more useful gap description.

**Required action:**
- Use a keyed structure for efficient lookup.
- Merge duplicate entries using a documented deterministic rule.
- Preserve all materially different evidence or gap information when appropriate.

### RUST-012 — Input and configuration validation is incomplete

**Severity:** Medium  
**Affected files:** `crates/explorers/src/lib.rs`, `crates/runtime/src/lib.rs`, `crates/core/src/claim.rs`

Public constructors accept values that can create invalid ranges or impractical workloads. For example, the random range helper assumes `lo <= hi`, and its inclusive-range calculation can overflow for the full `u64` interval. A zero `k_max` can produce an invalid range in the explorer. Public claims also have no explicit size or domain validation.

**Required action:**
- Validate foundations and runtime configuration at construction.
- Make range generation return a result for invalid bounds.
- Bound claim parameter sizes and domain-specific values.
- Return structured errors instead of panicking on invalid input.

## 4. Claims that need more precise wording

The supplied README and comments contain useful design intentions, but the following wording should be qualified until the corresponding mechanisms are implemented and tested:

| Current claim or implication | More accurate description |
|---|---|
| Only the verifier can write | Store writes require a publicly constructible capability; this is cooperative API discipline, not hostile-code isolation. |
| Two independent methods establish validation | Two configured verifier implementations must agree; independence is not established merely by putting two objects in the vector. |
| Human gate | A gate trait exists; the supplied implementations do not request human approval. |
| Deterministic execution | The test checks selected output fields; scheduling-sensitive pending deduplication remains. |
| Audit protects the knowledge base | Audit detects and reports failed rechecks; it does not yet quarantine or reconcile records. |
| Append-only stores preserve history | The in-memory API has no edit/delete operation; durable, tamper-evident history is not implemented. |

## 5. Positive design elements to preserve

The following ideas are worth retaining while correcting the implementation:

- The separation between proposal, verification, and persistence.
- Typestate for unverified versus validated hypotheses.
- Explicit `Validated`, `Refuted`, and `Incomplete` outcomes.
- The use of negative results and counterexamples as research information.
- Versioned foundations and provenance on stored records.
- Append-only interfaces as the default history model.
- Replaceable traits for explorers, verifiers, abstraction, and structure generation.
- The explicit acknowledgement that in-process Rust visibility is not a security sandbox.

These are prototype strengths, not proof that the complete system already satisfies every intended guarantee.

## 6. Recommended remediation order

1. **Safety of arithmetic and resource use:** resolve RUST-001 and RUST-003.
2. **Correct budget enforcement and work recovery:** resolve RUST-004 and RUST-005.
3. **Trust and verdict semantics:** resolve RUST-002 and RUST-006.
4. **Historical integrity and audit lifecycle:** resolve RUST-010 and RUST-011.
5. **Determinism and stable identity:** resolve RUST-007 and RUST-008.
6. **Input validation and accurate documentation:** resolve RUST-009 and RUST-012, then revise README claims.
7. **Toolchain verification:** run formatting, tests, linting, and boundary tests on the corrected workspace.

## 7. Required verification before integration

Run these commands from the workspace root after the source has been assembled as actual Rust files:

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Also add targeted tests for:

- Arithmetic overflow and platform-size conversion.
- Extremely large sieve bounds and allocation refusal.
- Pending work larger than an explorer's budget.
- Retry/requeue behavior after failed processing.
- Contradictory and duplicated verifier members.
- Deterministic merging of duplicate pending items.
- Full normalized output equality across repeated concurrent runs.
- Audit failure quarantine and subsequent reinstatement.
- Invalid configuration and invalid random-range bounds.

A successful run of these commands is necessary but not sufficient for security or mathematical correctness. Verifier algorithms must also be independently reviewed for the claims they are intended to establish.

## 8. Integration decision

**Decision: defer Rust workspace integration until the high-severity findings are addressed and toolchain verification is available.**

The supplied code should be retained as a historical prototype. Corrections should be made in traceable commits, with the original behavior, reason for each change, tests, and observed results recorded. Do not overwrite the supplied snapshot or present this static review as an executed test report.

This audit is itself versioned documentation. It may be superseded by a later review, but its findings and rationale should remain available in the repository history.


## 9. Follow-up: experimental correction workspace (2026-12-14)

A separate workspace has been published under `rust-test-workspace/`. It is explicitly marked **TEST ONLY** and is not an approved production integration. The original source snapshot and this audit remain preserved.

The test workspace includes preliminary corrections for:
- Overflow-safe trial-division loop bounds.
- Checked evaluation of the toy polynomial and an explicit operational ceiling; unsupported values return `Incomplete`.
- A bounded sieve with checked conversions and fallible memory reservation.
- Inclusive random range handling across the full `u64` interval.
- Shared output budgeting for pending refinements and new explorer proposals.
- Runtime dequeue bounded by aggregate per-cycle explorer capacity.
- Saturating neighbor arithmetic and checked foundations-version increments.

Regression tests were added for several of these boundaries. **They have not been executed in this environment** because neither `cargo` nor `rustc` was available. Therefore these changes are source-level corrections only; compilation and test success remain unverified.

The workspace does not resolve every finding in this audit. In particular, capability minting is still not a security boundary, pending work is not durably recoverable after process failure, quorum independence is not established, audit failures are not quarantined, and stable cryptographic identifiers are not implemented.

**Updated integration decision:** keep the experimental workspace separate. Do not merge it into the official core until a local Rust toolchain run, independent review, and remaining high-priority design work are completed.

## 10. Follow-up: Rust 1.87.0 toolchain validation (2026-12-14)

The earlier statements that the workspace had not been compiled or tested describe the original static-review environment and remain part of that historical record. A later local verification established Rust 1.87.0 as the MSRV for the experimental workspace.

The following four commands completed successfully locally using Rust 1.87.0:

```bash
cargo +1.87.0 fmt --all -- --check
cargo +1.87.0 check --workspace --all-targets
cargo +1.87.0 test --workspace --all-targets
cargo +1.87.0 clippy --workspace --all-targets --all-features -- -D warnings
```

All four commands also completed successfully locally using stable Rust 1.100.1:

```bash
cargo +stable fmt --all -- --check
cargo +stable check --workspace --all-targets
cargo +stable test --workspace --all-targets
cargo +stable clippy --workspace --all-targets --all-features -- -D warnings
```

On each toolchain, the test command passed 18 tests with no failures, and Clippy completed with warnings denied. The workspace has no external crate dependencies, and the tested code uses no API requiring a compiler newer than 1.87.0.

**CI status — pending confirmation:** GitHub Actions is configured to run the four checks on Rust 1.87.0 and `stable`, but the first automatic execution of this new matrix has not yet been observed. No workflow was manually dispatched for this follow-up.

This toolchain result updates the build-validation status only. It does not resolve the architectural findings above or approve integration: the workspace remains experimental and separate from the official core.
