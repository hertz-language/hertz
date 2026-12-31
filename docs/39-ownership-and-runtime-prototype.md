# Hertz Ownership and Runtime Prototype

**Status: Prototype.** This document records the first implemented ownership-analysis and runtime-value slice. It is not a claim that the complete borrow checker, runtime ABI, object model or generated-code runtime is finished.

## Fixed language constraints

- Hertz source uses Python syntax. Ownership does not introduce ampersand, asterisk, move keyword, braces, or other Rust syntax into Hertz programs.
- Python grammar acceptance, Hertz semantic acceptance and runtime behavior are separate compatibility dimensions.
- Hertz uses Rust-inspired ownership and borrowing semantics. Rust is the implementation language; ownership is a Hertz language rule.
- Generated Hertz programs must not fall back to CPython.

## Initial ownership rules implemented

The current typed semantic IR ownership pass applies these rules:

1. Each binding owns its non-Copy value.
2. None, bool, int, float, function values and recursively Copy tuples/unions/optionals are Copy in this prototype.
3. str, bytes, list, set, dict and named object values are non-Copy.
4. Reading a non-Copy name in a value position moves the value from that binding.
5. Using a moved binding is rejected with HRT2201 until the binding is reinitialized.
6. Assignment to a moved binding reinitializes it. Replacing an existing value drops the previous Rust-owned value.
7. User-defined function arguments are ownership-taking in this prototype.
8. Comparisons and built-in conversion/print calls borrow their arguments.
9. Lexical scopes are tracked independently, so a shadowing local cannot overwrite the ownership state of an outer binding.
10. Branches conservatively join ownership states. A value is considered moved after a branch if any continuing path may have moved it on a continuing path.
11. Loop analysis conservatively propagates moves from the loop body while discarding loop-local bindings at scope exit.

These are initial rules, not a complete Rust-equivalent borrow checker.

## Runtime value prototype

The hertz-runtime crate currently provides an internal Rust-owned Value enum for:

- None, bool, signed 64-bit int, float, str and bytes.
- List, tuple and string-keyed dictionary.
- Truthiness, repr/str formatting, owned addition, list borrowing/mutation, Unicode-scalar string indexing and byte indexing.
- Runtime type/index/overflow errors.

Value intentionally does not implement Clone. List/dictionary inspection uses shared references; mutation requires an exclusive mutable reference; consuming conversions take ownership.

## Explicit limitations

Not yet implemented:

- Complete shared-borrow and mutable-borrow analysis in Hertz source. The current partial checker tracks local loans conservatively and rejects selected conflicts.
- NLL lifetime inference, complete lifetime escape checking and full CFG-sensitive conflict diagnostics.
- Native borrowed-parameter ABI and runtime linking; MIR supports imported external-root parameter loans and caller loan retention, but native passing remains unsupported.
- Partial moves of fields/elements and field-sensitive ownership.
- Closure capture ownership, iterator/generator lifetime rules and async suspension safety.
- Ownership-aware MIR instructions, runtime ABI, generated-code integration and unwind/drop glue.
- A stable C/native extension ABI, object headers, GC-free shared ownership primitives or thread-safety contract.
- Full Python numeric/string/bytes/container semantics; integers in the current runtime prototype are signed 64-bit.
- General hashable dictionary keys, sets, arbitrary-precision integers and the full built-in function set.

## Verification

The prototype is covered by unit tests in hertz-semantic and hertz-runtime. Passing those tests validates only the implemented subset. The runtime crate is not yet wired into Cranelift-generated programs and must not be advertised as a production runtime.

## Source borrow annotation update — 2026-12-31

The parser and semantic type algebra now recognize `Borrow[T]` and `MutableBorrow[T]` in Python-style annotations, including nested supported generic forms. This is a type-representation increment only: source-level borrow creation/propagation, complete conflict and lifetime analysis, NLL, drop elaboration and Cranelift borrowed-parameter ABI integration remain incomplete. The backend rejects these reference types explicitly rather than treating them as ordinary scalar values.


## Source borrow-expression and reference MIR update — 2026-12-31

The semantic IR now represents explicit `borrow(owner)` and `borrow_mut(owner)` expressions, checks that a reference local's annotation and referent type/capability match, rejects implicit conversions, unknown owners and borrowed returns. Borrowed function parameters are accepted in semantic signatures and imported into MIR as synthetic external-root loans; callers may pass an existing reference local or a direct borrow expression. Native ABI transfer remains unsupported. MIR now includes `CreateReference`, `CopyReference`, `MoveReference` and `ReferenceBinding`, with a reference-local dataflow verifier; unit tests cover loan identity, shared copy, mutable move invalidation and reference initialization. Source-to-MIR lowering now emits `CreateReference` for typed local initializers using `borrow(owner)` or `borrow_mut(owner)` when the owner is a named local and the reference annotation matches exactly. Direct reference-local copies/moves and assignments lower to explicit transfer instructions. Reads of known reference locals lower to `ReferenceRead`, preserving the loan ID and capability through MIR; the verifier checks the binding and active loan. The semantic ownership pass tracks source-created loans conservatively and rejects selected incompatible borrows and owner accesses. Named-local dereferencing, call-boundary loan retention and initial NLL are implemented in MIR; projected referent access, full region inference, complete escape analysis, CFG drop elaboration and native ownership ABI remain incomplete.
