# Hertz static type system — completeness programme

**Goal:** support the complete selected Python 3.14 grammar while applying a sound, explicit Hertz static type system to every construct. Syntax acceptance, static type validity and native executable support are separate conformance dimensions.

## Required language contract

1. The parser accepts every source file accepted by the selected Python 3.14 grammar, including module forms, decorators, classes, metaclasses, annotations, generics, pattern matching, comprehensions, generators, async/await, exception groups, type parameters and newer syntax.
2. The type checker visits every statement and expression node. No AST node is silently skipped. Every node is either typed, explicitly type-checked as a declaration/statement, or rejected with a structured diagnostic explaining the unsupported typing rule.
3. `Any`/dynamic values are explicit opt-ins, never implicit escape hatches. Strict mode rejects unresolved or unsafe dynamic operations.
4. Type inference is flow-sensitive and scope-aware. Control-flow joins compute safe common types; unreachable code, missing returns and uninitialized variables are diagnosed.
5. Type checking is not code generation. A well-typed construct may be marked not yet lowerable by a backend, but that is a backend diagnostic, not a parser failure.
6. Python runtime behavior is not automatically inherited. Hertz must specify semantics for truthiness, equality, iteration, descriptors, exceptions, evaluation order, integer precision, object identity, generators, async scheduling and reflection.

## Compiler front end layers

- Lexer/parser: full Python 3.14 grammar and exact source spans.
- CST/AST: preserve comments/trivia as needed for source migration; normalize to a versioned AST.
- Scope graph: modules, classes, functions, comprehensions, lambdas, closures, globals and nonlocals.
- Symbol resolver: imports, overloads, builtins, attributes, descriptors and generic parameters.
- Type representation: primitives, literals, unions, intersections where justified, tuples, collections, callables, protocols, nominal classes, generic types, type variables, ParamSpec, TypeVarTuple, TypedDict, Literal, Annotated, Self, Never, Any and unknown/error types.
- Constraint solver: bidirectional checking, generic inference, overload resolution, variance, bounds, constraints and narrowing.
- Flow analysis: definite assignment, return completeness, exception edges, pattern-match exhaustiveness and control-flow narrowing.
- Typed HIR: no unresolved names/types; all conversions and runtime checks explicit.
- Backend capability matrix: independently track which typed HIR constructs can be lowered to each target.

## Coverage matrix

| Area | Parser | Type checker | Native lowering |
|---|---|---|---|
| Functions and annotations | Python grammar | Scalar subset only | Scalar subset only |
| Classes, inheritance, descriptors | Grammar | Not implemented | Not implemented |
| Generics and type parameters | Grammar | Not implemented | Not implemented |
| Lists, dicts, sets, tuples | Grammar | Not implemented | Not implemented |
| Comprehensions and generators | Grammar | Not implemented | Not implemented |
| Exceptions and exception groups | Grammar | Not implemented | Not implemented |
| Pattern matching | Grammar | Not implemented | Not implemented |
| Async/await | Grammar | Not implemented | Not implemented |
| Imports and modules | Grammar | Not implemented | Not implemented |
| Dynamic/reflection features | Grammar | Policy required | Policy required |

## Milestones and gates

### M1 — Grammar conformance
- Pin Python 3.14 grammar version and generate a syntax corpus from CPython's grammar tests.
- `hertz parse` accepts valid corpus cases and rejects invalid cases with source locations.
- Report syntax coverage by grammar production, not by a hand-picked example count.

### M2 — Complete AST traversal
- Add an AST inventory test that fails whenever a node kind lacks an explicit parser/type-checker classification.
- Structured diagnostics include code, severity, primary span, related spans and remediation.

### M3 — Static core
- Scope graph, symbols, primitive/literal/union types, function signatures, overloads, flow-sensitive inference and control-flow joins.
- Sound handling of `None`, optional values, narrowing, assignment and return completeness.

### M4 — Python typing surface
- Generics, protocols, variance, TypedDict, ParamSpec, TypeVarTuple, Callable, overload, decorators and modern type parameter syntax.
- Test against curated typing fixtures and compare intended behavior with established Python typing specifications.

### M5 — Full construct semantics
- Classes, descriptors, context managers, iterators, generators, exceptions, pattern matching, async and module/import semantics.
- Each feature needs language specification, conformance tests, HIR representation and backend plan.

### M6 — Native lowering and runtime
- Lower typed HIR to a real native backend and Hertz runtime. No CPython embedding, invocation or fallback.
- Differential tests compare Hertz results against explicitly specified Python-compatible behavior where compatibility is intended.

## Definition of done for “100% Python syntax”

- Every production in the pinned Python 3.14 grammar has valid and invalid conformance cases.
- The valid corpus parses without syntax errors; invalid corpus is rejected.
- Every AST node kind is represented in the AST inventory and has an explicit semantic/type-checking classification.
- No unsupported node is silently ignored.
- Published compatibility report separates grammar, typing, runtime semantics, package/dependency and native backend coverage.

A 100% syntax claim must never be presented as 100% Python runtime compatibility.
