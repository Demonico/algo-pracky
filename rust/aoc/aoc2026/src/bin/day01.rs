use std::collections::HashMap;

fn ranked_by_count(input: &str) -> Vec<u64> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        let num = line.trim().parse().expect("line should be a number");
        *counts.entry(num).or_default() += 1;
    }

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(value, count)| (count, value));
    ranked.into_iter().map(|(value, _)| value).collect()
}

fn part1(input: &str) -> u64 {
    ranked_by_count(input).iter().rev().take(3).product()
}

fn part2(input: &str) -> u64 {
    ranked_by_count(input).iter().take(3).product()
}

fn main() -> std::io::Result<()> {
    let input: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day01.txt"));
    println!("{}", part1(&input));
    println!("{}", part2(&input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE_INPUT: &str =
        include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day01_example.txt"));

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE_INPUT), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE_INPUT), 193050);
    }
}
