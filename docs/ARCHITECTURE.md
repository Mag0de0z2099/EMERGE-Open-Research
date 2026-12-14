# EMERGE Core — Architecture

**Version:** 0.1-draft  
**Status:** Conceptual architecture; implementation mapping pending source review  
**Scope:** EMERGE Core and its supporting research components

---

## 1. Purpose

This document describes the intended logical architecture of EMERGE Core: the responsibilities of its major components, how information should move between them, and the constraints that make their work inspectable and verifiable.

This is an architectural guide, not a claim that every component or interface is already implemented. The exact mapping to Rust crates, modules, traits, and APIs must be confirmed against the current source code before implementation status is reported.

The architecture is intended to support modular development, independent verification, traceable knowledge, and carefully controlled system evolution.

## 2. Architectural principles

EMERGE Core should follow these principles:

1. **Separation of responsibilities:** generating a hypothesis, verifying it, storing it, and authorizing a system change are distinct activities.
2. **Explicit uncertainty:** new claims begin as unverified and acquire a stronger status only through documented evaluation.
3. **Independent verification:** a component should not be the sole authority for validating its own output.
4. **Traceable knowledge:** conclusions must retain links to their sources, assumptions, methods, and revision history.
5. **Reproducibility:** experiments should record the inputs, parameters, environment, and procedure needed to repeat them.
6. **Controlled evolution:** proposed modifications must be reviewed, tested, recorded, and reversible.
7. **Modularity:** components should communicate through explicit contracts rather than relying on hidden shared state.
8. **Failure visibility:** errors, incomplete work, and contradictory results must remain visible to the system and its reviewers.

## 3. Logical component model

The following components describe responsibilities at the logical level. They do not prescribe final Rust crate names.

### 3.1 Core coordinator

**Purpose:** coordinate work across the system and maintain the boundaries between components.

Responsibilities:

- receive and classify tasks;
- create or schedule research work;
- pass well-defined inputs to the appropriate components;
- collect results and their status;
- maintain task and execution context;
- prevent unverified output from being silently treated as established knowledge.

The coordinator should orchestrate work, not replace the independent reasoning or verification performed by specialized components.

### 3.2 Explorers

**Purpose:** generate candidate explanations, hypotheses, approaches, and experiments.

Responsibilities:

- explore a defined problem space;
- propose alternative hypotheses or solution paths;
- identify assumptions and expected observations;
- produce intermediate results with provenance;
- expose uncertainty and known limitations.

Explorers may use different strategies or implementations. Their outputs are proposals, not validated conclusions.

Where practical, multiple explorers should be able to investigate the same question independently so that their assumptions and results can be compared.

### 3.3 Verifier

**Purpose:** evaluate claims and results using criteria that are explicit and, where possible, independent of the process that generated them.

Responsibilities:

- check logical and mathematical consistency;
- evaluate evidence and source quality;
- execute or inspect validation procedures when available;
- compare results against stated criteria;
- identify counterexamples, errors, and missing information;
- return a structured evaluation with reasons.

A verifier must not mark a claim as validated merely because an explorer produced it or because multiple agents repeat the same unsupported statement.

Verification status should communicate the scope of the checks performed. It must not imply universal certainty.

### 3.4 Knowledge and memory

**Purpose:** preserve research information and its history so that future work can inspect and reuse it.

Responsibilities:

- store hypotheses, observations, results, and conclusions;
- preserve provenance and links to source material;
- record rejected, refuted, incomplete, and superseded claims;
- retain decisions, errors, and lessons learned;
- support retrieval without removing the context needed to interpret a record.

A knowledge record should distinguish the content of a claim from its current evaluation status. Updating a status must not erase the earlier record or the evidence that led to it.

Persistence format, indexing strategy, and retention policy remain implementation decisions to be specified and tested.

### 3.5 Abstraction

**Purpose:** identify reusable structures, relationships, and patterns across validated or appropriately qualified records.

Responsibilities:

- compare related findings;
- propose generalizations and reusable representations;
- identify similarities and meaningful differences;
- state the evidence and scope behind an abstraction;
- preserve links from an abstraction to the records from which it was derived.

An abstraction is a new claim and must itself be open to verification. A pattern observed in a limited set of experiments must not automatically be treated as a universal rule.

### 3.6 Autonomy and evolution control

**Purpose:** evaluate and manage proposals to change the system itself.

Responsibilities:

- identify possible improvements from documented evidence;
- formulate a change proposal;
- record the previous behavior and intended new behavior;
- request appropriate tests and independent review;
- check authorization before applying changes;
- preserve the ability to reject or reverse a change;
- record the outcome after implementation.

The ability to recommend a change is separate from permission to edit, approve, merge, or deploy it. These permissions must be enforced by the surrounding execution environment and repository workflow, not assumed from an agent's internal decision.

## 4. Information flow

A typical research cycle is:

1. The coordinator receives a question or task and defines its scope.
2. One or more explorers produce hypotheses, approaches, or candidate results.
3. The verifier evaluates the candidates against explicit criteria.
4. The knowledge component records the inputs, provenance, evaluations, and unresolved issues.
5. The abstraction component may identify patterns across relevant records.
6. The coordinator uses the resulting information to plan the next research step.
7. If a system change is proposed, the evolution-control process prepares a reviewable proposal.
8. Authorized reviewers evaluate the proposal; tests and approval occur before the change is accepted.
9. The resulting version, tests, and decision are recorded so that the change can be understood or reversed.

