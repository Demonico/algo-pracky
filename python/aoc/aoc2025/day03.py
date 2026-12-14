def read_input(path: str) -> list[str]:
    res = []
    with open(path) as f:
        for line in f:
            res.append(line.strip())
    return res

def highest_joltage(battery: list[int]) -> int:
    bat_len = len(battery)
    left = [battery[0]] * bat_len
    right = [battery[-1]] * bat_len
    for i in range(1, bat_len):
        left[i] = max(left[i-1], battery[i])
    for i in range(bat_len-2, -1, -1):
        right[i] = max(right[i+1], battery[i])
    res = 0
    for i in range(bat_len-1):
        res= max(res, (left[i]*10) + right[i+1])
    return res

def puzzle_one_sol(jolt_list: list[str]) -> int:
    batteries = [[int(n) for n in x] for x in jolt_list]

    joltage = 0
    for battery in batteries:
        jolt = highest_joltage(battery)
        joltage += jolt

    return joltage

if __name__ == "__main__":
    test_input = read_input("../test_input/day03.txt")
    input = read_input("../input/day03.txt")
    print(puzzle_one_sol(input))