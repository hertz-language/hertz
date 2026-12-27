from __future__ import annotations

import asyncio
from collections.abc import AsyncIterator, Iterator

type Vector[T] = list[T]
type Pair = tuple[int, int]

@decorator(config={"enabled": True})
def generic_identity[T = int](value: T, /, *, fallback: T | None = None) -> T:
    selected = value if fallback is None else fallback
    return selected

class Box[T]:
    def __init__(self, value: T) -> None:
        self.value = value

    def get(self) -> T:
        return self.value

async def async_values() -> AsyncIterator[int]:
    async with manager() as resource:
        async for item in resource:
            yield item


def comprehensions(values: list[int]) -> tuple[object, ...]:
    squares = [value * value for value in values if value > 0]
    mapping = {value: str(value) for value in values}
    unique = {value for value in values}
    generator = (value for value in values)
    return squares, mapping, unique, generator


def modern_strings(name: str) -> tuple[str, str]:
    formatted = f"Hello {name!r:>10}"
    templated = t"Hello {name}"
    return formatted, templated


def control_flow(flag: bool, value: int) -> int:
    result = 0
    if flag and (captured := value) > 0:
        result = captured
    elif value == 0:
        result = 1
    else:
        result = -1
    while result < 0:
        result += 1
    for item in range(3):
        result += item
    match result:
        case 0:
            result = 10
        case int(number) if number > 0:
            result = number
        case _:
            result = 0
    return result


def exception_groups() -> None:
    try:
        operation()
    except* ValueError as errors:
        handle(errors)
    finally:
        cleanup()


def annotations_and_unpacking(data: dict[str, int]) -> None:
    first, *middle, last = data.items()
    assert first is not None
    del middle
    global global_value
    global_value = last
