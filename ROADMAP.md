# Hertz roadmap

The project roadmap is maintained in [docs/09-roadmap.md](docs/09-roadmap.md).

Current version: 0.0.1 — experimental specification/prototype. The Rust workspace is a status CLI scaffold, not a compiler. No production runtime, native backend, parser, type checker or HME is implemented.

Architectural invariant: Hertz executables must not embed, link, bundle, invoke or fall back to CPython. Python source support is a constrained typed subset. CPython extensions do not load directly.
