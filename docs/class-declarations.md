# Hertz class declaration profile — v0.0.6 foundation

The first class semantic increment is intentionally declaration-level. The public API is `hertz_semantic::classes::analyze_class_declarations`; `hz classes FILE.hz` exposes the validation and signature inventory. `hz check FILE.hz` also validates class declarations and their supported method bodies alongside top-level functions. Raw semantic HIR lowering still rejects classes because the class model is not yet represented in the shared HIR/MIR pipeline.

## Accepted declarations

- A class has no base classes, decorators, generic parameters or metaclass keywords.
- Fields use explicit supported annotations, for example `balance: int`, `tags: list[str]`, `lookup: dict[str, int]`, or another declared class name. Class names are collected before member validation, so forward and mutually-referential nominal annotations are accepted.
- Declared class names can also be used in top-level function parameter/return annotations and local variable annotations during `hz check`. Unknown nominal names are rejected. This is nominal type annotation support only; it does not construct or access instances.
- Field initializers are rejected in this increment. Field initialization is intended to move into `__init__`, but generated constructor execution is not implemented.
- Instance methods require `self` as the first un-defaulted positional-or-keyword parameter. `self` is assigned the nominal type `Named[ClassName]` in the declaration model.
- All other method parameters and return types require supported explicit annotations.
- `__init__` must declare `-> None`.
- Duplicate class declarations and duplicate field/method names are rejected.

## Diagnostics

| Code | Meaning |
|---|---|
| HRT2300 | Duplicate class declaration |
| HRT2301 | Unsupported class feature or member |
| HRT2302 | Invalid field target or annotation |
| HRT2303 | Field initializer not supported |
| HRT2305 | Duplicate class member |
| HRT2306 | Unsupported method syntax |
| HRT2307 | Missing/invalid `self` parameter |
| HRT2308 | Unsupported or untyped method parameter |
| HRT2309 | Missing/unsupported method return annotation |
| HRT2310 | `__init__` return type must be `None` |
| HRT2311 | Method body cannot be lowered or fails semantic type checking |

## Explicitly not implemented

This declaration model type-checks supported method-body expressions and nominal class annotations, but does not type-check field access or validate definite field initialization. It does not lower `self.field`, construct instances, invoke methods, allocate or destroy objects, perform inheritance, or generate native object code. `hz classes` is a declaration inspection/validation command, not proof that class programs compile or execute. These features remain separate v0.0.6 acceptance work.
