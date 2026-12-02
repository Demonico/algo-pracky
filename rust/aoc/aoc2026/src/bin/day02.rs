const COLORS: &str = "roygbv";
const COLOR_MAX: &str = "rvbgyo";

fn part1(input: &str) -> i32 {
    let mut dist: i32 = 0;
    let start = input.chars().nth(0).unwrap();
    dist += if start == 'r' {
        6
    } else {
        COLORS.find(start).unwrap() as i32
    };

    for (curr, next) in input.chars().zip(input.chars().skip(1)) {
        let current_position = COLORS.find(curr).unwrap() as i32;
        let next_position = COLORS.find(next).unwrap() as i32;
        let next_step = next_position - current_position;
        dist += if next_step > 0 {
            next_step
        } else {
            next_step + 6
        };
    }

    dist
}

fn part2(input: &str) -> i32 {
    let mut freq = [0; COLORS.len()];
    for char in input.chars() {
        freq[COLORS.find(char).unwrap()] += 1;
    }
    let mut dist: i32 = 0;
    let mut max_order = String::new();
    for char in COLOR_MAX.chars() {
        let count = freq[COLORS.find(char).unwrap()];
        if count > 0 {
            max_order.push_str(&char.to_string());
            dist += (count - 1) * 6;
        }
    }
    dist + part1(&max_order)
}

fn main() -> std::io::Result<()> {
    let input = std::io::read_to_string(std::io::stdin())?;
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
