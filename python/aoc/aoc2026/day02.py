
COLORS = "roygbv";
COLOR_MAX = "rvbgyo";

def part1(input: str) -> int:
    dist = 0
    program = 'r' + input
    for i in range(1, len(program)):
        # get current and previous chars
        cur, pre = program[i], program[i - 1]
        # find current and previous way points
        cway, pway = COLORS.find(cur), COLORS.find(pre)
        step = cway - pway
        dist  += step if step > 0 else step + 6

    return dist

def part2(input: str) -> int:
    pass

if __name__ == "__main__":

    print(part1(input))


    # print(part2(input))