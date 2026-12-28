# Contributing to Hertz

Hertz is an experimental native compiler project. Contributions must preserve the project constraint: **Hertz source uses Python-compatible syntax**. Do not add custom `fn`, `let`, brace-delimited blocks, `struct`, `trait` or `impl` source syntax, and do not add CPython or C-source fallbacks.

## Before contributing

1. Read `README.md`, `task.md`, `ROADMAP.md` and the relevant documents under `docs/`.
2. Check open issues and RFCs to avoid duplicating work or implementing an unreviewed language change.
3. For grammar, type-system, runtime ABI, package format or standard-library API changes, submit an RFC under `docs/rfcs/` before implementation.
4. Keep pull requests focused and identify dependencies and the milestone they advance.

## Engineering requirements

- Preserve existing behavior unless the change explicitly documents a compatibility change.
- Reject unsupported constructs; never silently miscompile or fall back to Python.
- Add positive, negative, boundary and regression tests.
- Keep the compatibility matrix and task checklist consistent with actual behavior.
- Do not mark a feature complete based only on parsing or documentation.
- Document unsafe code, native ABI, memory ownership and platform assumptions.

## Local validation

Run the deterministic checks before opening a pull request:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo build --locked --workspace --release
python3 scripts/validate_task_inventory.py
sh -n scripts/install-hz.sh
```

If you change Rust dependencies, also run:

```sh
cargo audit
```

For parser changes, run a short fuzz session when nightly Rust and cargo-fuzz are installed:

```sh
cargo +nightly fuzz run parse_module -- -max_total_time=120
```

Run platform-specific build and native execution tests for every target affected by the change. A Linux cross-target type check is not a substitute for running the Windows or native ARM64/macOS compiler-host CI job.

## Pull request titles

Use the conventional title format:

```text
type(scope): short imperative summary
```

Examples:

- `feat(parser): improve syntax diagnostics`
- `fix(runtime): reject invalid ownership transition`
- `test(compiler): add negative MIR fixtures`
- `docs: clarify Python syntax profile`
- `ci: pin workflow dependencies`

Allowed types: `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, and `revert`.

## Pull request checklist

- [ ] Scope and compatibility impact are explained.
- [ ] Relevant RFC is accepted where required.
- [ ] Tests cover success, failure and boundary behavior.
- [ ] Documentation and runnable examples are updated.
- [ ] `task.md` and compatibility matrices reflect verified status.
- [ ] No CPython fallback or C-source generation was introduced.
