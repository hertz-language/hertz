# 08 — Approaches and limitations

## Approaches evaluated

| Approach | Strength | Main limitation | Hertz position |
|---|---|---|---|
| Improve CPython | Highest compatibility | Incremental speedups; dynamic costs remain | Baseline, not Hertz compiler |
| Tracing/adaptive JIT | Optimize hot paths dynamically | Warm-up, guards, deoptimization | Future research |
| AOT compilation | Native output, no JIT warm-up | Static analysis and dynamic features | Core Hertz path |
| Type inference | Avoid annotations for inferred values | Unstable or unknown types | Core compiler feature |
| LLVM backend | Mature native optimization | Does not implement Python semantics | Initial backend candidate |
| Selective function compilation | Lower risk and focused work | Interop boundary cost | Possible Python acceleration path |
| SIMD/vectorization | Strong numerical gains | Dependence and layout constraints | Optimization pass |
| Free-threading | Parallel CPU execution | Locks and extension readiness | Separate runtime compatibility target |
| Object-layout optimization | Allocation/cache improvements | Identity and C-API constraints | Later research |
| Rust-generated modules | Safe systems implementation options | Ownership and Python boundary complexity | Optional tooling |
| GPU acceleration | High throughput for suitable work | Transfer and launch costs | Reuse existing libraries |
| OS/runtime optimization | Startup, I/O and scheduling improvements | Does not remove Python compute overhead | Supporting work |
| Separate Python process | Isolation | IPC and serialization overhead | Optional deployment mode |

## Fundamental trade-offs
- Dynamic typing permits changing values and behavior; native specialization must guard assumptions.
- Reflection, monkey patching, eval and exec limit ahead-of-time certainty.
- Python object identity, descriptors and metaclasses constrain object-layout changes.
- CPython extensions may depend on implementation-specific details.
- Native compilation cannot remove network, disk, memory-bandwidth or GPU-transfer bottlenecks.
- Parallel execution is distinct from single-thread execution speed.
- Compilation time and binary size are additional costs.

## Compatibility risks
- Python C API and ABI variation.
- Platform-specific binary wheels.
- GIL and thread-state rules.
- Native callbacks and re-entrancy.
- Exception and traceback fidelity.
- Async event-loop ownership.
- Signal handling and process shutdown.
- Package installers, build backends and dependency resolution.

## Decision principle
Prefer a hybrid compiler/runtime that compiles Hertz code natively and delegates dynamic Python behavior to CPython. Expand compilation of Python modules only when semantics and compatibility can be validated. Avoid claiming a fully independent Python runtime in the initial product.
