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

## Target scope

`source_pipeline` accepts arbitrary bytes, converts them lossily to UTF-8, and
bounds input size at 16 KiB. It then exercises lexing; both parser modes when
lexing succeeds; and the public `validate_source` and `compile_source` paths.
Malformed input and ordinary diagnostics are expected. A panic, sanitizer
finding, hang, or unbounded resource behavior is a failure.
