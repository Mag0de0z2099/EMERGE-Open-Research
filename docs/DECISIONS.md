# EMERGE — Architectural and Research Decision Log

**Document:** `docs/DECISIONS.md`  
**Version:** 0.1.0  
**Status:** Initial record  
**Project:** EMERGE Open Research

---

## 1. Purpose

This document records significant architectural, scientific, methodological, and operational decisions made during the development of EMERGE.

Its purpose is to preserve the reasoning behind decisions, including their context, alternatives, expected consequences, evidence, and observed results.

EMERGE must maintain a traceable history of its evolution. A decision may be revised, superseded, or rejected, but its historical record must not be silently erased.

This log complements, rather than replaces, the project's architecture documentation, agent instructions, experiment records, source history, and test results.

## 2. Fundamental principles

The following principles guide decisions recorded in this document:

1. **Traceability:** significant changes should document what changed, why it changed, and what evidence supports the change.
2. **Reproducibility:** experiments should include enough information to reproduce their methods and assess their results whenever practical.
3. **Epistemic transparency:** hypotheses, assumptions, preliminary observations, and validated results must remain distinguishable.
4. **Historical preservation:** previous implementations and the reasoning behind them should remain accessible.
5. **Critical evaluation:** no decision is permanently exempt from examination, testing, or revision.
6. **Continuity without stagnation:** preserving history must not prevent the system from evolving.
7. **Explicit responsibility:** proposals and modifications should identify their originating agent, person, process, or experiment when that information is available.

## 3. Decision record format

Each significant decision should use the following structure:

### Decision ID: ADR-XXX

- **Title:** Short descriptive name.
- **Date:** Date of registration (ISO 8601: YYYY-MM-DD).
- **Status:** Proposed / Accepted / Rejected / Superseded / Under Review.
- **Category:** Architecture / Research / Methodology / Security / Autonomy / Evolution.
- **Origin:** Person, agent, experiment, or observation that initiated the proposal.

#### Context
Describe the problem, circumstances, and observations that motivated the decision.

#### Decision
State what was decided and why.

#### Alternatives considered
Record relevant alternatives and the reasons for accepting or rejecting them.

#### Expected consequences
Describe anticipated benefits, limitations, dependencies, and risks.

#### Evidence and validation
Include tests, experiments, measurements, references, or reproducible procedures. If evidence is unavailable, explicitly state that the proposal is unvalidated.

#### Historical references
Identify affected implementations, documents, experiments, commits, and related decisions.

#### Review conditions
Describe what evidence or circumstances could justify reconsidering the decision.

## 4. Initial decisions

The entries below record principles already expressed in the repository's project description and the initial architectural direction. They do not claim that all corresponding mechanisms have already been implemented.

### ADR-001 — Traceable and reproducible evolution

- **Date:** 2026-12-14
- **Status:** Accepted as a project principle
- **Category:** Architecture / Methodology
- **Origin:** EMERGE project principles

#### Context
EMERGE is intended to explore computational systems and methods whose evolution can be examined. Unrecorded changes make it difficult to understand the origin of improvements, reproduce results, or identify regressions.

#### Decision
Significant changes to the architecture, code, experiments, and agent tools must leave a comprehensible record of what changed, why it changed, and what evidence supports it.

#### Alternatives considered
- Allow undocumented changes: rejected because they weaken traceability and reproducibility.
- Record only the current implementation: rejected because it loses the reasoning and history behind previous versions.

#### Expected consequences
Improved review, reproducibility, collaboration, regression analysis, and continuity of project knowledge.

#### Evidence and validation
This principle is reflected in the repository README. Specific automated mechanisms remain to be designed and implemented.

#### Historical references
- `README.md`: project principles and repository approach.

#### Review conditions
Review when the project defines its version-control, experiment-tracking, and decision-recording mechanisms.

---

### ADR-002 — Separate hypotheses from verified results

- **Date:** 2026-12-14
- **Status:** Accepted as a project principle
- **Category:** Research / Methodology
- **Origin:** EMERGE project principles

#### Context
Research requires a clear distinction between promising ideas and conclusions supported by sufficient evidence.

#### Decision
Documentation must distinguish hypotheses, theoretical proposals, preliminary observations, experimental results, independently reproduced results, and validated conclusions. A claim must not be presented as established merely because it is plausible or generated by an AI system.

#### Alternatives considered
- Present preliminary results as conclusions: rejected because it obscures uncertainty.
- Avoid publishing unvalidated work entirely: rejected because preliminary work can be useful when its status and limitations are explicit.

#### Expected consequences
Greater scientific clarity and more reliable evaluation of research claims.

#### Evidence and validation
The repository README explicitly states that ideas, hypotheses, and results must be understood according to their research status.

#### Historical references
- `README.md`: epistemic transparency and project status.

#### Review conditions
Review as experiment templates and validation standards are developed.

---

### ADR-003 — Open collaboration without mandatory consensus

- **Date:** 2026-12-14
- **Status:** Accepted as a project principle
- **Category:** Autonomy / Methodology
- **Origin:** EMERGE project principles

