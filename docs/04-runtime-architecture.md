# 04 — Runtime architecture (proposal)

## Recommended initial model: native Hertz + embedded CPython
Hertz code is compiled to native code. Python modules and CPython extensions are accessed through an embedded CPython runtime in the same process.

This provides the most practical route to ecosystem reuse, but it does not mean all imported Python code is native or interpreter-free.

## Runtime components
1. Native Hertz runtime.
2. CPython initialization and lifecycle manager.
3. Python import and module access bridge.
4. Python object handles and reference management.
5. Exception and traceback translation.
6. Callback and function-call bridge.
7. Async/event-loop integration.
8. Native extension loading through the supported CPython environment.
9. Thread-state and GIL management for conventional CPython builds.

## Boundary rules
- Python object identity must be preserved when passing handles across the boundary.
- Reference ownership must be explicit and audited.
- Do not reinterpret arbitrary Python object memory as native Hertz values.
- Python exceptions must not be silently swallowed or translated into unrelated errors.
- Python callbacks must obey CPython thread-state rules.
- Re-entrant calls require tests.
- Native Hertz threads must not use Python C API without the required interpreter/thread state.
- The initial design should use conventional GIL-enabled CPython unless a separate free-threaded compatibility plan is proven.

## Three deployment modes to evaluate

### A. Embedded CPython (recommended first)
Native Hertz executable links or bundles CPython. Python packages run in-process.

Pros: strongest practical ecosystem reuse and low call-boundary overhead compared with IPC.
Cons: CPython remains a dependency; package and extension ABI/platform requirements remain.

### B. Compile compatible Python modules
A future compiler may compile a supported subset of Python modules. Dynamic or unsupported modules continue through CPython.

Pros: potential reduction in interpreter execution.
Cons: dynamic semantics, imports, reflection, native extensions and runtime features make full coverage difficult.

### C. Separate Python process
Hertz communicates with CPython over IPC.

Pros: isolation and independent lifecycle.
Cons: serialization, latency, process management and callbacks. Not suitable as the default fine-grained interop mechanism.

## Object and memory strategy
Start by keeping Python objects as CPython-managed objects. Native Hertz values use a separately specified representation. Boundary wrappers hold valid Python references and manage reference counts through the C API. Do not introduce a new moving garbage collector in the initial release.

## Concurrency
Document the GIL assumptions and all transitions. A Hertz native thread can run native code independently, but access to Python state requires the correct CPython thread-state and locking rules. Free-threaded CPython support should be a distinct compatibility target, not assumed.

## Open questions
- Static versus dynamic libpython linking.
- CPython version support and upgrade policy.
- Subinterpreter support.
- Free-threaded CPython support.
- Async runtime integration.
- Signal handling and process shutdown.
- Packaging Python runtime and native extension dependencies.
