# SyntraLang Front-End Fuzzing

This isolated `cargo-fuzz` package exercises the public lexer, fail-fast parser,
recovering parser, structural-validation pipeline, and canonical semantic
pipeline. It performs no filesystem, process, network, provider, or model effect.

The fuzz package is separate from the root library manifest. `libfuzzer-sys`
is a fuzz-only build dependency and is not added to SyntraLang's runtime or
normal development dependency graph.

## Requirements

- Rust nightly with `rust-src` installed.
- `cargo-fuzz`.
- A C++ toolchain for `libfuzzer-sys`.

## Build and run

Use `cargo +nightly` explicitly; cargo-fuzz passes unstable compiler instrumentation flags.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 \
  cargo +nightly fuzz build --fuzz-dir fuzz \
  --target-dir "$HOME/.cache/syntra-lang-fuzz-target" source_pipeline
```

Run from a copy of the tracked seed corpus so libFuzzer can add coverage inputs
without modifying the reviewed seed files:

```sh
corpus_dir="$(mktemp -d)"
cp -a fuzz/seeds/source_pipeline/. "$corpus_dir/"
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 \
  cargo +nightly fuzz run --fuzz-dir fuzz \
  --target-dir "$HOME/.cache/syntra-lang-fuzz-target" \
  source_pipeline "$corpus_dir" -- -max_total_time=60 -max_len=16384