#### Context
Different contributors and AI agents may produce distinct approaches, interpretations, and hypotheses. Requiring agreement before an idea can be explored would unnecessarily restrict investigation.

#### Decision
Contributors may propose, investigate, and defend competing approaches. Consensus is not required to submit or evaluate a proposal. Changes to shared project assets must nevertheless follow the applicable review, testing, and documentation requirements.

#### Alternatives considered
- Require consensus before exploration: rejected because it restricts independent investigation.
- Allow changes to shared assets without review: rejected because openness does not remove the need for accountability.

#### Expected consequences
More diverse exploration while retaining reviewable and documented changes.

#### Evidence and validation
The repository README invites open contributions and critical review. Detailed contribution and permission workflows remain to be implemented or refined.

#### Historical references
- `README.md`: collaboration and contribution guidance.

#### Review conditions
Review when contributor permissions, agent capabilities, and code-review workflows are formalized.

---

### ADR-004 — Controlled self-modification with historical preservation

- **Date:** 2026-12-14
- **Status:** Accepted as a design principle; implementation pending
- **Category:** Architecture / Autonomy / Evolution
- **Origin:** EMERGE architectural direction

#### Context
A central research objective of EMERGE is to investigate how agents can evaluate and improve their own functions. Uncontrolled self-modification could erase useful behavior, repeat known failures, introduce regressions, or make changes impossible to explain.

#### Decision
Agents may propose and develop modifications to their own functions, but every significant modification must preserve a reviewable record containing:

1. The previous function or an immutable reference to its exact version.
2. The previous function's documented behavior and relevant tests.
3. The reason for proposing the modification.
4. The identity of the proposing agent or process.
5. The proposed change and its expected improvement.
6. The evaluation criteria and test procedure.
7. The actual results after testing.
8. Identified regressions, limitations, and unresolved questions.
9. The version or commit that implements the change.
10. A feasible recovery or rollback path when applicable.

Previous implementations must not be silently overwritten or removed from the historical record. Failed modifications must remain documented as failed experiments, including what was learned from them.

A proposal is not automatically authorized for deployment. Proposal, review, testing, approval, deployment, and rollback are distinct operations whose permissions and safeguards must be defined by the architecture.

#### Alternatives considered
- Permit direct replacement without preserving the previous version: rejected because it destroys traceability and recovery options.
- Prohibit agents from proposing changes to their own functions: not adopted as a research direction because it would prevent investigation of controlled self-improvement.
- Allow unrestricted automatic deployment: rejected pending explicit safety, authorization, and verification mechanisms.

#### Expected consequences
Potential benefits include traceable self-improvement, reproducibility, regression detection, recovery, and cumulative learning from failed experiments. Costs include storage, version management, test maintenance, and additional review.

#### Evidence and validation
This is an architectural design principle, not a claim that autonomous self-modification is currently implemented. Its mechanisms require design, implementation, and testing.

#### Historical references
- `README.md`: verifiable AI system evolution and traceability.
- Future implementation records and source commits must be linked here as they become available.

#### Review conditions
Review after the Rust core and agent execution model have been inspected. The decision must be refined into concrete requirements for function versioning, permissions, verification, audit records, and rollback.

---

### ADR-005 — Continuous critical review of previous decisions

- **Date:** 2026-12-14
- **Status:** Accepted as a project principle
- **Category:** Research / Methodology
- **Origin:** EMERGE project principles

#### Context
Architectural and scientific decisions may become incomplete or incorrect when new evidence, methods, or constraints emerge.

#### Decision
Accepted decisions remain open to critical examination. New evidence may justify revising or superseding an earlier decision, but the original entry must remain intact and be linked to the newer record.

#### Alternatives considered
- Treat accepted decisions as permanent: rejected because it discourages correction.
- Rewrite old entries in place: rejected because it obscures the historical reasoning and timing.

#### Expected consequences
The project can correct its direction without losing the history needed to understand that evolution.

#### Evidence and validation
This rule is established by this decision-log policy and should be reinforced through repository review practices.

#### Historical references
- This document, Sections 1, 2, and 5.

#### Review conditions
Review when the project establishes formal decision-review and amendment procedures.

---

### ADR-006 — Review the Rust core before architectural integration

- **Date:** 2026-12-14
- **Status:** Proposed
- **Category:** Architecture
- **Origin:** EMERGE development plan

#### Context
The Rust core is intended to provide a computational foundation for EMERGE. Its actual capabilities and boundaries must be compared with the documented architectural goals before integration decisions are made.

#### Decision
Conduct a structured review of the existing Rust source before declaring the core integrated. The review should examine:

- Module organization and responsibilities.
- Data structures and public interfaces.
- Error handling and failure behavior.
- Memory ownership and resource management.
- Tests, formatting, and reproducibility.
- Dependencies and build configuration.
- Security and permission boundaries relevant to agent operations.
- Compatibility with the project's documented principles.

Findings must distinguish implemented behavior, incomplete behavior, proposed behavior, and unverified assumptions.

