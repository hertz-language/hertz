# Module identity and resolution policy

**Status:** Proposed semantics. Module loading and import execution are not implemented.

## Module identity

A module has a canonical dotted name derived from its package-relative import path, not from the absolute filesystem path used to locate it. A package root and source extension are resolved before assigning the canonical name. The same module must not be loaded twice under aliases that refer to the same canonical identity.

## Search path

A future resolver should use an explicit ordered search path:
1. the importing package's declared project root for relative imports;
2. the current project's configured source root;
3. installed package roots from the resolved lockfile;
4. explicitly configured standard-library roots.

The working directory must not be an implicit global import root. Environment-provided paths must be explicit, inspectable and disabled or restricted in reproducible/secure build modes. Resolution must not search arbitrary writable directories ahead of locked dependencies.

## Initialization and cache

A module is initialized at most once per process under its canonical identity. The loader must publish an initializing state before evaluating module-level code so circular imports can be diagnosed deterministically. Access to a symbol not yet initialized during a cycle must produce a clear diagnostic/runtime error rather than an uninitialized memory read.

The initial policy is no implicit module reload. Reload semantics require explicit invalidation rules for dependent modules, types, globals and active references; until specified and tested, a process restart is the supported way to observe changed module source.

## Module formats

The initial source format is Python-syntax `.hz` source. Accepted `.py` source is parsed through the same Hertz frontend and semantics. Any future compiled module format must carry compiler/ABI compatibility metadata and integrity information. Native modules must use a separate explicit Hertz ABI; CPython extension modules are not loadable Hertz modules.

## Package initializers

The compatibility policy for `__init__.py` is not to execute arbitrary Python package initialization. A future package initializer must use Python-compatible syntax and the Hertz semantic/runtime model. Import side effects and package attributes must be explicitly specified and tested before claiming compatibility.

## Determinism

Given the same lockfile, source tree and compiler version, module resolution must select the same module identities and files. Ambiguous matches and duplicate canonical identities must fail with actionable diagnostics.
