# 06 — Python source compatibility and migration

Hertz does not promise drop-in compatibility with arbitrary Python programs or packages. The .py frontend targets a statically analyzable subset and translates supported source into Hertz IR. It does not bundle, embed, link, or invoke CPython.

## Migration categories

1. Supported syntax and semantics: translated into Hertz IR.
2. Dynamic but replaceable constructs: reported by HME with migration recommendations.
3. CPython-specific behavior or C API use: unsupported in the native runtime; requires redesign or replacement.
4. CPython binary extensions: cannot be loaded directly.
5. CPython-independent native libraries: may be reused through the Hertz Native Extension ABI.
6. Pure Python packages: require compatibility assessment and source migration; they are not automatically executable.

The frontend and HME should identify dynamic imports, eval/exec, reflection, monkey-patching, runtime type mutation, unsupported descriptors/metaclasses, CPython C API usage, extension modules, platform-specific wheels, and assumptions about Python object identity or reference counting.

Every package claim records package/version, source form, dependency graph, platform, native dependencies, CPython coupling, migration actions, test coverage, known gaps and date tested.

If source cannot be represented safely in Hertz semantics, compilation fails with actionable diagnostics. No Python interpreter fallback is permitted.
