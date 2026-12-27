# Contributor conformance test guide

This guide describes the evidence expected when changing Hertz grammar, semantics, diagnostics, MIR, code generation or tooling.

## Baseline checks

Run from the compiler workspace:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
python3 scripts/validate_task_inventory.py
python3 scripts/validate_changelog.py
```

## Test layers

| Layer | Required evidence |
|---|---|
| Parser | Valid and invalid Python-syntax fixtures; source locations for malformed input |
| Semantic checker | Positive and negative cases for each implemented construct; unsupported constructs must fail explicitly |
| Diagnostics | Stable code/severity/message, source range and rendering/JSON tests |
| MIR | Valid IR acceptance plus malformed types, values, blocks, targets and signatures rejection |
| Code generation | Object emission tests for supported typed IR only; unsupported instructions must return errors |
| Linker | Missing input/tool/system-file errors and native executable smoke tests on the target |
| CLI | Exit codes, stdout/stderr behavior, JSON/text diagnostics and no-Python execution checks |
| Website/editor | Build/type/lint checks plus artifact or extension-host validation where available |

## Python syntax invariant

All Hertz source fixtures and examples must use Python grammar forms. Do not introduce `fn`, `let`, brace-delimited blocks or another proprietary declaration syntax. Rust syntax is permitted only in compiler implementation files and code examples explicitly labelled Rust.

## Negative testing

For each newly supported construct, include at least one nearby unsupported or invalid case. Tests must prove that invalid input is rejected and is not silently dropped, dynamically executed, or sent to CPython.

## Reporting evidence

A task may be marked complete only when the implementation is present on the intended branch and the relevant checks pass. Record exact commands and any target-specific limitations in the pull request and `task.md`. A Linux cross-check does not replace a Windows or macOS native run.
