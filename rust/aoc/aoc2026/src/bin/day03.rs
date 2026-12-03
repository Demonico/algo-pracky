use std::collections::HashSet;
use std::str::Lines;

struct Forest {
    trees: HashSet<(i32, i32)>,
    height: i32,
    width: i32,
}

fn find_trees(input: Vec<&str>) -> Forest {
    let mut trees: HashSet<(i32, i32)> = HashSet::new();
    let height = input.len() as i32;
    let width = input[0].len() as i32;
    for (i, row) in input.iter().enumerate() {
        for (j, b) in row.as_bytes().iter().enumerate() {
            if *b == b'#' {
                trees.insert((i as i32, j as i32));
            }
        }
    }
    Forest {
        height,
        width,
        trees,
    }
}

fn part1(forest: &Forest) -> i32 {
    let Forest {
        trees,
        height,
        width,
    } = forest;
    let mut count = 0;

    for (row, col) in trees.iter() {
        // look for successively further distances for trees
        let mut dist = 1;
        while row + dist < *height && col + dist < *width {
            let right = (*row, col + dist);
            let down = (row + dist, *col);
            let diag = (row + dist, col + dist);
            if trees.contains(&right) && trees.contains(&down) && trees.contains(&diag) {
                count += 1;
            }
            dist += 1
        }
    }
    count
}

fn in_bounds(point: &(i32, i32), bounds: &(i32, i32)) -> bool {
    0 <= point.0 && point.0 < bounds.0 && 0 <= point.1 && point.1 < bounds.1
}

fn part2(forest: &Forest) -> i32 {
    let Forest {
        trees,
        height,
        width,
    } = forest;

    let mut count = 0;
    let items: Vec<&(i32, i32)> = trees.iter().collect();

    for i in 0..items.len() {
        for j in (i + 1)..items.len() {
            let (mut a, mut b) = (items[i], items[j]);
            if b < a {
                (a, b) = (b, a);
            }
            let ((x1, y1), (x2, y2)) = (a, b);
            let dx = x2 - x1;
            let dy = y2 - y1;
            if (dx - dy) % 2 != 0 {
                continue; // corners would land between grid points
            }
            let c = ((x1 + x2 - (y2 - y1)) / 2, (y1 + y2 + (x2 - x1)) / 2);
            let d = ((x1 + x2 + (y2 - y1)) / 2, (y1 + y2 - (x2 - x1)) / 2);
            if *a < c
                && *a < d
                && in_bounds(&c, &(*height, *width))
                && in_bounds(&d, &(*height, *width))
                && trees.contains(&c)
                && trees.contains(&d)
            {
                count += 1
            }
        }
    }

    count
}

fn main() -> std::io::Result<()> {
    let text = std::io::read_to_string(std::io::stdin())?;
    let mut lines = text.lines();
    let input = parse_input(&mut lines);
    let forest: Forest = find_trees(input);
    println!("{}", part1(&forest));
    println!("{}", part2(&forest));
    Ok(())
}

fn parse_input<'a>(lines: &mut Lines<'a>) -> Vec<&'a str> {
    lines.take_while(|line| !line.trim().is_empty()).collect()
}

#[cfg(test)]
struct Example<'a> {
    expected: i32,
    grid: Vec<&'a str>,
}

#[cfg(test)]
fn parse_examples(text: &str) -> Vec<Example<'_>> {
    let mut examples = Vec::new();
    let mut lines = text.lines();

    while let Some(first) = lines.next() {
        if first.trim().is_empty() {
            continue;
        }
        let expected = first.trim().parse::<usize>().expect("expected count") as i32;
        let grid: Vec<&str> = parse_input(&mut lines);

        examples.push(Example { expected, grid });
    }

    examples
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_part1_examples() {
        const INPUT: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day03_example.txt"));
        let examples = parse_examples(INPUT);
        for Example { expected, grid } in examples {
            let forest: Forest = find_trees(grid);
            assert_eq!(part1(&forest), expected)
        }
    }

    #[test]
    fn test_part2_examples() {
        const INPUT: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day03_example2.txt"));
        let examples = parse_examples(INPUT);
        for Example { expected, grid } in examples {
            let forest: Forest = find_trees(grid);
            assert_eq!(part2(&forest), expected)
        }
    }
}
