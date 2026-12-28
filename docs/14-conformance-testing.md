# 14 — Conformance and validation strategy

Test layers: lexer/parser golden tests; type-checker positive/negative tests; IR verification; runtime unit/integration tests; native ABI compatibility; Python-subset conformance; HME fixtures; end-to-end native executable tests; cross-platform/reproducibility tests; security and fuzzing.

Release CI inspects linked libraries and runtime dependencies to ensure Hertz artifacts do not link to or require CPython. Tests should run without Python installed where practical.

The supported Python-style syntax profile is narrower than Python 3.14. Conformance tests must test the documented Hertz profile and its explicit semantic deviations; they must not imply complete Python grammar or CPython behavior.

Platform validation distinguishes compiler-host portability from generated-program native-linker support. A compiler build on a host does not prove that Hertz-generated executables can be linked or run on that host. See [CI and platform validation](15-ci-and-maintenance.md) and the machine-readable [compatibility matrix](compatibility-matrix.json).

Benchmarks state hardware, OS, compiler version, flags, workload, warm-up, repetitions, baseline and variance. No performance claim without reproducible evidence. Benchmarks remain informational until stable baselines and noise thresholds are established.

Fuzzing begins at the public parser boundary using arbitrary UTF-8 source input. Every discovered crash or incorrect parse must become a minimized regression fixture. Additional semantic, MIR and code-generation fuzz targets require bounded input generators and must not execute arbitrary generated native programs.

Miri is limited to pure Rust compiler components. It does not validate platform linkers, Cranelift-generated machine code or the full native execution path.

Release CI validates the exact tagged source, build artifacts, checksums, extraction and smoke tests. A target is not declared release-supported until hosted validation and release artifact verification pass.
