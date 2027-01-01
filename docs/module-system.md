# Hertz module system — v0.0.6 implementation boundary

## Module identity

A source module has a dotted identity derived from its path relative to a search root. `pkg/tool.hz` is `pkg.tool`; `pkg/__init__.hz` is `pkg`. The entry file is identified by its relative path (or `__main__` when it is itself a package initializer at the root). Search roots are ordered, and the first matching source candidate wins.

## Source resolution

The current resolver accepts absolute import names and searches each root in order for:

1. `name/path.hz`
2. `name/path/__init__.hz`

Canonical paths are used to avoid loading one file under multiple identities. Missing source modules produce HRT2201. Parser failures in dependencies produce HRT2202. Relative imports produce HRT2203 until package-relative semantics are specified and implemented.

## Dependency and initialization order

The resolver collects top-level `import` and `from ... import ...` dependencies, deduplicates each module's direct dependencies while preserving declaration order, and computes a deterministic dependency-first initialization order. It records top-level functions, classes and simple assigned names as exports. `from module import name` validates an export and, when absent, tries to resolve `module.name` as a child submodule. A missing symbol/submodule reports HRT2205. `from module import *` records the module dependency without expanding a symbol list. A dependency cycle is rejected with HRT2204 and a readable cycle path. Cycles are not partially initialized and no order is emitted for an invalid graph.

## Current implementation boundary

`hertz_semantic::module_graph::resolve_module_graph` performs source discovery, parsing, dependency extraction, top-level export inventory, from-import symbol validation, child-submodule resolution, cycle detection and ordering. It is not yet connected to the CLI's semantic/type-check pipeline or native linker. Imported names are not injected into the importing module's semantic scope, so imported call sites are not type-checked. Visibility/re-export policies, relative imports, native object symbol mangling, duplicate detection and multi-object linking remain unimplemented. The resolver's tests are authored but have not yet been executed in the current implementation-first phase.

The current contract is deliberately narrower than Python's import system. No Python runtime behavior or dynamic import fallback is implied.

## CLI inspection

Use `hz graph path/to/main.hz` to resolve the entry module's import graph and print dependency-first initialization order. Additional roots can be supplied with repeated `--search-root DIR` arguments. The command is an inspection/validation tool; it does not compile or link the graph.