#### Alternatives considered
- Integrate without a source review: rejected because it risks confusing intended design with actual functionality.
- Redesign the core before inspecting it: deferred because review should establish what already works and what needs improvement.

#### Expected consequences
A grounded integration plan, reduced duplication, and clearer identification of missing or unsafe components.

#### Evidence and validation
Pending source review, compilation, formatting, and appropriate tests.

#### Historical references
- Rust core source repository and review findings to be linked when available.

#### Review conditions
Update this entry after the source audit and record the resulting integration decisions separately.

#### Dated clarification — 2026-12-14
The “Pending source review, compilation, formatting, and appropriate tests” statement above records the status when ADR-006 was written and is preserved as historical text. As documented in ADR-007, the compilation, formatting, and test validation items were completed locally on 2026-12-14. The review needed for an integration decision and the architectural findings above remain open; these local checks do not approve integration.

### ADR-007 — Declare Rust 1.87.0 as the experimental workspace MSRV

- **Date:** 2026-12-14
- **Status:** Accepted
- **Category:** Methodology / Architecture
- **Origin:** Rust workspace reproducibility review

#### Context
The experimental workspace used `u64::is_multiple_of`, which requires Rust 1.87.0 or later, but no minimum Rust version was declared. CI only selected the moving `stable` channel, so users could not determine the supported compiler floor.

#### Decision
Declare Rust 1.87.0 as the minimum supported Rust version for `rust-test-workspace`. Store the value in `[workspace.package]`, inherit it in all six crates, and validate both 1.87.0 and `stable` in GitHub Actions. This decision applies only to the experimental workspace and does not integrate it into the official core.

#### Alternatives considered
- Continue using only the moving `stable` toolchain: rejected because it does not communicate the compiler floor.
- Declare 1.87.0 without testing it: rejected because compatibility must be established by execution.

#### Expected consequences
Contributors can identify the supported compiler floor, and CI detects regressions on both the floor and current stable Rust. Maintaining the lower-version CI job adds build time.

#### Evidence and validation
**Local validation — Rust 1.87.0:** On 2026-12-14, each of the four workspace checks passed: `cargo +1.87.0 fmt --all -- --check`, `cargo +1.87.0 check --workspace --all-targets`, `cargo +1.87.0 test --workspace --all-targets` (18 tests passed), and `cargo +1.87.0 clippy --workspace --all-targets --all-features -- -D warnings`.

**Local validation — stable 1.100.1:** On 2026-12-14, the same four checks passed using the installed stable toolchain: `cargo +stable fmt --all -- --check`, `cargo +stable check --workspace --all-targets`, `cargo +stable test --workspace --all-targets` (18 tests passed), and `cargo +stable clippy --workspace --all-targets --all-features -- -D warnings`.

The workspace has no external crate dependencies.

**CI status — pending confirmation:** GitHub Actions is configured to run all four checks on Rust 1.87.0 and `stable`. Its first automatic execution of this new matrix has not yet been observed; no workflow was manually dispatched.

#### Historical references
- `rust-test-workspace/Cargo.toml`
- `.github/workflows/rust-test-workspace.yml`
- `rust-test-workspace/README.md`
- `docs/RUST_CORE_AUDIT.md`, which retains the earlier static audit and records subsequent validation separately.

#### Review conditions
Reconsider this MSRV if the workspace adopts an API or dependency requiring a newer compiler, or if supporting 1.87.0 becomes impractical. Any change should be validated and recorded before updating the declared version.

## 5. Historical integrity and amendments

The following rules apply to this decision log:

1. Do not silently delete an existing decision.
2. Do not rewrite an old decision to make it appear that a later conclusion was known earlier.
3. Mark superseded decisions as **Superseded** and link the replacing decision.
4. Record corrections transparently, including the date and reason.
5. Preserve failed experiments and negative results when they are relevant to the decision.
6. Reference Git commits, tags, tests, and experiment records whenever possible.
7. Identify the author or responsible agent when known.
8. Do not treat a Git commit alone as proof that a change is correct; verification requires appropriate evidence.

Corrections to factual errors may be made, but the correction should be visible and should not erase the original decision history.

## 6. Future mechanisms to investigate

The following are research and implementation objectives, not claims of existing functionality:

- Automated decision-record generation.
- Agent-generated architectural proposals.
- Immutable function-version history.
- Reproducible test environments for agent modifications.
- Independent verification before deployment.
- Permission separation between proposing, approving, and deploying changes.
- Rollback and recovery mechanisms.
- Detection of regressions and contradictory decisions.
- Links between decisions, source commits, experiments, and test results.
- Long-term preservation and portability of research records.

## 7. Guiding principle

> An evolving system must preserve the knowledge of what it was before becoming what it is now.

EMERGE should be able to question and improve its own architecture without losing the history that makes those improvements understandable and reviewable.

**Evolution without historical continuity is not cumulative improvement.**

---

*This document is itself subject to review. Future amendments should preserve the history and rationale of previous decisions.*
