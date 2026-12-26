# 14 — Conformance and validation strategy

Test layers: lexer/parser golden tests; type-checker positive/negative tests; IR verification; runtime unit/integration tests; native ABI compatibility; Python-subset conformance; HME fixtures; end-to-end native executable tests; cross-platform/reproducibility tests; security and fuzzing.

Release CI should inspect linked libraries and runtime dependencies to ensure Hertz artifacts do not link to or require CPython. Tests should run without Python installed where practical.

Benchmarks state hardware, OS, compiler version, flags, workload, warm-up, repetitions, baseline and variance. No performance claim without reproducible evidence.

Release 0.0.1 validates repository structure, Rust workspace health, CI and documented design. It does not certify a production compiler, runtime, ABI loader or Python migration capability.
