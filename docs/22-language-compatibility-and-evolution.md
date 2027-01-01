# Hertz language compatibility and evolution policy

**Policy version:** 1.0-draft
**Applies to:** Hertz v0.x development
**Status:** Project policy; release-specific guarantees remain defined by the tagged release specification and compatibility matrix.

## 1. Source-language profile

Hertz is an independent, strictly statically typed language with Python-style syntax. It intentionally supports a selected, versioned syntax profile, not every Python 3.14 grammar production, Python runtime semantics or third-party Python package compatibility.

Python 3.14 is a reference baseline for selected syntax forms, not a promise of full grammar compatibility. The public compiler parser and semantic lowering use the Hertz-owned Rust lexer, AST and parser. Ruff parser dependencies have been removed. The parser implements only the versioned Hertz profile, not complete Python grammar.

Every accepted source construct must be included in the versioned Hertz profile and classified independently as parsed, type-checked, lowered and native-executable. Unsupported constructs must be rejected with diagnostics rather than silently ignored or delegated to Python.

Changes to the profile require a reviewed proposal, a versioned valid/invalid fixture corpus, documented semantic consequences, parser regression tests and a release-note entry. The profile may add Python-style forms without adopting unrelated Python features.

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

## 5. Syntax and type-system constraints

Hertz source uses Python-style syntax for the selected language profile. New language capabilities must use Python grammar forms and must not introduce proprietary declaration or block syntax such as fn, let, braces, struct, trait or impl. Hertz does not target all Python syntax or Python runtime behavior.

Hertz is strictly statically typed by default:
- Function parameters and return types require explicit annotations.
- Local variables may infer a type only from an unambiguous supported initializer.
- Unresolved or uninferable values are errors and never become Any implicitly.
- Any is the explicit dynamic escape hatch. It is never inferred and does not disable ownership/borrowing checks.
- object is a safe top type, not a dynamic escape hatch; type-specific operations require narrowing.
- A type-correct Any value may still be unsupported by a backend. Until a dynamic runtime ABI exists, native code generation rejects Any.

No CPython execution fallback or C-source generation is permitted. Native library interoperability is a separate explicit ABI feature.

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
## 9. Normative status and specification authority

This policy defines the compatibility vocabulary and change-control process. It is not, by itself, a complete normative language specification. Until a release-specific normative specification is published, the following authority order applies:

1. The exact release's machine-readable compatibility matrix defines which stages are claimed for each feature.
2. Accepted RFCs define the approved design for new or changed syntax, static semantics, runtime ABI, package format and public library APIs.
3. Executable conformance tests and native compile/link/run evidence on the declared target matrix determine whether an implementation claim is verified.
4. Human-readable guides explain the above contracts and must not broaden them.

For v0.x, changes that break documented language, runtime, ABI or package behavior may be made only with explicit release notes, migration guidance where practical, updated conformance evidence and a compatibility-matrix update. A feature is not normative merely because it appears in a roadmap, task inventory, prototype API or implementation branch.
