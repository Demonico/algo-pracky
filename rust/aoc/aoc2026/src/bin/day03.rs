use std::collections::HashSet;
use std::str::Lines;

struct Forest {
    trees: HashSet<(i32, i32)>,
    height: i32,
    width: i32,
}

fn find_trees(grid: &[&str]) -> Forest {
    let trees = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.bytes()
                .enumerate()
                .filter(|&(_, b)| b == b'#')
                .map(move |(c, _)| (r as i32, c as i32))
        })
        .collect();
    Forest {
        height: grid.len() as i32,
        width: grid[0].len() as i32,
        trees,
    }
}

fn part1(forest: &Forest) -> usize {
    let has = |r, c| forest.trees.contains(&(r, c));
    forest
        .trees
        .iter()
        .map(|&(r, c)| {
            let limit = (forest.height - r).min(forest.width - c);
            (1..limit)
                .filter(|&d| has(r, c + d) && has(r + d, c) && has(r + d, c + d))
                .count()
        })
        .sum()
}

fn part2(forest: &Forest) -> usize {
    let trees: Vec<(i32, i32)> = forest.trees.iter().copied().collect();
    let mut diagonals = 0;
    for (i, &(r1, c1)) in trees.iter().enumerate() {
        for &(r2, c2) in &trees[i + 1..] {
            let (dr, dc) = (r2 - r1, c2 - c1);
            if (dr + dc) % 2 != 0 {
                continue; // other corners would land between grid points
            }
            let a = ((r1 + r2 - dc) / 2, (c1 + c2 + dr) / 2);
            let b = ((r1 + r2 + dc) / 2, (c1 + c2 - dr) / 2);
            if forest.trees.contains(&a) && forest.trees.contains(&b) {
                diagonals += 1;
            }
        }
    }
    diagonals / 2 // each square is found once per diagonal
}

fn main() -> std::io::Result<()> {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day03.txt"));
    let mut lines = file.lines();
    let input = parse_input(&mut lines);
    let forest: Forest = find_trees(&input);
    println!("{}", part1(&forest));
    println!("{}", part2(&forest));
    Ok(())
}

fn parse_input<'a>(lines: &mut Lines<'a>) -> Vec<&'a str> {
    lines.take_while(|line| !line.trim().is_empty()).collect()
}
#[cfg(test)]
mod tests {
    use super::*;

    struct Example<'a> {
        expected: usize,
        grid: Vec<&'a str>,
    }

    fn parse_examples(text: &str) -> Vec<Example<'_>> {
        let mut examples = Vec::new();
        let mut lines = text.lines();

        while let Some(first) = lines.next() {
            if first.trim().is_empty() {
                continue;
            }
            let expected = first.trim().parse().expect("expected count");
            let grid = parse_input(&mut lines);

            examples.push(Example { expected, grid });
        }

        examples
    }

    fn check(text: &str, solve: fn(&Forest) -> usize) {
        let examples = parse_examples(text);
        assert!(!examples.is_empty(), "no examples found");

        for (i, Example { expected, grid }) in examples.into_iter().enumerate() {
            assert_eq!(solve(&find_trees(&grid)), expected, "example {i}");
        }
    }

    #[test]
    fn test_part1_examples() {
        check(
            include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day03_example.txt")),
            part1,
        );
    }

    #[test]
    fn test_part2_examples() {
        check(
            include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day03_example2.txt")),
            part2,
        );
    }
}
