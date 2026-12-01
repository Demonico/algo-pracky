use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

fn part1(input: &str) -> u64 {
    let nums: Vec<u64> = input.lines().map(|line| line.parse().unwrap()).collect();
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }
    let mut heap: BinaryHeap<(usize, u64)> = counts
        .into_iter()
        .map(|(value, count)| (count, value))
        .collect();
    let top: Vec<u64> = std::iter::from_fn(|| heap.pop().map(|(_, value)| value))
        .take(3)
        .collect();
    top.iter().product()
}

fn part2(input: &str) -> u64 {
    let nums: Vec<u64> = input.lines().map(|line| line.parse().unwrap()).collect();
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }
    let mut heap: BinaryHeap<Reverse<(usize, u64)>> = counts
        .into_iter()
        .map(|(value, count)| Reverse((count, value)))
        .collect();
    let bottom: Vec<u64> = std::iter::from_fn(|| heap.pop().map(|Reverse((_, value))| value))
        .take(3)
        .collect();
    bottom.iter().product()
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

    const SAMPLE_INPUT: &str = include_str!("../../../../../inputs/aoc/2026/day01_example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE_INPUT), 186276);
    }
}