```

The initial local AddressSanitizer smoke run on 2026-12-21 used four seed files
and a 30-second limit: **98,668 executions**, 1,962 new corpus units, peak RSS
407 MB, exit code 0, and no crash or sanitizer artifact. This was a bounded
smoke run against the initial harness on library base `43d2bb5`; it is not a
coverage-completion claim or proof of absence of defects.

Fuzz crashes are saved under `fuzz/artifacts/`. Generated corpus entries
should be reviewed and minimized before adding them to `fuzz/seeds/`. Keep
crash artifacts, coverage output, temporary corpora, and build products out of
Git. Use bounded runs on resource-constrained devices and record the exact
source revision, toolchain, seed corpus, duration, and result.

## Rebased local verification checkpoint — 2026-12-21

The harness was rebuilt and exercised in an isolated review worktree rebased
onto SyntraLang main at
8d8b06555b975482997047c2afbcf66dc136cd64.
The exact rebased fuzz-harness source head used for this run was
14bec3e (two PR-specific commits replayed on the current mainline).

- cargo +nightly fuzz build --fuzz-dir fuzz --target-dir <isolated-target> source_pipeline: PASS.
- A 15-second AddressSanitizer/libFuzzer seed-corpus smoke completed in 16
  seconds: 26,767 executions, 923 new corpus units, 400 MB peak RSS, no crash
  or sanitizer artifact. The four tracked seed files were copied to a
  temporary corpus; no tracked corpus file was changed.
- Local SyntraLang verification with Rust/Cargo 1.99.1: rustfmt check PASS,
  cargo check --all-targets PASS, cargo test --all-targets PASS
  (372 tests, zero failures), and Clippy with -D warnings PASS.
- The isolated fuzz lockfile RustSec audit and fuzz-manifest cargo-deny
  advisory, bans, license, and source checks PASS after the narrowly scoped
  libfuzzer-sys 0.4.13 NCSA exception was documented.

This is a bounded maintainer verification checkpoint, not sustained fuzz
coverage, independent security assurance, or proof that defects are absent.
The root library/runtime source and published dependency list were not changed
by this fuzz-assurance update.

## Target scope

`source_pipeline` accepts arbitrary bytes, converts them lossily to UTF-8, and
bounds input size at 16 KiB. It then exercises lexing; both parser modes when
lexing succeeds; and the public `validate_source` and `compile_source` paths.
Malformed input and ordinary diagnostics are expected. A panic, sanitizer
finding, hang, or unbounded resource behavior is a failure.

## Complementary deterministic lexer property tests — 2026-12-22

The integration suite tests/lexer_property_invariants.rs complements the
byte-oriented source_pipeline fuzzer with deterministic generated-input
properties and stable regression checks. It uses a fixed-seed, dependency-free
generator rather than introducing a third-party property-testing dependency.

- 1,024 bounded arbitrary Unicode/operator strings and 512 structured
  token/comment-fragment sources are generated on every test run.
- All five lexical-error variants are exercised explicitly.
- Successful tokenization checks UTF-8 boundary safety, source-bounded and
  monotonic spans, line/column provenance, exact source-slice contents and
  pointer identity for borrowed non-EOF lexemes, and exactly one final EOF.
- The collecting tokenize() API is compared with the streaming next_token()
  API for both successful inputs and the first lexical error.
- The property test contains three tests and completed as part of a full
  current-mainline run with 480 passing tests, no failures. Formatting and
  strict all-target Clippy also passed.

The generator is deterministic and bounded for reproducibility, but it does
not provide automatic shrinking. It is not a substitute for broader
parser/semantic/runtime state-machine properties or sustained fuzz campaigns.

## Complementary deterministic lexer property tests — 2026-12-22

The integration suite tests/lexer_property_invariants.rs complements the
byte-oriented source_pipeline fuzzer with deterministic generated-input
properties and stable regression checks. It uses a fixed-seed, dependency-free
generator rather than introducing a third-party property-testing dependency.

- 1,024 bounded arbitrary Unicode/operator strings and 512 structured
  token/comment-fragment sources are generated on every test run.
- All five lexical-error variants are exercised explicitly.
- Successful tokenization checks UTF-8 boundary safety, source-bounded and
  monotonic spans, line/column provenance, exact source-slice contents and
  pointer identity for borrowed non-EOF lexemes, and exactly one final EOF.
- The collecting tokenize() API is compared with the streaming next_token()
  API for both successful inputs and the first lexical error.
- The suite adds three tests and was included in a full local all-target run
  with 480 passing tests, no failures. Formatting and strict all-target
  Clippy also passed on that PR branch.

The lexer generator is deterministic and bounded for reproducibility, but it
does not provide automatic shrinking. It is not a substitute for broader
parser/semantic/runtime state-machine properties or sustained fuzz campaigns.


## Complementary deterministic parser-recovery properties — 2026-12-22

The integration suite tests/parser_recovery_property_invariants.rs complements
the byte-oriented source-pipeline fuzzer and lexer properties with bounded
parser recovery/state invariants. It uses a fixed-seed, dependency-free
generator; no property-testing or runtime dependency was added.

- 256 generated mixed declaration sequences place valid declarations before
  and after malformed declarations. Six malformed declaration patterns and
  Unicode/comment separators are exercised.
- Recovery must consume through EOF, produce one bounded diagnostic for each
  malformed declaration, preserve every valid declaration in source order,
  and produce a partial AST accepted by the public structural invariant
  validator.
- 512 additional generated valid programs must produce no recovery errors and
  exactly the same AST through strict parsing and recovering parsing.
- Diagnostic offsets must remain within the original UTF-8 source and both
  endpoints must be character boundaries; line/column must match source text.
- The suite adds two tests. The complete local suite on the PR #48 branch,
  stacked on the lexer-property branch, passed 482 tests with zero failures;
  formatting and strict all-target Clippy also passed.

## Complementary deterministic lexer property tests — 2026-12-22

The integration suite tests/lexer_property_invariants.rs complements the
byte-oriented source_pipeline fuzzer with deterministic generated-input
properties and stable regression checks. It uses a fixed-seed, dependency-free
generator rather than introducing a third-party property-testing dependency.

- 1,024 bounded arbitrary Unicode/operator strings and 512 structured
  token/comment-fragment sources are generated on every test run.
- All five lexical-error variants are exercised explicitly.
- Successful tokenization checks UTF-8 boundary safety, source-bounded and
  monotonic spans, line/column provenance, exact source-slice contents and
  pointer identity for borrowed non-EOF lexemes, and exactly one final EOF.
- The collecting tokenize() API is compared with the streaming next_token()
  API for both successful inputs and the first lexical error.
- This suite adds three tests and was included in the full local all-target
  run for PR #47 (480 passed, zero failed). Its exact-head hosted checks passed
  before the contribution was merged.

The lexer generator is deterministic and bounded for reproducibility, but it
does not provide automatic shrinking. It is not a substitute for broader
parser/semantic/runtime state-machine properties or sustained fuzz campaigns.


## Complementary deterministic parser-recovery properties — 2026-12-22

The integration suite tests/parser_recovery_property_invariants.rs complements
the byte-oriented source-pipeline fuzzer and lexer properties with bounded
parser recovery/state invariants. It uses a fixed-seed, dependency-free
generator; no property-testing or runtime dependency was added.

- 256 generated mixed declaration sequences place valid declarations before
  and after malformed declarations. Six malformed declaration patterns and
  Unicode/comment separators are exercised.
- Recovery must consume through EOF, produce one bounded diagnostic for each
  malformed declaration, preserve every valid declaration in source order,
  and produce a partial AST accepted by the public structural invariant
  validator.
- 512 additional generated valid programs must produce no recovery errors and
  exactly the same AST through strict parsing and recovering parsing.
- Diagnostic offsets must remain within the original UTF-8 source and both
  endpoints must be character boundaries; line/column must match source text.
- The suite adds two tests. The full local suite on the PR #48 branch, stacked
  on the lexer-property branch, passed 482 tests with zero failures;
  formatting and strict all-target Clippy also passed.

These deterministic generators are bounded and reproducible but do not shrink
failing inputs automatically. They test parser recovery properties, not all
parser grammar or semantic state-space combinations. Broader state-machine
properties and sustained fuzz campaigns remain open.


## Adversarial parser-recovery brace-boundary properties — 2026-12-23

The integration suite tests/parser_recovery_brace_boundary_properties.rs
adds deterministic recovery-boundary regressions beyond the generated balanced
declaration corpus. It is dependency-free and does not change the fuzz target
or runtime dependency graph.

- Thirty-two cases build progressively nested block-expression failures (one
  through 32 nested blocks) and require recovery to consume the failed outer
  declaration without leaking a closing brace or swallowing the following
  valid declaration.
- An unterminated failed block contains text that resembles a nested function
  declaration; recovery must consume it as part of the failed block rather than
  promote it to a top-level declaration.
- Stray top-level closing braces and separators must each make progress while
  valid declarations on either side remain parseable.
- All three focused tests passed. The complete local all-target suite then
  passed **485 tests across 46 test binaries**, with zero failures. Rustfmt
  check, strict all-target Clippy (-D warnings), and git diff --check also
  passed on the final formatted worktree.
- The tests check EOF consumption, expected diagnostics/declaration
  preservation, whole-source program spans, and the public structural AST
  validator where applicable.

These are targeted deterministic regressions, not a proof of parser totality
or a substitute for sustained fuzzing and broader grammar/semantic state-space
coverage.


## Deterministic epistemic scope/transition state model — 2026-12-23

The integration test tests/epistemic_state_machine_properties.rs adds
generated model-based assurance for EpistemicEnvironment. This is a
deterministic operation-trace test, not a replacement for the byte-oriented
fuzz target and not an additional dependency.

- Eight fixed seeds each execute 1,000 generated operations.
- Operations include nested scope entry/exit, root-scope exit attempts,
  declarations and same-scope duplicates, inherited-name contract overlays,
  contract replacement, empty/duplicate allow-lists, and successful/rejected
  transitions across all six epistemic states.
- An independent reference model predicts each operation's result. After every
  operation, all visible names are checked for presence, binding state,
  EpistemicType state synchronization, contract contents, type name, and
  source span. Remaining scopes are explicitly unwound and compared too.
- The targeted test passed. Final local gates on the full branch: **486 tests
  passed across 47 test binaries, zero failures**; cargo fmt --all -- --check,
  strict all-target Clippy (-D warnings), and git diff --check passed.

The model verifies the public environment's scope/contract transition behavior;
it does not establish completeness or soundness of all source-level semantic
verifier rules, nor does it establish host authorization or execution safety.


## Current-mainline bounded smoke checkpoint — 2026-12-22

The current main source revision 0cab8c80ebbee5ca1cea075e5a7b52f2a9e0b9ab
was exercised with the existing source_pipeline target and four tracked
seed files. The run used Rust 1.102.0-nightly (995a63205, 2026-12-14),
cargo-fuzz 0.13.2, offline dependency resolution, one Cargo build job, and
an AddressSanitizer-instrumented target.

- The existing isolated fuzz build cache was reused; the current library and
  fuzz target were rebuilt against the exact main worktree.
- The four tracked seeds were copied to a temporary corpus directory; the
  fuzzer added inputs only to that copy.
- Run bounds: 10 seconds, 16 KiB maximum input, 512 MiB RSS limit, and
  2-second per-input timeout.
- Result: **27,288 executions in 11 seconds**, process exit code 0, with no
  crash or sanitizer finding.
- The temporary corpus was removed after the run. Tracked seed files were not
  changed and no crash artifacts were produced.

This is a short, bounded current-mainline smoke test only. It is not a
sustained fuzz campaign, coverage-completion claim, or proof that defects are
absent. Longer campaigns and broader property-based coverage remain open.


## Current-mainline 30-second bounded fuzz checkpoint — 2026-12-22

The same exact main source revision, 0cab8c80ebbee5ca1cea075e5a7b52f2a9e0b9ab,
was exercised again with the source_pipeline target and the four tracked
seed files. This second run used Rust 1.102.0-nightly
(995a63205, 2026-12-14), cargo-fuzz 0.13.2, offline dependency resolution,
one Cargo build job, and the AddressSanitizer-instrumented target.

- Run bounds: 30 seconds, deterministic libFuzzer seed 20261222, 16 KiB
  maximum input, 512 MiB RSS limit, and 2-second per-input timeout.
- Result: **62,179 executions in 32.58 seconds**; final libFuzzer coverage
  counter value 2,189, feature count 6,182, and peak RSS 274 MiB. The process
  exited with code 0; no crash or sanitizer finding was reported.
- The four tracked seeds were copied to a temporary corpus. The fuzzer's
  generated corpus entries were confined to that temporary directory, which
  was removed after the run. Tracked seed files were unchanged and no crash
  artifacts were produced.

This remains a bounded 30-second maintainer smoke test on one target and one
source revision. The counter/feature values are libFuzzer instrumentation
metrics, not percentages of project-wide line or branch coverage. This does
not close sustained fuzzing or broader property-based testing, and is not
independent assurance or proof that defects are absent.
