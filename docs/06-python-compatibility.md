# 06 — Python compatibility strategy

## Core policy
Do not rewrite Python libraries just to make them usable from Hertz. The initial approach is to run Python dependencies on CPython and provide Hertz-to-Python interoperability.

A “zero mandatory rewrites” goal is realistic only while CPython remains available and package-specific requirements are satisfied. It is not a promise that every package or wheel works on every platform.

## Compatibility dimensions

| Dimension | Meaning | Initial goal |
|---|---|---|
| Source | Import and execute .py source | High |
| Semantics | Preserve observable Python behavior | High for executed Python code via CPython |
| API | Use standard and third-party APIs | High, test by package |
| Binary | Load existing CPython extensions/wheels | Compatibility target, not universal guarantee |
| Tooling | pip, wheel, venv, build tools | Integrate with existing standards |
| Types | Reuse .pyi and annotations | Support with fallback to dynamic objects |

## Package classes
1. Pure Python packages: generally the easiest to support through CPython.
2. CPython C extensions: depend on CPython version, ABI, platform and wheel tags.
3. C/C++ extensions: still need compatible Python binding and runtime assumptions.
4. GPU packages: depend on drivers, accelerator libraries and platform-specific wheels.
5. Packages using CPython internals: highest risk; require explicit validation.
6. Packages using reflection, monkey patching or dynamic code: Python execution can support them, but static compilation may be unavailable.

## Initial validation inventory
Prioritize representative package families; this is a test plan, not a statement that tests have passed.

- Scientific: NumPy, SciPy, Pandas, Polars, scikit-learn.
- AI/ML: PyTorch, TensorFlow, JAX, Transformers, tokenizers, OpenCV.
- Backend: FastAPI, Starlette, Django, Flask, Pydantic, SQLAlchemy, HTTPX, Requests.
- Infrastructure: Redis clients, PyMongo, Boto3, Celery.
- Tooling: pytest, Ruff, mypy, packaging, pip.
- Native extensions: Pillow, cryptography, lxml and representative platform-specific wheels.

## Type support
Use package-provided annotations and .pyi stubs when available. Provide optional external stub packages for untyped dependencies. Missing typing information should fall back to a dynamic Python-object boundary, not require a source rewrite.

## CPython ABI strategy
Investigate the CPython Limited API and Stable ABI (abi3) as a compatibility surface. Do not assume all extensions use it or that it covers every CPython internal dependency. Maintain tests against both Stable-ABI and version-specific extension wheels.

## Rewrite/refactor policy
- **Mandatory rewrites for initial compatibility:** target zero.
- **Adapters/bindings:** expected for selected edge cases and native boundaries.
- **Type stubs:** may be added externally, without modifying upstream packages.
- **Native rewrites:** optional and driven by profiling evidence only.
- **Independent-runtime future:** requires a new compatibility audit; packages depending on CPython internals may need rebuilding, adapters or modification.

## Compatibility report format
Each package entry must record: package/version, Python version, OS/architecture, install result, import result, smoke tests, deeper tests, native extension status, known limitations, workaround and date tested.
