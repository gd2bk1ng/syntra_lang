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
