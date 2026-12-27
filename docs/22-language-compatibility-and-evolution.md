# Hertz language compatibility and evolution policy

**Policy version:** 1.0-draft
**Applies to:** Hertz v0.x development
**Status:** Project policy; release-specific guarantees remain defined by the tagged release specification and compatibility matrix.

## 1. Source grammar reference

Hertz v0.0.3 and the current v0.0.4 development branch target **Python 3.14 grammar**. The current implementation uses Ruff's Rust Python parser adapter (the `ruff_python_parser` 0.0.25 family); it is not a Hertz-owned parser. Parser acceptance is not proof of full grammar conformance: the current evidence is representative fixtures and the compatibility matrix explicitly records this limitation.

A future release must pin one grammar reference version and parser implementation in its compatibility matrix. Updating the Python grammar reference requires a reviewed compatibility proposal, a versioned valid/invalid differential corpus, documented syntax additions/removals, parser regression tests, and a release-note entry. A grammar update must not silently change the meaning of already-supported programs.

## 2. Capability vocabulary

Every language feature and standard-library API is classified independently at each applicable stage:

- **Parsed:** the source form is accepted by the selected grammar and Hertz frontend.
- **Type-checked:** Hertz static semantics accept the construct and establish its types and constraints.
- **Lowered:** the typed construct is represented in the verified compiler IR and accepted by backend lowering.
- **Native-executable:** a supported target produces a native artifact that executes the construct correctly.
- **Runtime-supported:** the Hertz runtime provides the required value, memory, error, I/O or scheduling behavior.
- **Standard-library-supported:** the named API is implemented with documented behavior and passes its module conformance tests.

A stage does not imply a later stage. For example, `parsed=true` never implies `type_checked=true`, and a parser fixture never counts as an executable feature. “Python-compatible” must always identify the grammar version and the exact compatibility stage. Unqualified claims of full Python compatibility are prohibited until a published conformance suite supports them.

## 3. Compatibility dimensions

Hertz tracks four distinct compatibility dimensions:

1. **Grammar compatibility:** whether Python source forms parse.
2. **Static semantic compatibility:** whether accepted programs have the documented Hertz type and compile-time behavior.
3. **Runtime semantic compatibility:** whether executed programs match the documented behavior, including values, exceptions, ordering, identity, resource lifetime and concurrency.
4. **Library/package compatibility:** whether Python APIs/packages are available through native Hertz implementations or explicit migration/FFI work.

No dimension can be inferred from another. The machine-readable matrix is the source of truth for per-release feature status.

## 4. Known v0.0.3 semantic deviations

The following deviations are intentional and release-scoped, not claims about future Hertz semantics:

- `int` is signed 64-bit two's-complement with wrapping arithmetic, not Python arbitrary-precision integer arithmetic.
- `bool` is strict; arbitrary Python truthiness is not implemented.
- The executable subset requires annotated scalar functions and locals and rejects unsupported constructs.
- The native entry point is `main() -> int` with no parameters; the result becomes the process exit code.
- The release has no general-purpose Hertz runtime or standard library.
- Imports/modules, classes/objects, exceptions, strings/bytes, collections, generators, comprehensions and async constructs are not executable in v0.0.3.

Any new deviation must be recorded with an identifier, affected release, rationale, examples, migration impact, tests and compatibility-matrix entry before release.

## 5. Syntax and language design constraint

Hertz source syntax remains Python-compatible. New language capabilities must use Python grammar forms and must not introduce proprietary declaration or block syntax such as `fn`, `let`, braces, `struct`, `trait` or `impl`. Runtime and static semantics may differ where explicitly specified, but syntax must not be silently extended with non-Python constructs.

No CPython execution fallback or C-source generation is permitted. Native library interoperability is a separate explicit ABI feature and does not weaken this constraint.

## 6. Evolution and compatibility policy

- **Patch releases:** correctness, diagnostics, performance and security fixes that do not intentionally break documented source or ABI contracts.
- **Minor 0.x releases:** additive or experimental features; breaking changes may occur before 1.0 but must be documented, tested and called out in release notes.
- **Major releases:** after 1.0, breaking language, runtime ABI, package format or standard-library changes require a migration plan and deprecation period, except urgent security fixes.
- **Deprecation:** a feature is not removed without a documented replacement, warning period and migration guidance, unless retaining it creates a material security or correctness risk.
- **Compatibility matrix:** every release updates the machine-readable and human-readable matrices from verified implementation/test evidence.
- **No implied support:** parsed syntax, a listed standard-library module, or a successful build does not imply runtime or API support.

## 7. Change proposal process

Language grammar, static semantics, runtime ABI, standard-library API and package-format changes require an RFC under `docs/rfcs/`. An RFC must state motivation, Python syntax form, semantics, compatibility impact, alternatives, implementation stages, security/resource implications, test plan and documentation changes. Implementation must not be marked complete until the proposal is accepted and the shared definition of done passes.

## 8. Release evidence

A release may advertise only capabilities supported by tests on the exact release commit and declared target matrix. The release record must include compiler version, grammar reference, parser ownership/status, feature matrix, tests, platform artifacts and known deviations. If evidence is missing, the feature remains partial or unsupported.
