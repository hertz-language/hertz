# Hertz release history

This directory contains the historical scope and implementation record for each Hertz release. Each document describes what existed at its tagged commit, separates implementation from proposals, and records known limitations. The current v0.0.6 engineering checklist is maintained separately.

## Releases

| Version | Milestone | Record |
|---|---|---|
| v0.0.1 | Repository bootstrap and architecture prototype | [v0.0.1.md](v0.0.1.md) |
| v0.0.2 | Python-frontend C bootstrap compiler | [v0.0.2.md](v0.0.2.md) |
| v0.0.3 | Rust-native Cranelift compiler prototype | [v0.0.3.md](v0.0.3.md) |
| v0.0.4 | Structured diagnostics and verified MIR foundations | [v0.0.4.md](v0.0.4.md) |
| v0.0.5 | Strict typing, Hertz-owned parser and CLI distribution | [v0.0.5.md](v0.0.5.md) |
| v0.0.6 | Practical foundational compiler release (in development) | [v0.0.6.md](v0.0.6.md) |
| v0.0.7 | Deferred managed runtime, advanced ownership and language features (planning) | [v0.0.7.md](v0.0.7.md) |

## Historical accuracy rules

- Treat each Git tag as the immutable source of truth for that version.
- A feature listed in a proposal, roadmap or task inventory is not an implemented feature.
- Parsing, type-checking, lowering, native code generation, runtime support and standard-library support are separate claims.
- A release tag is not proof that the corresponding GitHub Release artifacts or hosted CI gates were published successfully.
- Later implementation audits may describe post-tag progress; their dates and branch context must remain explicit.
