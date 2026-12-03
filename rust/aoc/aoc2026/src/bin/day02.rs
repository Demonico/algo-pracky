const COLORS: &str = "roygbv";
const MAXIMIZING_ORDER: &str = "rvbgyo";

fn position(color: char) -> u32 {
    COLORS.find(color).expect("unknown color") as u32
}

fn part1(input: &str) -> u32 {
    let previous = std::iter::once('r').chain(input.chars());
    previous
        .zip(input.chars())
        .map(|(from, to)| (position(to) + 5 - position(from)) % 6 + 1)
        .sum()
}

fn part2(input: &str) -> u32 {
    let mut colors: Vec<char> = input.chars().collect();
    colors.sort_by_key(|&color| MAXIMIZING_ORDER.find(color));
    part1(&String::from_iter(colors))
}

fn main() -> std::io::Result<()> {
    let input: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day02.txt"));
    println!("{}", part1(&input));
    println!("{}", part2(&input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_examples() {
        let cases = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (input, expected) in cases {
            assert_eq!(part1(input), expected, "failed for input {input:?}");
        }
    }

    #[test]
    fn test_part2_examples() {
        let cases = [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (input, expected) in cases {
            assert_eq!(part2(input), expected, "failed for input {input:?}");
        }
    }
}
