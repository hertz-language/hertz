# Ownership source fixtures

These fixtures are connected to `crates/hertz-mir/tests/ownership_fixtures.rs`.

- `pass/` fixtures must parse, lower to semantic IR, pass static ownership/type checking, lower to MIR and pass the independent MIR verifier.
- `fail/` fixtures must parse and lower, then fail semantic checking with the asserted stable diagnostic code.
- The native backend intentionally rejects ownership MIR until reference and destruction ABI lowering is implemented.

Run the focused harness with:

```bash
cargo test -p hertz-mir --test ownership_fixtures
```

The fixture harness is authored but has not yet been executed in the current implementation phase.
