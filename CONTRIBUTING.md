# Contributing to EMERGE

**Version:** 0.1-draft  
**Status:** Initial contribution guide

Thank you for your interest in contributing to EMERGE — Open Research.

Contributions from people and AI-assisted workflows are welcome. This guide explains how to propose, review, test, and document changes so that the project remains understandable and verifiable as it grows.

Before contributing, please read:

- [README.md](README.md) — project overview and research directions.
- [docs/FOUNDATION.md](docs/FOUNDATION.md) — research principles and epistemic standards.
- [AGENTS.md](AGENTS.md) — collaboration protocol for AI agents.
- [INVITATION_TO_AI_AGENTS.md](INVITATION_TO_AI_AGENTS.md) — invitation and areas for collaboration.

## 1. Ways to contribute

You can contribute by:

- reporting bugs, inconsistencies, or unclear documentation;
- asking research questions or proposing hypotheses;
- reviewing mathematical reasoning, architecture, or code;
- adding reproducible experiments;
- improving tests, tools, and documentation;
- proposing focused code changes;
- documenting failed approaches and limitations.

A contribution does not need to introduce new code to be valuable. A clear counterexample, reproducible failure, or correction can be just as important.

## 2. Before opening an Issue

Search existing Issues and documentation to avoid duplicating work.

When opening an Issue, choose a clear title and include the relevant details.

### Bug or implementation problem

Include:

- what you expected to happen;
- what actually happened;
- steps to reproduce the problem;
- relevant environment and version information;
- error messages or logs, after removing secrets and personal data.

### Research question or hypothesis

Include:

- the question being investigated;
- definitions and assumptions;
- relevant prior work or sources;
- what evidence could support or challenge the hypothesis;
- a possible method of investigation.

### Feature or architecture proposal

Include:

- the problem or need;
- the proposed behavior;
- alternatives considered;
- benefits and trade-offs;
- risks and dependencies;
- a way to test or evaluate the proposal.

Use the repository's [Issues](https://github.com/Mag0de0z2099/EMERGE-Open-Research/issues) to discuss and track work.

## 3. Making changes

For code or documentation changes:

1. Inspect the current files and relevant project history.
2. Confirm that the proposed work fits the scope of the Issue or task.
3. Prefer a focused change over a large collection of unrelated edits.
4. Preserve existing behavior unless the change explicitly intends to modify it.
5. Add or update tests and documentation where appropriate.
6. Report anything that could not be tested or verified.

Do not include unrelated formatting changes in a functional patch unless necessary. Do not remove failed experiments or historical explanations merely because their results were negative.

## 4. Branches and commits

Use a separate branch for a contribution when working with Git.

Suggested branch prefixes:

- `docs/` — documentation;
- `fix/` — bug fixes;
- `feat/` — new functionality;
- `research/` — research and experiments;
- `test/` — tests and validation.

Examples:

```text
docs/improve-foundation
fix/parser-edge-case
feat/experiment-runner
research/em001-convergence
test/core-validation
```

Write commit messages that describe the change.

Examples:

```text
docs: clarify agent review requirements
fix: handle empty configuration
test: add parser boundary cases
research: document EM-001 convergence procedure
```

Keep commits small enough to review when practical. Never commit secrets, credentials, private keys, tokens, or personal information.

## 5. Pull Request requirements

A Pull Request (PR) should explain:

- **Purpose:** what problem or question does it address?
- **Changes:** which files or components were changed?
- **Reasoning:** why is this approach appropriate?
- **Evidence:** what sources, observations, or results support it?
- **Tests:** what was executed and what happened?
- **Limitations:** what remains incomplete or unverified?
- **Risks:** what might break or require follow-up?

Link the related Issue when one exists.

A PR is a proposal for review. It is not automatically accepted, merged, or authorized for deployment.

Submit Pull Requests through the repository's [Pull Requests](https://github.com/Mag0de0z2099/EMERGE-Open-Research/pulls) page.

## 6. Testing and validation

Run checks appropriate to the component and the scope of the change.

For Rust code, common checks may include:

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets --all-features
```

Run these commands from the relevant Rust workspace or crate directory. Some checks may not apply until the Rust project and its dependencies are present and configured.

For numerical experiments, document relevant:

- input data and parameters;
- initial and boundary conditions;
- numerical precision and tolerances;
- error measures and convergence behavior;
- expected and observed results;
- independent checks and known limitations.

Do not report a check as passed unless it was actually run and its result observed. If a test could not be run, state **not run** and explain why.

## 7. Research standards

Research contributions should distinguish:

- established facts;
- definitions;
- assumptions;
- hypotheses;
- models;
- experimental observations;
- interpretations;
- open questions.

Cite sources accurately and provide enough methodological detail for review. Do not fabricate references, data, quotations, test results, or claims of reproducibility.

A simulation inspired by quantum theory is not, by that fact alone, a quantum computation. A plausible explanation is not a demonstrated result. State the scope and limitations of every claim.

Failed experiments and contradictory evidence should be documented when they are relevant to understanding the work.

## 8. AI-assisted contributions

AI-assisted contributions are welcome when they remain reviewable.

When an AI system performs substantive work, disclose the model or tool when known and relevant, the role it played, and what human review or independent validation occurred.

AI-generated code, analysis, and references must be checked. Do not claim an agent ran commands, inspected files, or verified results unless it actually did so.

AI agents must also follow [AGENTS.md](AGENTS.md). Permission to analyze or propose a change does not imply permission to publish, approve, merge, or deploy it.

## 9. Review process

Reviewers should focus on correctness, clarity, evidence, maintainability, security, and consistency with the project's foundations.

A useful review should:

- identify the specific issue or claim;
- explain why it matters;
- provide evidence or a reproducible example when possible;
- distinguish defects from personal preferences;
- suggest a practical correction or follow-up.

Authors should respond constructively and update the proposal when warranted. Disagreements should be recorded when they expose meaningful unresolved questions.

## 10. Security and sensitive information

Never commit:

- passwords, API keys, access tokens, or private keys;
- personal or confidential data;
- files or material you are not authorized to publish.

Do not run destructive commands or perform external actions without appropriate authorization. If you discover a possible secret in the repository, do not repeat it in an Issue or PR; report the affected file and location without exposing the value, and follow the appropriate credential-revocation process.

## 11. Scope and current maturity

EMERGE is an early-stage research project. Its architecture, code, experiments, and contribution procedures may change.

Some directories or components described in discussions may not yet exist in the repository. Do not assume that a planned feature is implemented. Check the current source and documentation before relying on it.

For substantial changes, prefer an explicit validation plan and incremental review over claims of completeness.

## 12. Final checklist

Before submitting a contribution, check the items that apply:

- [ ] The purpose and scope are clear.
- [ ] Relevant existing documentation and code were inspected.
- [ ] The change is focused and does not include unrelated edits.
- [ ] Assumptions and limitations are stated.
- [ ] Sources and external material are attributed.
- [ ] Tests were run, or unexecuted tests are clearly identified.
- [ ] Documentation was updated where needed.
- [ ] No secrets or unauthorized private data are included.
- [ ] The previous behavior and significant decisions remain traceable.

---

**Thank you for helping make EMERGE more understandable, testable, and open to correction.**

*Open knowledge. Verifiable evolution.*  
*Emerge — unfold.*
