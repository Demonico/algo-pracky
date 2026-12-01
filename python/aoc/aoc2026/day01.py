import sys
import math
import heapq
from collections import Counter

def part1(data: str) -> int:
    nums = [int(x) for x in data.splitlines()]
    counts = Counter(nums)
    heap = [(count, value) for value, count in counts.items()]
    return math.prod(value for _, value in heapq.nlargest(3, heap))

def part2(data: str) -> int:
    nums = [int(x) for x in data.splitlines()]
    counts = Counter(nums)
    heap = [(count, value) for value, count in counts.items()]
    return math.prod(value for _, value in heapq.nsmallest(3, heap))

if __name__ == "__main__":
    data = sys.stdin.read()
    print(part1(data))
    print(part2(data))