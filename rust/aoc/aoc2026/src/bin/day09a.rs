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

// STRUCTS ---------------------------------
#[derive(Clone)]
struct Board {
    rows: usize,
    cols: usize,
    wall: Vec<bool>, // flat, index = r * cols + c
    yes: Vec<u8>,
    no: Vec<u8>,
}

#[derive(Clone)]
struct Solver {
    board: Board,
    other_end: Vec<usize>,
    edges: usize,
    total: usize,
}

// impl blocks ---------------------------------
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

impl Solver {
    fn new(board: Board) -> Solver {
        let n = board.wall.len();
        let mut other_end: Vec<usize> = (0..n).collect();
        for i in 0..n {
            if !board.wall[i] && board.yes[i].count_ones() == 1 {
                other_end[i] = far_end(&board, i);
            }
        }
        let edges = board.yes.iter().map(|m| m.count_ones() as usize).sum::<usize>() / 2;
        let total = board.wall.iter().filter(|&&w| !w).count();
        Solver { board, other_end, edges, total }
    }

    fn run(board: Board) -> Option<Solver> {
        let mut solver = Solver::new(board);
        let mut queue: VecDeque<usize> = (0..solver.board.wall.len()).collect();

        for i in 0..solver.board.wall.len() {
            if solver.board.wall[i] || solver.board.yes[i].count_ones() != 1 {
                continue;
            }
            let end = solver.other_end[i];
            for dir in [N, E, S, W] {
                if solver.edges + 1 < solver.total
                    && solver.board.neighbor(i, dir) == Some(end)
                    && (solver.board.yes[i] | solver.board.no[i]) & dir == 0
                    && !solver.set(i, dir, false, &mut queue)
                {
                    return None;
                }
            }
        }
        solver.solve(queue)
    }

    // Set one side of cell `i` and keep the fragment endpoints current.
    // Returns false on a contradiction.
    fn set(&mut self, i: usize, dir: u8, connected: bool, queue: &mut VecDeque<usize>) -> bool {
        let Some(j) = self.board.neighbor(i, dir) else {
            return !connected;
        };
        let back = opposite(dir);

        if !connected {
            if self.board.yes[i] & dir != 0 || self.board.yes[j] & back != 0 {
                return false;
            }
            if self.board.set_edge(i, dir, false) {
                queue.push_back(i);
                queue.push_back(j);
            }
            return true;
        }

        if self.board.yes[i] & dir != 0 && self.board.yes[j] & back != 0 {
            return true;
        }
        if self.board.no[i] & dir != 0 || self.board.no[j] & back != 0 {
            return false;
        }
        if self.board.yes[i].count_ones() == 2 || self.board.yes[j].count_ones() == 2 {
            return false;
        }
        if self.other_end[i] == j && self.edges + 1 != self.total {
            return false;
        }

        let (a, b) = (self.other_end[i], self.other_end[j]);
        self.board.set_edge(i, dir, true);
        self.edges += 1;
        self.other_end[a] = b;
        self.other_end[b] = a;
        queue.push_back(i);
        queue.push_back(j);

        if self.edges + 1 < self.total {
            for d in [N, E, S, W] {
                if self.board.neighbor(a, d) == Some(b)
                    && (self.board.yes[a] | self.board.no[a]) & d == 0
                    && !self.set(a, d, false, queue)
                {
                    return false;
                }
            }
        }
        true
    }

    // Apply the two degree rules until nothing changes.
    // Returns false on a contradiction.
    fn propagate(&mut self, queue: &mut VecDeque<usize>) -> bool {
        while let Some(i) = queue.pop_front() {
            if self.board.wall[i] {
                continue;
            }
            let (yes, no) = (self.board.yes[i], self.board.no[i]);
            if yes & no != 0 || yes.count_ones() > 2 || no.count_ones() > 2 {
                return false;
            }
            let forced = match (yes.count_ones(), no.count_ones()) {
                (2, _) => Some((yes, false)),
                (_, 2) => Some((no, true)),
                _ => None,
            };
            let Some((known, value)) = forced else { continue };

            for dir in [N, E, S, W] {
                if known & dir == 0 && !self.set(i, dir, value, queue) {
                    return false;
                }
            }
        }
        true
    }

    // The undecided cell with the fewest possible shapes, and one of its unknown sides.
    fn pick(&self) -> Option<(usize, u8)> {
        let options = |i: usize| {
            let (yes, no) = (self.board.yes[i], self.board.no[i]);
            let unknown = 4 - (yes | no).count_ones();
            if yes.count_ones() == 1 {
                unknown
            } else {
                unknown * unknown.saturating_sub(1) / 2
            }
        };
        let i = (0..self.board.wall.len())
            .filter(|&i| !self.board.wall[i] && self.board.yes[i].count_ones() < 2)
            .min_by_key(|&i| options(i))?;
        let known = self.board.yes[i] | self.board.no[i];
        let dir = [N, E, S, W]
            .into_iter()
            .find(|&d| known & d == 0)
            .expect("an undecided cell has an unknown side");
        Some((i, dir))
    }

    fn solve(mut self, mut queue: VecDeque<usize>) -> Option<Solver> {
        if !self.propagate(&mut queue) {
            return None;
        }
        let Some((i, dir)) = self.pick() else {
            return Some(self);
        };
        for value in [true, false] {
            let mut next = self.clone();
            let mut next_queue = VecDeque::new();
            if next.set(i, dir, value, &mut next_queue) {
                if let Some(done) = next.solve(next_queue) {
                    return Some(done);
                }
            }
        }
        None
    }
}

// helpers ---------------------------------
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

fn far_end(board: &Board, start: usize) -> usize {
    let mut cur = start;
    let mut came = 0;
    loop {
        let out = board.yes[cur] & !came;
        if out == 0 {
            return cur;
        }
        cur = board.neighbor(cur, out).unwrap();
        came = opposite(out);
    }
}

// Solution scaffolding ---------------------------------

fn part1(input: &str) -> u64 {
    let mut board = parse(input);
    board.seed();
    board.propagate();
    board.print_time()
}

fn part2(input: &str) -> u64 {
    let mut board = parse(input);
    board.seed();
    let solved = Solver::run(board).expect("no solution");
    solved.board.print_time()
}

fn main() {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day09.txt"));
    println!("{:?}", part1(file));
    println!("{:?}", part2(file));
}

// Tests ---------------------------------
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

    #[test]
    fn test_part2() {
        let file = read_file("day09_example_part2.txt");
        let examples = parse_examples(&file);
        for (grid, expected) in examples {

            assert_eq!(part2(&grid), expected)
        }
    }
}