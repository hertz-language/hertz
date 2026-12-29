# Typed Semantic IR to MIR Lowering

## Scope

`crates/hertz-mir` exports `lower_module`, which consumes a successfully checked semantic module and its checked function signatures. The lowerer is complete for the currently documented typed semantic-IR subset; this is not a claim of complete Python or Hertz language coverage.

## Represented MIR data

- Function signatures preserve parameter and return types.
- Local slots carry a stable `LocalId`, name, static type and optional parameter index.
- Literal instructions represent `None`, `bool`, `int`, IEEE-754 binary64 float bit patterns and `str`.
- `LoadLocal` and `StoreLocal` represent typed local-slot access.
- Binary and unary instructions retain their semantic operators and result types.
- Compare instructions retain the comparison operator and produce `bool`.
- Call instructions preserve callee identity, argument value IDs and return type.
- Basic blocks contain typed instructions and exactly one terminator.
- Branch and jump terminators model `if`/`else` and loop control flow.

## Lowered semantic subset

- Function parameters, typed local declarations, local reads and assignments.
- `None`, `bool`, `int`, float and string literal payloads.
- Binary and unary operations represented by the semantic IR.
- Scalar comparisons and direct calls to checked functions and recognized builtins.
- Return statements and implicit `None` returns.
- `if`/`else` control flow, branch-local scopes and merge blocks.
- `while` loops with header, body, exit blocks and back-edges.
- Short-circuit `and` / `or` expressions using branch blocks and typed temporary local slots.

Unsupported constructs return structured `HRT31xx` diagnostics. They are never silently omitted. MIR representation does not imply backend support: float is now supported by the Cranelift F64 ABI, while string and other runtime-backed values remain unavailable to native emission.

## MIR value and control-flow contract

MIR uses function-unique numeric SSA identifiers, but SSA values are **block-local**: a value may only be used later in the same basic block after its definition. Cross-block mutable state is carried through explicitly typed local slots. This design does not require phi nodes or cross-block SSA dominance analysis. The verifier rejects duplicate function-wide value identifiers, undefined or use-before-definition values, duplicate block/local identifiers, malformed signatures and instructions, invalid branch targets, and blocks unreachable from the function entry. Loop back-edges are valid.

## Verifier and backend gate

The verifier checks:

- Unique function, block, local and function-wide SSA identifiers.
- Parameter locals and function signatures.
- Literal type/payload consistency.
- Local load/store references and type agreement.
- Definition-before-use and block-local value use.
- Binary operator/result type and unary operand/result type consistency.
- Comparison operand compatibility and `bool` result.
- Direct call argument/return signatures and recognized builtin signatures.
- Return type consistency, boolean branch conditions and valid branch targets.
- Reachability of every declared block from the entry block.

Both public source-to-object entrypoints lower and verify MIR. The private MIR-to-object backend verifies the module again immediately before Cranelift emission. Invalid MIR cannot be emitted as a native object.

## Native backend boundary

The Cranelift backend emits `int`, `bool` and IEEE-754 binary64 `float` values. Float literals use F64 constants; parameters, returns and locals use F64; arithmetic supports add, subtract, multiply and true division; unary negation and scalar comparisons are emitted. Float comparison uses IEEE ordered relational behavior and unordered `!=` behavior for NaN. Strings and other runtime-backed values are not natively emitted.

## Verification

Run:

~~~sh
cargo fmt --all -- --check
cargo clippy -p hertz-mir --all-targets -- -D warnings
cargo test -p hertz-mir
~~~

The MIR suite covers straight-line lowering, float payload preservation, direct calls, `if`/`else`, `while`, short-circuit booleans, verifier type/signature failures, cross-block duplicate SSA IDs, unreachable blocks and valid loop back-edges.

## Explicitly deferred

- Expression-level source spans and source maps through every MIR instruction and backend diagnostic.
- Runtime-aware MIR instructions, ownership/drop operations and runtime ABI.
- General Python/Hertz semantics outside the documented subset.
- MIR serialization/dumps, property-based generation and fuzz testing.
