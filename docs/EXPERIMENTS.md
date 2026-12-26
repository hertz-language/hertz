# First Hertz proof-of-concept experiments

These experiments are the first engineering gates. They should be implemented independently before broad language development.

## Experiment A — Native AOT

Input concept:

```python
def add(a: i64, b: i64) -> i64:
    return a + b
```

Requirements:
- Parse and type-check the function.
- Lower to typed IR.
- Emit a native executable.
- Run without CPython for this pure Hertz-only program.
- Verify result, error diagnostics and debug information.

## Experiment B — Python dependency interoperability

Input concept:

```python
import numpy as np

def main() -> None:
    values = np.array([1, 2, 3])
    print(values * 2)
```

Requirements:
- Native Hertz entry point.
- Initialize embedded CPython.
- Import installed NumPy.
- Preserve Python objects through the bridge.
- Run on a documented supported environment.
- Report that NumPy code runs through its existing Python/native runtime, not automatically as Hertz-native code.

## Experiment C — Python imports Hertz

Requirements:
- Build a Hertz module with an exported function.
- Import it from CPython.
- Call it with supported primitive types.
- Test invalid inputs, exceptions and object lifetime.
- Document platform and ABI constraints.

## Acceptance policy

A prototype succeeds only when its tests pass on a clean environment and source revision is recorded. Performance results must include the benchmark methodology and equivalent reference implementation.
