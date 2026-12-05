# Contributing to SyntraLang

Thank you for helping improve SyntraLang. This is a pre-alpha language and compiler-foundation project. Careful review of contracts, edge cases, and documentation is especially valuable.

## Before starting

Read the [README](README.md), [Architecture](docs/ARCHITECTURE.md), and [Implementation Status](docs/IMPLEMENTATION_STATUS.md). Search existing issues and pull requests. Discuss substantial language or architecture changes before implementation.

## Development workflow

- Base new work on the current main branch.
- Use a focused branch for each coherent change.
- Inspect the current implementation and latest verified checkpoint before editing.
- Preserve working behavior; avoid unrelated refactors and broad formatting changes.
- Do not rewrite shared history or force-push without explicit coordination.
- Include positive, negative, boundary, and adversarial tests as appropriate.
- Update documentation whenever behavior, syntax, public API, or project status changes.
- Distinguish committed code from compiled, tested, and verified code.

## Required checks

Run file-scoped formatting checks for every Rust file changed by your commit. For example:

~~~bash
rustfmt --edition 2024 --config skip_children=true --check src/path/to/changed_file.rs
~~~

For module declaration files, keep `skip_children=true` so formatting does not cascade into unrelated modules. CI checks all Rust files changed across the complete pull-request diff, or across the complete pushed commit range, and runs the build/test/lint gates on every branch push and on pull requests targeting `main`.

Then run:

~~~bash
CARGO_BUILD_JOBS=2 cargo check --all-targets
CARGO_BUILD_JOBS=2 cargo test --all-targets
CARGO_BUILD_JOBS=2 cargo clippy --all-targets --all-features -- -D warnings
git diff --check
~~~

A full-repository `cargo fmt --all -- --check` is not currently a clean baseline because of inherited formatting differences. Do not run broad formatting as part of an unrelated change. A dedicated formatting-only cleanup will restore the full-repository gate once reviewed.

Report the exact commands, Rust version, operating system, commit SHA, and relevant output. Never claim a check passed unless it was actually run against that commit.

## Testing expectations

- Lexer changes: valid/invalid fixtures, malformed numbers/strings, exact spans, Unicode cases.
- Parser changes: grammar conformance, malformed input, recovery progress, nesting, and source-span coverage.
- Validation/verifier changes: positive and negative semantic fixtures, invariant preservation, diagnostic stability.
- Runtime authority changes: foreign identities, invalid transitions, failed-preflight atomicity, transfer ancestry, descendant-first termination, irreversible consumption, and adversarial state-machine tests.
- Public API changes: integration tests and updated examples.

## Product interfaces and adoption quality

Developer integration is a first-class quality concern. Keep examples minimal and reproducible; document exact supported APIs; preserve provider and host neutrality; make errors and trust boundaries explicit; and avoid introducing hidden network calls, paid APIs, or unnecessary dependencies. Contributions to adapters or examples must distinguish model output, language verification, policy evaluation, trusted-host enforcement, and observed outcomes. Benchmark claims require reproducible methodology and exact commit/environment details.

SyntraLang must remain independently useful. Do not add a dependency on Syntra Kernel or Syntra OS to make an example or integration work. See [Commercial and Ecosystem Strategy](docs/COMMERCIAL_STRATEGY.md).

## Product interfaces

The Rust library is the canonical implementation. Python bindings must reuse the Rust core rather than reimplement syntax or verification. A future CLI must be an explicit binary target and a consumer of the library; the example under examples/ is not a shipped executable. See docs/PRODUCT_AND_INTEGRATION_STRATEGY.md.

## Dependency and supply-chain review

- Keep direct dependencies minimal and provider-neutral.
- Every new dependency needs a concrete need, license and maintenance review, RustSec advisory review, source/provenance review, and offline/local suitability assessment.
- Cargo and GitHub Actions updates arrive through Dependabot and must pass normal CI and supply-chain checks.
- Pin GitHub Actions to full commit SHAs. Update pins deliberately and retain the upstream release/tag comment.
- Do not add advisory exceptions without a narrow rationale, an expiry/review date, and maintainer approval.
- Do not commit the library's local Cargo.lock. A supported CLI/workspace must define and commit its application lockfile before release.
- Do not describe an SBOM as provenance attestation; retain it with the exact artifact it inventories.

## Architecture and security rules

- Keep lexer, parser, structural validation, semantic verification, and runtime execution responsibilities separate.
- The semantic verifier's capability bookkeeping is not the runtime authority ledger.
- Source-level governance or approval labels must never grant authority.
- Keep runtime identity and capability minting behind explicit trusted engine boundaries.
- Do not expose host effects or execute untrusted source without a separately reviewed runtime enforcement boundary.
- Keep provider SDKs, inference engines, persistent memory, adaptive planning, and hardware telemetry in Syntra Kernel/SMAL, not the SyntraLang crate.
- Preserve model-provider freedom and local/offline operation as architectural requirements.

## Documentation

Update the language reference, architecture, implementation status, roadmap, and changelog when relevant. Examples must be accepted by the current parser and public API. Mark planned features as planned. Do not advertise aspiration as implementation.

## Pull request checklist

- [ ] The change has one clear purpose and limited scope.
- [ ] Existing implementation and contracts were inspected first.
- [ ] Invariants and trust boundaries are documented.
- [ ] Positive, negative, and adversarial tests were added or updated.
- [ ] All required checks were run and results recorded.
- [ ] Public docs and examples match the implementation.
- [ ] No secrets, credentials, or private data are included.
- [ ] Security/privacy/supply-chain review is complete where applicable.
- [ ] New dependencies and workflow actions have reviewed provenance and policy coverage.
- [ ] Compatibility and migration impact are described.

## Questions

For design discussions and feature proposals, open an issue before undertaking a large implementation. See [Support](SUPPORT.md) and [Security](SECURITY.md).
