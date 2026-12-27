# Hertz prototype language 0.0.1

This document describes the implemented subset, not the full product proposal.

## Source and formatting

Source files use `.hz`. Blocks use four spaces per indentation level; tabs are rejected. Blank lines and `#` comments are accepted. Statements are line-oriented.

## Functions

```hertz
fn add(a: i32, b: i32) -> i32:
    return a + b

fn main() -> i32:
    print(add(2, 3))
    return 0
```

`main` is required and takes no parameters. Return types may be `i32`, `i64`, `bool`, `str`, `None` or `unit`; omitted return type means `None`. Parameters require explicit types.

## Statements

```hertz
let count: i32 = 0
count = count + 1
print(count)
if count == 1:
    print("one")
else:
    print("many")
while count < 3:
    count = count + 1
return 0
```

Locals require explicit types. Re-declaration in the same function environment is rejected. Assignment requires an existing local and preserves its type.

## Expressions and types

Integer literals are signed 64-bit values; assigning to `i32` checks range. Arithmetic supports `+ - * / %`; comparisons support `== != < <= > >=`. Boolean equality and string concatenation with `+` are supported. Strings support single/double quotes and basic escapes (`\\n`, `\\t`, `\\\\`, escaped quote).

There are no implicit string/boolean conversions. Overflow and division by zero are runtime errors. Conditions must be boolean. Functions are call-by-value and recursion is limited to 128 active calls; loops are limited to one million iterations per loop execution.

## CLI

- `hertz check file.hz`: lexes and parses and checks the required `main` declaration.
- `hertz run file.hz`: interprets the program.
- `hertz status`: reports implementation boundaries.

Type checks currently occur when declarations, assignments, arguments and return values execute. This release does not contain a complete ahead-of-time static type checker; consequently a type error in an unexecuted branch may not be detected by `check`.

## Unsupported constructs

Imports, modules, classes, collections, floats, unary operators other than numeric negation, logical operators, `for`, exceptions, closures, async, macros and Python source are unsupported.
