# Changelog

All notable changes to SyntraLang are recorded here. The project is pre-1.0; entries summarize repository milestones and do not imply a published release unless a release link is provided.

## Unreleased

### Language and compiler foundation
- Added explicit structural validation and ValidatedProgram proof-state.
- Added canonical source-to-verified and source-to-Cognitive-IR pipelines.
- Added a normalized semantic model derived from verified programs.
- Added provider-neutral Cognitive IR contracts for capabilities, execution mechanisms, resource budgets, and execution constraints.
- Integrated the R79 runtime invocation and capability authority foundation, keeping runtime ledger state separate from semantic verifier bookkeeping.

### Runtime audit hardening
- R-A29 added consumed-transfer ancestor lifecycle checks for retained-state audit validation.
- R-A30 refined the rule to accept legitimate historical `CapabilityConsumed` events after ancestor transfers become `Consumed`, while continuing to reject `Returned` and `Abandoned` ancestry.
- Targeted R-A30 runtime tests (73 runtime tests total) and Clippy with warnings denied passed on the maintainer's local feature-branch checkpoint; a full all-target run and CI result are not claimed for this checkpoint.

### Documentation and project presentation
- Reconciled README and developer documentation with the integrated implementation.
- Added getting-started guide, language reference, architecture, implementation status, roadmap, FAQ, and social media kit.
- Added version-controlled wiki-ready pages, security/support guidance, changelog, citation metadata, and contribution templates.
- Corrected CI branch targeting to canonical main.

### Verification
- GitHub Actions run #347 passed formatting, cargo check, all tests (200 passed), and Clippy on source checkpoint f47e1d32567e12e04905628bdd41ec90b883b6c0. Run #349 repeated the full gate successfully on PR head 6469f63a7164e073ff56f1e90e550e47d9c8747f.
- Maintainer development-rig verification and independent runtime security review remain outstanding.

## 0.1.0

Initial package version declared in Cargo metadata. This records the crate metadata version, not a claim that a formal release artifact has been published.
