type Mainboard = Vec<Vec<u8>>;

fn parse_mainboard(file: &str) -> Mainboard {
    todo!()
}

fn repair() {
    todo!()
}

fn print_board() {
    todo!()
}

fn solve(mainboard: &Mainboard) -> i64 {
    todo!()
}

fn main() {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day09.txt"));
    let mainboard = parse_mainboard(&file);
    let part1 = solve(&mainboard);
    println!("{part1:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT_DIR: &str = env!("AOC_INPUT_DIR");

    fn read_file(name: &str) -> String {
        std::fs::read_to_string(format!("{INPUT_DIR}/2026/{name}"))
            .unwrap_or_else(|e| panic!("could not read {name}: {e}"))
    }

    fn parse_examples(text: &str) -> Vec<(Mainboard, i64)> {
        text.trim()
            .split("\n\n")
            .map(|block| {
                let (grid_part, expected) = block.rsplit_once('\n').unwrap();
                let grid = grid_part.lines().map(|l| l.bytes().collect()).collect();
                (grid, expected.trim().parse().unwrap())
            })
            .collect()
    }

    #[test]
    fn test_part1() {
        let file = read_file("day09_example.txt");
        let examples = parse_examples(&file);
        for (grid, expected) in examples {
            assert_eq!(solve(&grid), expected)
        }
    }
}