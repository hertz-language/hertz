# 07 — Performance research and benchmarking

## Objective
Measure where native Hertz compilation helps and where Python interoperability dominates. Do not claim “as fast as Rust” without workload-specific evidence.

## Baselines
Compare equivalent implementations and inputs across:
- CPython release build.
- CPython free-threaded build where relevant.
- PyPy.
- GraalPy.
- mypyc.
- Cython.
- Numba for supported numerical code.
- Nuitka.
- Codon where semantics and supported subset are comparable.
- Optimized Rust implementation.
- Hertz prototype.

## Workload classes
1. Startup and short-lived CLI programs.
2. Integer and floating-point loops.
3. Object-heavy dynamic code.
4. Collections and serialization.
5. Numerical arrays and linear algebra.
6. Backend request handling.
7. Async I/O.
8. Multithreaded CPU workloads.
9. AI inference/training where Python overhead can be isolated.
10. Import and extension-call overhead.

## Measurements
- Wall-clock time and throughput.
- CPU time.
- Peak RSS and allocation behavior.
- Cold-start and warm execution separately.
- Compilation time.
- Binary size.
- Cross-language boundary-call cost.
- Correctness and numerical error.

## Rules for fair comparisons
- Same algorithm, input, output and semantics.
- Same hardware, OS and power configuration.
- Document compiler flags and library versions.
- Separate compile time from execution time.
- Include warm-up for JIT systems.
- Run repeated trials and report variance.
- Avoid comparing Hertz plus CPython dependencies against pure Rust if work performed differs.
- Include end-to-end measurements, not only microbenchmarks.
- Use pyperformance and application-level suites.

## Amdahl's law
If only a small part of a program is spent in Python-level execution, compiling that part cannot provide a large end-to-end speedup. Profile first and report the fraction of time affected by Hertz native compilation.

## Results template
For each benchmark, record: benchmark name, source revision, toolchain, target CPU, OS, language/runtime versions, build mode, input size, warm-up, repetitions, median, dispersion, memory, correctness status and notes.
