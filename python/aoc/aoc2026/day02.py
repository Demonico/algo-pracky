import sys
from collections import Counter

COLORS = "roygbv"
COLOR_MAX = "rvbgyo"

def part1(input: str) -> int:
    dist = 0
    program = "r"
    program += input

    for i in range(1, len(program)):
        # get current and previous chars
        cur, pre = program[i], program[i - 1]
        # find current and previous way points
        cway, pway = COLORS.find(cur), COLORS.find(pre)
        step = cway - pway
        dist  += step if step > 0 else step + 6

    return dist

def part2(input: str) -> int:
    freq = Counter(input)
    dist = 0
    max_order = ""
    for char in COLOR_MAX:
        count = freq[char]
        if count > 0:
            max_order += char
            dist += (count - 1) * 6
    return dist + part1(max_order)

if __name__ == "__main__":
    data = sys.stdin.read()
    print(part1(data))
    print(part2(data))