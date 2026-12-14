
def read_input(file_name:str) -> list[str]:
    instructions = []
    with open(file_name) as f:
        for line in f:
            instructions.append(line.strip())

    return instructions

def split_instructions(line: str) -> int:
    sign = line[0]
    num = int(line[1:])
    return num if sign == "R" else -1 * num

def puzzle_one_sol(nums: list[int]) -> int:
    """
     counts the number of times the dial stops at 0
    """

    cur = 50
    counter = 0
    for n in nums:
        nxt = cur + n
        cur = nxt % 100
        counter += 1 if cur == 0 else 0

    return counter


def puzzle_two_sol(nums: list[int]) -> int:
    """
    counts the number of times the dial touches 0
    i.e., the times it stops at 0 and times it passed 0
    """

    cur = 50
    counter = 0
    for n in nums:
        nxt = cur + n
        if n > 0:
            counter += nxt // 100 - cur // 100
        elif n < 0:
            counter += (cur - 1) // 100 - (nxt - 1) // 100

        cur = nxt % 100
        # print(n, cur, counter)

    return counter

if __name__ == "__main__":
    lines = read_input("../input/day01.txt")
    moves = [split_instructions(x) for x in lines]

    print(puzzle_one_sol(moves))
    print(puzzle_two_sol(moves))