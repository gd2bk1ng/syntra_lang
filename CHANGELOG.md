# Changelog

All notable changes to SyntraLang are recorded here. The project is pre-1.0; entries summarize repository milestones and do not imply a published release unless a release link is provided.

## Unreleased

### Language and compiler foundation
- Added explicit structural validation and ValidatedProgram proof-state.
- Added canonical source-to-verified and source-to-Cognitive-IR pipelines.
- Added a normalized semantic model derived from verified programs.
- Added provider-neutral Cognitive IR contracts for capabilities, execution mechanisms, resource budgets, and execution constraints.
- Integrated the R79 runtime invocation and capability authority foundation, keeping runtime ledger state separate from semantic verifier bookkeeping.

### Documentation and project presentation
- Reconciled README and developer documentation with the integrated implementation.
- Added getting-started guide, language reference, architecture, implementation status, roadmap, FAQ, and social media kit.
- Added version-controlled wiki-ready pages, security/support guidance, changelog, citation metadata, and contribution templates.
- Corrected CI branch targeting to canonical main.

### Verification
- The integrated branch remains unverified until the exact commit passes formatting, check, tests, and Clippy on the development rig or CI. No green status is claimed by this changelog entry.

## 0.1.0

Initial package version declared in Cargo metadata. This records the crate metadata version, not a claim that a formal release artifact has been published.
