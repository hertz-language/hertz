# 13 — Hertz Migration Engine (HME)

HME analyzes Python projects and produces an evidence-based migration inventory for the Hertz typed subset and independent runtime.

Planned analysis: project metadata and dependency manifests; direct/transitive dependency graph; unsupported syntax and dynamic constructs; CPython C API and binary extension dependencies; CPython-independent native libraries; severity/confidence/evidence/remediation classification; JSON and Markdown reports.

Every finding includes file/location, category, severity, confidence, evidence, compatibility impact, recommended action, and whether remediation is manual or automatable.

Analysis must not execute arbitrary project code by default. Dependency installation and build hooks are opt-in and isolated.

Status: design only; no production analyzer in 0.0.1.
