# Python source input and migration policy

## Accepted source extensions

- `.hz` is the canonical Hertz source extension.
- `.py` is accepted by the current parser/checker/compiler commands as a source-input and migration convenience.
- Both extensions enter the same Hertz frontend and the same Hertz static semantic checks. The extension does not select a CPython execution mode.
- Hertz supports a selected Python-style syntax profile through its Hertz-owned Rust parser. It does not target all Python syntax. Parser acceptance does not imply static semantic or native executable support.

## Compilation rules

1. Parse the input using the selected Python grammar.
2. Apply Hertz semantic analysis and type checking.
3. Lower only constructs implemented by the Hertz compiler.
4. Reject unsupported or ill-typed constructs with diagnostics.
5. Never execute input through CPython, invoke Python as a fallback, or generate C source as a fallback.

A successful parse is not a successful Hertz compilation. A successful type check is not proof of full Python runtime equivalence. See the compatibility matrix for per-feature status.

## Migration scope

Hertz does not promise drop-in compatibility with arbitrary Python applications or packages. A migration assessment should inventory:
- Python version and syntax requirements;
- direct and transitive dependencies and their license metadata;
- imports, dynamic imports, `eval`, `exec`, reflection and runtime mutation;
- CPython C API and binary-extension dependencies;
- assumptions about Python object identity, arbitrary-precision integers, truthiness, exceptions, concurrency and resource lifetime;
- filesystem, process, networking and platform-specific behavior.

A report should identify evidence, file and line where available, severity/confidence, compatibility impact and recommended manual or automated action. Migration analysis must be static by default and must not execute arbitrary project code.

## HME capability boundary

The Hertz Migration Engine is currently a design, not a production analyzer. The document `docs/13-migration-engine.md` describes intended report fields and safe-analysis constraints. It does not currently inspect dependency graphs, emit compatibility reports or rewrite projects.

Do not claim automatic migration, dependency compatibility or safe code transformation until representative project tests demonstrate those capabilities.

## CPython incompatibility

Hertz-generated programs do not embed or link CPython. CPython extension modules and the CPython C API are not supported by the Hertz native extension proposal. CPython-independent native libraries may be considered only through a separately specified and versioned Hertz ABI with explicit ownership, error, threading and platform contracts.
