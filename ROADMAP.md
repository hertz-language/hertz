# Hertz roadmap

Current baseline: v0.0.1 is the original repository bootstrap. The working tree now contains an experimental Python 3.14 grammar frontend and C11 native-executable proof of concept; this is not full Python semantic compatibility.

1. Stabilize the bootstrap native scalar subset and end-to-end CI.
2. Expand and test Python-compatible semantics incrementally.
3. Replace the compile-time Python AST dependency with an independent Hertz parser.
4. Define typed HIR/IR, verifier, ownership model and diagnostics.
5. Replace the temporary C emitter with the selected native backend and independent runtime.
6. Implement package resolution, native ABI and Python dependency classification.
7. Implement HME migration analysis and behavioral test-parity tooling.
8. Migrate compiler components into Hertz and achieve self-hosting.

Every feature is labelled implemented, experimental, planned or unsupported. Full Python grammar support must never be represented as full Python runtime compatibility.
