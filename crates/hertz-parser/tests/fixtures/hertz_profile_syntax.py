def add(left: int, right: int) -> int:
    result = left + right
    return result


def main() -> int:
    answer = add(20, 22)
    if answer == 42:
        return answer
    else:
        return 0
