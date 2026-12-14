def parse_input(file_text: str) -> list[str]:
    return [row for row in file_text.splitlines()]


def highest_joltage(battery: list[int]) -> int:
    bat_len = len(battery)
    left = [battery[0]] * bat_len
    right = [battery[-1]] * bat_len
    for i in range(1, bat_len):
        left[i] = max(left[i - 1], battery[i])
    for i in range(bat_len - 2, -1, -1):
        right[i] = max(right[i + 1], battery[i])
    res = 0
    for i in range(bat_len - 1):
        res = max(res, (left[i] * 10) + right[i + 1])
    return res


def part1(lines: list[str]) -> int:
    batteries = [[int(n) for n in line] for line in lines]
    return sum([highest_joltage(x) for x in batteries])


def part2(lines: list[str]) -> int:
    # batteries = [lsit(n) for n in lines]
    pass

if __name__ == "__main__":
    from common.aoc_puzzle_input import read_input

    test_input = parse_input(read_input(__file__, example=True))
    input = parse_input(read_input(__file__))
    assert part1(test_input) == 357
    print(part1(input))
