# 11 — Ecosystem and repository boundaries

- hertz: language specification, Rust compiler/runtime workspace, HME, ABI, conformance and benchmark suites.
- hertz-website: public documentation, tutorials, downloads, migration guides and news. Core remains normative; website is not a competing source of truth.
- vscode-hertz: editor grammar, language configuration, snippets, and later LSP/debugger clients.

Use independently versioned artifacts. Core tags use vMAJOR.MINOR.PATCH; website and extension releases use their own tags. Every published feature is labelled implemented, experimental, planned, or unsupported.
