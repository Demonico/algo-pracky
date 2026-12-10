use std::collections::VecDeque;

const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;

const VERTICAL: u8 = N | S;
const HORIZONTAL: u8 = E | W;
const F: u8 = S | E;
const SEVEN: u8 = S | W;
const L: u8 = N | E;
const J: u8 = N | W;

struct Board {
    rows: usize,
    cols: usize,
    wall: Vec<bool>, // flat, index = r * cols + c
    yes: Vec<u8>,
    no: Vec<u8>,
}

impl Board {
    // Index of the neighbor in direction `dir`, or None if it falls off the board.
    fn neighbor(&self, i: usize, dir: u8) -> Option<usize> {
        let (r, c) = (i / self.cols, i % self.cols);
        match dir {
            N => r.checked_sub(1).map(|r| r * self.cols + c),
            S => (r + 1 < self.rows).then(|| (r + 1) * self.cols + c),
            W => c.checked_sub(1).map(|c| r * self.cols + c),
            E => (c + 1 < self.cols).then(|| r * self.cols + c + 1),
            _ => unreachable!(),
        }
    }

    // Record that side `dir` of cell `i` is connected (`connected = true`) or not.
    // Writes both cells that share the edge. Returns true if either cell changed.
    fn set_edge(&mut self, i: usize, dir: u8, connected: bool) -> bool {
        let other = self.neighbor(i, dir);
        let masks = if connected { &mut self.yes } else { &mut self.no };

        let changed = masks[i] & dir == 0
            || other.is_some_and(|j| masks[j] & opposite(dir) == 0);

        masks[i] |= dir;
        if let Some(j) = other {
            masks[j] |= opposite(dir);
        }
        changed
    }

    // Mark everything the raw input already tells us.
    fn seed(&mut self) {
        for i in 0..self.wall.len() {
            for dir in [N, E, S, W] {
                if self.wall[i] || self.neighbor(i, dir).is_none() {
                    self.set_edge(i, dir, false);
                } else if self.yes[i] & dir != 0 {
                    self.set_edge(i, dir, true);
                }
            }
        }
    }

    // Apply the two rules until nothing changes.
    //   2 yes sides: every other side is no.
    //   2 no sides: every other side is yes.
    // Walls never match either rule, since all four of their sides are no.
    fn propagate(&mut self) {
        let mut queue: VecDeque<usize> = (0..self.wall.len()).collect();

        while let Some(i) = queue.pop_front() {
            let forced = match (self.yes[i].count_ones(), self.no[i].count_ones()) {
                (2, _) => Some((self.yes[i], false)),
                (_, 2) => Some((self.no[i], true)),
                _ => None,
            };
            let Some((known, value)) = forced else { continue };

            for dir in [N, E, S, W] {
                if known & dir == 0 && self.set_edge(i, dir, value) {
                    if let Some(j) = self.neighbor(i, dir) {
                        queue.push_back(j);
                    }
                }
            }
        }
    }

    // Total print time of every cell whose shape is known.
    fn print_time(&self) -> u64 {
        (0..self.wall.len())
            .map(|i| {
                let base = match self.yes[i] {
                    VERTICAL => 2,
                    HORIZONTAL => 3,
                    F => 5,
                    SEVEN => 7,
                    L => 11,
                    J => 13,
                    _ => return 0,
                };
                let (r, c) = (i / self.cols, i % self.cols);
                base * (1 + r as u64 + 1000 * c as u64)
            })
            .sum()
    }
}

fn opposite(dir: u8) -> u8 {
    match dir {
        N => S,
        S => N,
        E => W,
        W => E,
        _ => unreachable!(),
    }
}

fn parse(input: &str) -> Board {
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .collect();
    let rows = lines.len();
    let cols = lines[0].len();

    let mut wall = Vec::with_capacity(rows * cols);
    let mut yes = Vec::with_capacity(rows * cols);

    for line in &lines {
        for b in line.bytes() {
            wall.push(b == b'#');
            yes.push(match b {
                b'#' | b'.' => 0,
                b'|' => N | S,
                b'-' => E | W,
                b'F' => S | E,
                b'7' => S | W,
                b'L' => N | E,
                b'J' => N | W,
                _ => panic!("unexpected tile {}", b as char),
            });
        }
    }

    Board { rows, cols, wall, yes, no: vec![0; rows * cols] }
}

fn part1(input: &str) -> u64 {
    let mut board = parse(input);
    board.seed();
    board.propagate();
    board.print_time()
}

fn main() {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day09.txt"));
    println!("{:?}", part1(file));
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT_DIR: &str = env!("AOC_INPUT_DIR");

    fn read_file(name: &str) -> String {
        std::fs::read_to_string(format!("{INPUT_DIR}/2026/{name}"))
            .unwrap_or_else(|e| panic!("could not read {name}: {e}"))
    }

    fn parse_examples(text: &str) -> Vec<(&str, u64)> {
        text.trim()
            .split("\n\n")
            .map(|block| {
                let (grid, expected) = block.rsplit_once('\n').unwrap();
                (grid, expected.trim().parse().unwrap())
            })
            .collect()
    }

    #[test]
    fn test_part1() {
        let file = read_file("day09_example.txt");
        let examples = parse_examples(&file);
        for (mut grid, expected) in examples {
            assert_eq!(part1(&grid), expected)
        }
    }

    // #[test]
    // fn test_part2() {
    //     let file = read_file("day09_example_part2.txt");
    //     let examples = parse_examples(&file);
    //     for (grid, expected) in examples {
    //
    //         assert_eq!(solve2(&grid), expected)
    //     }
    // }
}