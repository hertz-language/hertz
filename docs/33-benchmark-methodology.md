# Hertz benchmark methodology

**Status:** Measurement protocol. No performance baseline or performance claim is established by this document.

## Required environment metadata

Every benchmark result must record:
- source commit and dirty/clean working-tree state;
- compiler version, Rust toolchain, backend version and optimization settings;
- OS, kernel, architecture, ABI and linker version;
- CPU model, core count, memory size and power/performance mode where available;
- compiler flags, environment variables and dependency lock state;
- workload source, input size, expected output and correctness result;
- warm-up count, measured iterations, statistical summary and raw samples.

## Measurement classes

Measure separately:
1. clean compile time and incremental compile time;
2. compiler startup and command latency;
3. generated binary size and linked dependency set;
4. runtime throughput and latency for supported executable workloads;
5. peak resident memory and allocation behavior when a runtime allocator exists.

Do not publish string, collection, async, import or general runtime benchmarks until those features are implemented.

## Procedure

- Use deterministic workloads and fixed inputs.
- Verify output correctness before recording timing.
- Separate build/setup time from measured execution time.
- Run warm-ups, then enough repeated samples to report median and dispersion.
- Avoid comparing different optimization levels or incompatible semantics.
- Report failures and outliers; do not selectively remove slow samples without a documented rule.
- Compare against CPython only when the source program has equivalent behavior and the measured operation is comparable.
- Preserve scripts, inputs, environment metadata and raw output so another contributor can reproduce the result.

## Claims

Do not claim Hertz is faster than Python or another compiler from a single microbenchmark. Publish the workload, machine, versions, semantic differences and uncertainty alongside every comparison. Performance targets should be set only after stable baselines exist.
