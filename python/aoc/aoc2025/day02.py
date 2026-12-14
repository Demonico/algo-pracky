import time

def read_input(file_name:str) -> list[str]:
    lines = ''
    with open(file_name) as f:
        lines = f.read()
    return lines.split(",")

def twice(num: int) -> bool:
    num_str = str(num)
    num_len = len(num_str)
    if num_len % 2 != 0:
        return False
    half = num_len // 2
    for i in range(half):
        if num_str[i] != num_str[i+half]:
            return False
    return True

def puzzle_one_sol(rngs: list[str]) -> int:
    invalid = 0
    for rng in rngs:
        low, nigh = rng.split("-")
        low, high = int(low), int(nigh)
        for n in range(low, high+1):
            invalid += n if twice(n) else 0

    return invalid

def merge_intervals(intervals: list[list[int]]) -> list[list[int]]:
    intervals.sort()
    def overlap(a, b):
        return not (b[1] < a[0] or a[1] < b[0])

    res = []
    for interval in intervals:
        if not res or not overlap(res[-1], interval):
            res.append(interval)
        else:
            res[-1][1] = max(res[-1][1], interval[1])
    return res

def generate_invalid(high: int) -> set[int]:
    res = set()
    high_len = len(str(high))
    max_len = 10 ** (high_len // 2)
    for base in range(1, max_len):
        str_base = str(base)
        cur = str_base * 2
        while len(cur) <= high_len:
            res.add(int(cur))
            cur += str_base
    return res

def puzzle_two_sol(rngs: list[str]) -> int:
    intervals = [[int(n) for n in x.split("-")] for x in rngs]
    merged = merge_intervals(intervals)

    invalid = 0
    high = merged[-1][1]
    invalid_set = generate_invalid(high)

    for num in invalid_set:
        for start, end in merged:
            if num < start:
                break
            if start <= num <= end:
                invalid += num

    return invalid


if __name__ == "__main__":
    ranges = read_input("../input/day02.txt")
    test_ranges = read_input("../test_input/day02.txt")
    print(puzzle_one_sol(ranges)) # 53420042388
    start_time = time.time()
    print(puzzle_two_sol(ranges)) # 69553832684
    end_time = time.time()
    elapsed = end_time - start_time
    print(f"Time taken: {elapsed:.6f} seconds")