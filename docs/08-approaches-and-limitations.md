# 08 — Approaches and limitations

| Approach | Benefit | Limitation | Hertz position |
|---|---|---|---|
| Independent native runtime | No CPython runtime dependency | Large implementation and compatibility scope | Required |
| Typed Python subset frontend | Familiar source syntax | Not arbitrary Python compatibility | Planned |
| Native AOT compilation | Native deployment | Static analysis and compiler complexity | Core direction |
| LLVM backend | Mature optimization and targets | Integration complexity | Initial candidate |
| Cranelift backend | Potentially simpler/faster compilation | Different optimization/debug trade-offs | Research alternative |
| Native extension ABI | Reuse CPython-independent native libraries | Requires stable safe ABI | Planned |
| Migration Engine | Makes unsupported dependencies visible | Cannot solve all dynamic behavior | Planned |

Python dynamic execution, reflection, monkey-patching, metaclasses and CPython C API are not automatically representable in an independent static runtime. CPython extension modules are not binary-compatible with Hertz. Native library reuse requires ABI bindings and ownership/threading rules.

No universal Python package compatibility, performance gain, or production runtime is claimed before conformance and benchmark evidence exists. Prefer explicit semantics and diagnostics over silent behavior changes or CPython fallback.
