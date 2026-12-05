# Repository Governance

**Status:** SYS-009 controls remain verified. SYS-010 supply-chain controls are IN PROGRESS on `sys-010-supply-chain-and-product-architecture`; verify the exact branch head before closure.
**Baseline:** `main` at `ee247966796f33a3887111e06f15b1c703328d6c` (SYS-009 merge).
**Scope:** CI coverage, branch protection, integration hygiene, formatting policy, MSRV, lockfile handling, dependencies, and licensing.

This document records repository process. It does not grant runtime authority, establish code correctness, or replace source-level review.

## Continuous integration

The GitHub Actions workflow at `.github/workflows/ci.yml` runs on every branch push and on pull requests targeting `main`.

The verification job runs:
1. File-scoped rustfmt checks for every changed Rust file in the complete pull-request diff, or across the complete pushed commit range.
2. `cargo check --all-targets`.
3. `cargo test --all-targets`.
4. `cargo clippy --all-targets --all-features -- -D warnings`.

The workflow tests Rust 1.95.0 (the declared MSRV) and stable, uses two Cargo build jobs, and applies a 30-minute job timeout. For pull requests, formatting is evaluated against the base SHA and PR head SHA. For branch pushes, it evaluates the pushed before/after range; a newly created branch is compared with the merge base against `origin/main`.

### Formatting policy and existing debt

The repository has inherited formatting differences in older Rust files, notably in the runtime module. A full-repository `cargo fmt --all -- --check` is therefore not currently a clean gate without a separate formatting-only sweep.

The CI formatting step checks all changed Rust files in a PR, not merely files changed by its final commit. On push events it checks the complete event range, not only `HEAD`. Module traversal is disabled for each file-scoped rustfmt invocation to avoid formatting unrelated child modules.

This is an incremental gate, not proof that every historical Rust file is formatted. A separate, reviewable formatting-only cleanup should eventually remove the legacy debt and restore a full-repository formatting gate. Do not combine that cleanup with runtime or semantic changes.

## Default-branch protection

The repository owner created and the connected GitHub readback verified the active repository ruleset on 2026-12-04:

- **Ruleset:** `Protect main` (ID `28747414`).
- **Enforcement:** Active; target is the default branch, `main`.
- Require pull requests before merging.
- Require both status checks:
  - `SyntraLang CI / Format, check, test, clippy (1.95.0)`
  - `SyntraLang CI / Format, check, test, clippy (stable)`
- Require branches to be up to date before merging (strict status-check policy).
- Block force pushes and branch deletion.
- Require conversation resolution before merging.
- Required approving reviews: zero, appropriate to the current single-maintainer project.
- No bypass actors are configured; the readback reported `current_user_can_bypass: never`.

The legacy branch-protection endpoint is separate from repository rulesets; the active ruleset is the enforcement configuration verified for `main`. Do not infer that the legacy `protected` boolean alone represents ruleset state.

## Branch and pull-request lifecycle

- `main` is the integration/default branch; do not push implementation work directly to it.
- Each audit or feature uses a focused branch based on the latest verified checkpoint.
- Preserve verified audit branches as historical checkpoints. Do not rewrite or delete them as part of PR cleanup.
- Older draft PRs #5–#8 were closed as superseded after PR #9 was opened; their branch refs remain present.
- PR #9 was merged into `main` on 2026-12-04 as merge commit `ee247966796f33a3887111e06f15b1c703328d6c`; it is historical, not an open candidate.
- Never merge a large consolidation PR without checking its exact head, complete file diff, CI, public API compatibility, documentation, and unresolved review threads.

## Formatting and local verification

For local work, prefer file-scoped rustfmt on files intentionally changed. For module declaration files, use `--config skip_children=true` to avoid formatting unrelated child modules. Do not use broad formatting as a side effect of another task.

The full required local verification set remains:
```bash
CARGO_BUILD_JOBS=2 cargo check --all-targets
CARGO_BUILD_JOBS=2 cargo test --all-targets
CARGO_BUILD_JOBS=2 cargo clippy --all-targets --all-features -- -D warnings
git diff --check
```

Record exact commit SHA, toolchain, platform, command, and output. A successful command is evidence only for the exact source state it tested.

## Rust version and dependency policy

- `Cargo.toml` uses Rust edition 2024 and declares `rust-version = "1.95"`.
- A Rust 1.85.0 probe passed formatting, check, and tests but Clippy rejected APIs whose stabilization requires Rust 1.87 and Rust 1.95. The highest required stabilization is `AtomicU64::try_update` in `src/provenance.rs`, stabilized in Rust 1.95.
- GitHub Actions run #471 passed the complete Rust 1.95.0 + stable matrix on PR head `0dd634191ae4a4f8057c755bd26b96dccbbeaa55`, including complete-range formatting, all-target check, tests, and Clippy with warnings denied.
- Keep dependencies minimal and provider-neutral. New dependencies require a concrete need, maintenance/security review, license compatibility review, and offline/local suitability consideration.
- Do not add provider SDKs, mandatory paid APIs, telemetry collection, or model-specific runtime dependencies to SyntraLang.

## Lockfile policy

SyntraLang is currently a library crate with no committed application binary target. Do not commit `Cargo.lock` for the library package; downstream applications own their lockfiles. A locally generated lockfile may be retained for repeatable maintainer testing but remains untracked. If the repository later adds a shipped binary or workspace application, revisit this policy explicitly.

The maintainer's existing untracked `Cargo.lock` is preserved and must not be staged or deleted by this governance change.

## Supply-chain controls (SYS-010)

- Third-party GitHub Actions are pinned to full commit SHAs; upstream version/tag comments are kept beside each pin. Dependabot updates both Cargo and GitHub Actions weekly, and updates must pass normal gates.
- The dedicated supply-chain workflow runs RustSec `cargo audit` and `cargo deny` advisory/license/source checks on pull requests, main pushes, weekly schedule, and manual dispatch. It creates an ephemeral lockfile for this library audit; it does not commit or upload that file.
- `deny.toml` starts with no advisory exceptions, restricts dependency sources to crates.io, and allows an explicit license set. New license exceptions require maintainer review and documentation.
- `.github/CODEOWNERS` records the current maintainer for sensitive paths. It does not itself enforce review. Required code-owner approval is intentionally not enabled while the repository has a single maintainer; revisit when independent reviewers are available.
- The SBOM is a release deliverable, not an attestation. Generate and retain it with the exact first supported CLI/release artifact; no supported binary release currently exists.
- No workflow currently needs write permissions or secrets; workflow token permissions remain read-only.

## Licensing and contributions

- `Cargo.toml` declares `MIT OR Apache-2.0`.
- `LICENSE-MIT.txt` and `LICENSE-APACHE.txt` are present in the repository.
- Keep both license texts in source distributions and releases.
- Contributions are reviewed under the repository's declared dual-license model and the applicable license contribution terms. Do not introduce a CLA or DCO requirement without a separate maintainer decision.

## Remaining owner actions

1. Verify the SYS-010 branch's exact-head CI and supply-chain workflow results before merging.
2. Review the generated SBOM process when the first supported CLI/release artifact is defined.
3. Revisit required code-owner approval when the project has independent maintainers/reviewers.
4. Keep the Rust 1.95.0 MSRV lane green and update it only through a deliberate compatibility decision.
5. Track legacy full-repository formatting cleanup as a separate change.
