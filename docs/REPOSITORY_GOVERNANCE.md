# Repository Governance

**Status:** IN PROGRESS — governance repair staged on `sys-009-repository-governance`.
**Baseline:** `sys-008-runtime-retention` at `10cc7bef726e4d943012a5f339997dd835aa2288`.
**Scope:** CI coverage, branch protection, integration hygiene, formatting policy, MSRV, lockfile handling, dependencies, and licensing.

This document records repository process. It does not grant runtime authority, establish code correctness, or replace source-level review.

## Continuous integration

The GitHub Actions workflow at `.github/workflows/ci.yml` runs on every branch push and on pull requests targeting `main`.

The verification job runs:
1. Rust formatting checks for Rust files changed by the pushed commit.
2. `cargo check --all-targets`.
3. `cargo test --all-targets`.
4. `cargo clippy --all-targets --all-features -- -D warnings`.

The workflow uses two Cargo build jobs to keep resource use predictable.

### Formatting policy and existing debt

The repository has inherited formatting differences in older Rust files, notably in the runtime module. A full-repository `cargo fmt --all -- --check` has therefore not been a reliable gate for the current verified branch without an unrelated formatting-only sweep.

CI checks Rust files introduced or modified by each pushed commit using file-scoped rustfmt with child-module traversal disabled. Since every branch push triggers CI, new commits receive the format check without forcing unrelated legacy files into the change.

This is an incremental gate, not proof that every historical Rust file is formatted. A separate, reviewable formatting-only cleanup should eventually remove the legacy debt and restore a full-repository formatting gate. Do not combine that cleanup with runtime or semantic changes.

## Default-branch protection

Live GitHub metadata was checked on 2026-12-04:
- `main` reports `protected: false`.
- No repository rulesets are configured.
- The available connected GitHub operations in this workflow are read-only for branch protection/rulesets; no protection change has been applied.

Recommended `main` protection:
- Require pull requests before merging.
- Require both `SyntraLang CI / Format, check, test, clippy (1.95.0)` and `SyntraLang CI / Format, check, test, clippy (stable)` status checks.
- Require the branch to be up to date before merging.
- Block force pushes and branch deletion.
- Apply rules to administrators as well.
- Do not require an approval count while this is a single-maintainer project; self-approval is not a meaningful safeguard. Use an independent reviewer when one is available.
- Do not allow bypass for routine work. Emergency bypass, if ever needed, must be documented in the PR or incident record.

**BLOCKED:** a repository owner must apply and verify these settings in GitHub Settings → Branches (or Rulesets). This connected session cannot write branch-protection settings. Until then, `main` remains unprotected.

## Branch and pull-request lifecycle

- `main` is the integration/default branch; do not push implementation work directly to it.
- Each audit or feature uses a focused branch based on the latest verified checkpoint.
- Preserve verified audit branches as historical checkpoints. Do not rewrite or delete them as part of PR cleanup.
- Open one current integration PR from the latest consolidated branch when it is ready for review and CI.
- Older draft PRs must be closed as superseded only after the replacement branch/PR is available and their branch refs are confirmed preserved.
- On 2026-12-04, PRs #5–#8 were closed as superseded after draft PR #9 was opened. Their branch refs remain present; no branch was deleted or rewritten.
- Current consolidation candidate: [PR #9](https://github.com/gd2bk1ng/syntra_lang/pull/9), draft against `main`. CI run #391 passed both Rust 1.95.0 and stable lanes on head `d7e20d112c9fec62483e4f7d1bb37dfecfde999d`.
- Never merge a large consolidation PR solely because it is mergeable. Review the changed-file set, CI, public API compatibility, and docs first.

## Formatting and local verification

For local work, prefer file-scoped rustfmt on files intentionally changed. For module declaration files, use `--config skip_children=true` to avoid formatting unrelated child modules. Do not use broad formatting as a side effect of another task.

The full required verification set remains:
```bash
CARGO_BUILD_JOBS=2 cargo check --all-targets
CARGO_BUILD_JOBS=2 cargo test --all-targets
CARGO_BUILD_JOBS=2 cargo clippy --all-targets --all-features -- -D warnings
git diff --check
```

Record exact commit SHA, toolchain, platform, command, and output. A successful command is evidence only for the exact source state it tested.

## Rust version and dependency policy

- `Cargo.toml` uses Rust edition 2024 and now declares `rust-version = "1.95"`.
- A Rust 1.85.0 probe passed formatting, check, and tests but Clippy correctly rejected APIs whose stabilization requires Rust 1.87 and Rust 1.95. The highest required stabilization is `AtomicU64::try_update` in `src/provenance.rs`, stabilized in Rust 1.95.
`Cargo.toml` declares `rust-version = "1.95"`. GitHub Actions run #391 passed all four gates on Rust 1.95.0 and stable at head `d7e20d112c9fec62483e4f7d1bb37dfecfde999d`; the declared MSRV is verified for this checkpoint.
- CI tests both Rust 1.95.0 and stable on every branch push and pull request to `main`. Keep both matrix contexts required for `main` protection.
- Keep dependencies minimal and provider-neutral. New dependencies require a concrete need, maintenance/security review, license compatibility review, and offline/local suitability consideration.
- Do not add provider SDKs, mandatory paid APIs, telemetry collection, or model-specific runtime dependencies to SyntraLang.

## Lockfile policy

SyntraLang is currently a library crate with no committed application binary target. Do not commit `Cargo.lock` for the library package; downstream applications own their lockfiles. A locally generated lockfile may be retained for repeatable maintainer testing but remains untracked. If the repository later adds a shipped binary or workspace application, revisit this policy explicitly.

The maintainer's existing untracked `Cargo.lock` is preserved and must not be staged or deleted by this governance change.

## Licensing and contributions

- `Cargo.toml` declares `MIT OR Apache-2.0`.
- `LICENSE-MIT.txt` and `LICENSE-APACHE.txt` are present in the repository.
- Keep both license texts in source distributions and releases.
- Contributions are reviewed under the repository's declared dual-license model and the applicable license contribution terms. Do not introduce a CLA or DCO requirement without a separate maintainer decision.

## Remaining owner actions

1. Apply and verify the recommended `main` branch protection.
2. Review the new CI run on the governance branch and its integration PR.
3. Keep the Rust 1.95.0 MSRV matrix lane green and update it only through a deliberate compatibility decision.
4. Track the legacy full-repository formatting cleanup as a separate change.
