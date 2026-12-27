# Python source syntax and migration boundary

Hertz is not a Python implementation. It is an independent, strictly statically typed language implemented in Rust that uses Python-style syntax for a selected, versioned language profile.

Python 3.14 is a reference baseline for selected syntax forms only. Hertz does not promise all Python grammar productions, CPython runtime behavior, Python standard-library compatibility or automatic execution of third-party Python packages.

See [40-hertz-syntax-profile.md](40-hertz-syntax-profile.md) for the exact initial syntax/semantic profile and [22-language-compatibility-and-evolution.md](22-language-compatibility-and-evolution.md) for the compatibility policy.

## Migration categories

1. Supported Hertz syntax and semantics: parsed and lowered into Hertz IR.
2. Parser-recognized but semantically unsupported constructs: rejected with a Hertz diagnostic.
3. Python dynamic behavior outside the Hertz type/ownership model: unsupported unless an explicit Hertz design is adopted.
4. CPython-specific behavior or C API use: unsupported in the native runtime.
5. CPython binary extensions: cannot be loaded directly.
6. CPython-independent native libraries: may be reused through a future Hertz Native Extension ABI.

Hertz requires explicit function parameter and return annotations. Local types may be inferred only when the initializer has an unambiguous type. Any is an explicit, never-inferred dynamic escape hatch; it does not disable ownership checks. Unknown values do not silently become Any.

If source cannot be represented safely in Hertz semantics, compilation fails with actionable diagnostics. No Python interpreter fallback is permitted.
