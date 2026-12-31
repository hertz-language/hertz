# Hertz static type system — implementation roadmap

**Goal:** build an independent, strictly statically typed language with Python-style source syntax. Hertz deliberately supports a selected language profile; it does not target complete Python syntax, Python runtime semantics or third-party Python package compatibility.

## Normative typing policy

1. Function parameters require explicit type annotations.
2. Function return types require explicit annotations.
3. Local variable annotations may be omitted when the initializer has one statically inferable type.
4. An inferred type is fixed for that binding; incompatible reassignment is an error.
5. Unresolved names and uninferable local initializers are errors. They never become Any implicitly.
6. Any is a predeclared type name and the only explicit dynamic escape hatch. It is never inferred and is opt-in at the declaration site.
7. Any is permissive in static assignment and operation checking, matching the broad escape-hatch behavior of TypeScript any and Python typing.Any.
8. object is a safe top type. It accepts statically known values but does not disable checking; type-specific operations require supported narrowing.
9. Ownership and borrowing remain enforced for Any. Dynamic typing cannot be used to bypass move/borrow safety.
10. Type correctness does not imply backend support. Until the runtime and native ABI support dynamic values, native code generation must reject Any explicitly.

## Source-language profile

- Use Python-compatible syntax for every construct included in the Hertz language profile.
- Do not require acceptance of every Python 3.14 grammar production.
- Do not introduce custom declarations, braces for blocks, semicolons as mandatory terminators, or non-Python declaration syntax.
- Maintain a versioned inventory of supported statements, expressions, annotations and type forms.
- Every accepted construct must have an explicit semantic classification: supported, type-checked-only, or rejected with a diagnostic.
- Parser acceptance must not imply type-system or native-runtime support.

## Type-system architecture

- Type representation: primitives, literals, unions, optionals, tuples, collections, callables, nominal types, generic types, type variables, protocols, Never, Any, object and Error/recovery types.
- Scope graph: module, function, class, comprehension and closure scopes.
- Symbol resolution: local names, imports, builtins, attributes, overloads and generic parameters.
- Constraint solver: bidirectional checking, generic inference, overload resolution, variance, bounds and constraints.
- Flow analysis: definite assignment, return completeness, exception edges, pattern narrowing and control-flow joins.
- Ownership analysis: move, shared borrow, mutable borrow, lifetime and alias constraints. Any does not bypass these rules.
- Typed HIR: unresolved names/types are prohibited; conversions and dynamic checks must be explicit.
- Backend capability matrix: each type/construct is tracked independently for type checking, lowering, native execution and runtime support.

## Implementation milestones

### M1 — Strict typed scalar core
- Require explicit function parameter and return annotations.
- Infer local scalar types from supported initializers.
- Reject uninferable locals rather than defaulting to Any.
- Reject incompatible reassignment, argument passing and returns.
- Add Any to the type algebra as an explicit opt-in.
- Test Any compatibility, propagation, ownership behavior and backend rejection.

### M2 — Hertz-owned parser for the selected source profile
- Finalize the selected Python-style grammar profile.
- Connect the Rust-owned lexer/parser/AST to the public compiler API.
- Add valid/invalid fixtures for every included grammar production.
- Do not use complete Python 3.14 grammar coverage as a release gate.
- [x] Migrate semantic source lowering to the Hertz-owned AST and remove Ruff parser dependencies. The selected-profile parser fixtures pass; broader grammar-profile conformance remains in progress.

### M3 — Core type-system expansion
- Add unions, optionals, tuples, collections and callable types.
- Implement type narrowing and safe object handling.
- Add scope-aware inference and definite-assignment analysis.
- Reject unsupported operations with stable diagnostics.

### M4 — Generics and structural typing
- Generic classes/functions, type variables, constraints and variance.
- Protocols, TypedDict, Literal, Callable, overloads and selected modern typing forms.
- Define the supported annotation syntax in the Hertz language profile.

### M5 — Runtime and native dynamic values
- Define a versioned runtime representation for Any.
- Specify dynamic operation dispatch, runtime checks, ownership, borrowing, allocation and error propagation.
- Implement native lowering only after ABI and runtime tests pass.

### M6 — Broader language constructs
- Add classes, imports/modules, exceptions, pattern matching, iterators, generators and async only when each has specified static semantics, runtime behavior, ownership rules and conformance tests.

## Definition of done

- Every construct in the versioned Hertz source profile has valid and invalid tests.
- Every accepted AST node has an explicit semantic/type-checking classification.
- No unsupported construct is silently dropped.
- Static typing policy is tested, including Any and uninferable values.
- The compatibility matrix separates parsing, type checking, lowering, native execution and runtime support.
- No claim of full Python syntax or runtime compatibility is made.