Conceptual flow:

```mermaid
flowchart TD
    Q[Question or task] --> C[Core coordinator]
    C --> E[Explorers]
    E --> V[Independent verifier]
    V --> K[Knowledge and memory]
    K --> A[Abstraction]
    A --> C
    V -->|Incomplete or rejected| K
    K -->|New questions| C
    C --> X[Evolution control]
    X --> R[Human or authorized review]
    R -->|Approved and tested| H[Versioned change]
    R -->|Rejected or needs revision| K
    H --> K
```

This diagram represents an intended workflow. It is not evidence that the complete flow is currently implemented.

## 5. Claim and result lifecycle

A claim should carry a status that reflects its actual evaluation.

Suggested initial statuses:

| Status | Meaning |
| --- | --- |
| Unverified | Recorded but not yet evaluated against defined verification criteria. |
| UnderReview | Evaluation is in progress or awaiting required evidence. |
| Validated | Passed the stated checks within a clearly defined scope. |
| Refuted | Available evidence or a valid counterexample contradicts the claim as stated. |
| Incomplete | Evidence or execution is insufficient to reach a conclusion. |
| Superseded | Replaced by a later record; retained for historical traceability. |

These statuses should not be collapsed into a simple true/false value. For example, failure to reproduce a result may indicate an incomplete procedure rather than proof that the original claim is false.

Every status transition should record:

- previous and new status;
- date or version;
- responsible component or reviewer, when known;
- reason for the transition;
- evidence and tests considered;
- unresolved limitations.

The exact Rust types and transition rules must be defined in the implementation and covered by tests.

## 6. Component contracts and data boundaries

Components should exchange explicit, structured records rather than unqualified text wherever practical.

A research result should eventually be able to represent:

- a stable record identifier;
- task or research question;
- claim or observation;
- origin component or contributor;
- source and provenance references;
- assumptions and parameters;
- evidence or attached result references;
- evaluation status;
- validation procedure and outcome;
- timestamps or version information;
- limitations and related records.

This is a conceptual field list, not a finalized Rust struct or serialization schema.

Interfaces should make invalid transitions difficult to perform. For example, an explorer's output should not be accepted as Validated without a corresponding verification record.

Shared mutable state should be minimized. Components should receive only the data and permissions required for their task.

## 7. Concurrency and determinism

Exploration may be parallelized when tasks are independent. Parallel execution should not make results impossible to interpret.

The implementation should consider:

- stable identifiers for tasks and results;
- explicit ownership of mutable resources;
- synchronization around shared state;
- deterministic ordering where ordering affects results;
- capture of random seeds and relevant runtime configuration;
- structured error propagation and cancellation;
- isolation of experiments that may affect external resources.

When exact determinism is not achievable, the system should record the factors that can cause variation and define acceptable comparison criteria.

Concurrency mechanisms and runtime guarantees must be documented from actual implementation, not inferred from architectural intent.

## 8. Errors, recovery, and reversibility

Errors should be represented as useful information, not silently converted into successful results.

A component failure should, where possible, preserve:

- the task that was running;
- the component and operation involved;
- relevant input and configuration references;
- error category and diagnostic information;
- whether the operation can be retried safely;
- whether partial results were produced.

Changes to code, models, configuration, or stored knowledge should have a recovery strategy appropriate to their impact.

A rollback should restore a known prior state without deleting the record that explains why the change was attempted and why it was reversed.

## 9. Security and authority boundaries

The architecture should distinguish at least these capabilities:

- read project information;
- propose a research or code change;
- edit a working copy;
- run tests or experiments;
- approve a change;
- merge or publish a change;
- deploy or perform external actions.

Possession of one capability must not imply possession of the others.

Use least-privilege access, protect credentials, and isolate potentially destructive experiments. The enforcement mechanism belongs to the execution environment, repository permissions, and operational tooling; a written policy alone is not a technical security boundary.

## 10. Implementation mapping and validation plan

Before treating this architecture as implemented, contributors should compare it with the actual Rust source.

The next implementation review should:

1. Inventory the existing crates, modules, public types, traits, and entry points.
2. Map each existing component to the logical responsibilities in Section 3.
3. Identify responsibilities that are combined, missing, or implemented differently.
4. Trace the actual data flow and error paths.
5. Inspect status types and all transitions into or out of Validated.
6. Identify persistence, concurrency, determinism, and permission mechanisms.
7. Add or identify tests for component contracts and invalid state transitions.
8. Record mismatches and proposed changes before modifying working code.

Do not rename crates, redesign interfaces, or restructure the code solely to make it match this document. The architecture and implementation should be reconciled through evidence and review.

## 11. Open questions

The following questions remain open until the source and requirements are examined:

- What are the exact responsibilities and boundaries of the current six Rust crates?
- Which component owns task scheduling and runtime lifecycle?
- What persistence model is appropriate for research records and decision history?
- How should provenance and experiment artifacts be represented?
- Which verification operations can run independently?
- How should permissions be enforced for self-modification proposals?
- What level of deterministic replay is practical for the target environment?
- Which interfaces should be stable, and which are still experimental?

These questions should be resolved incrementally and recorded as architectural decisions.

---

## Architecture commitment

EMERGE Core should make it possible to understand not only what a system concluded, but also how it reached that conclusion, what evidence it used, what remains uncertain, and how its own behavior changed over time.

**The architecture must support verification; it must never substitute for it.**

*Open knowledge. Verifiable evolution.*  
*Emerge — unfold.*
