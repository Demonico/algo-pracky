import pytest
from aoc2026.day02 import part1, part2


@pytest.mark.parametrize("program, expected", [
    ("obbvb", 16),
    ("roygbv", 11),
    ("vbgyor", 30),
    ("vvvvvv", 35),
])
def test_part1_examples(program, expected):
    assert part1(program) == expected


@pytest.mark.parametrize("program, expected", [
    ("vrvbvg", 33),
    ("groovyyoyo", 55),
    ("roygbvroygbvroygbv", 103),
])
def test_part2_examples(program, expected):
    assert part2(program) == expected
