use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    Wall,      // obstruction
    Damaged,   // a trace that needs repair
    Trace(u8), // a known trace, stored as its two-direction mask
}

type Mainboard = Vec<Vec<Cell>>;

const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;

// (row step, col step, my bit toward that neighbor, the neighbor's bit toward me)
const DIRS: [(isize, isize, u8, u8); 4] =
    [(-1, 0, N, S), (0, 1, E, W), (1, 0, S, N), (0, -1, W, E)];

const VERTICAL: u8 = N | S; // |
const HORIZONTAL: u8 = E | W; // -
const F: u8 = S | E;
const SEVEN: u8 = S | W; // 7
const L: u8 = N | E;
const J: u8 = N | W;

const SHAPES: [u8; 6] = [VERTICAL, HORIZONTAL, F, SEVEN, L, J];

struct Frame {
    cell: (usize, usize),
    opts: Vec<u8>,
    next: usize,
    placed: Vec<(usize, usize)>,
    dsu_mark: usize,
}

struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    history: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Dsu { parent: (0..n).collect(), size: vec![1; n], history: Vec::new() }
    }
    fn find(&self, mut x: usize) -> usize {
        while self.parent[x] != x { x = self.parent[x]; }
        x
    }
    fn size_of(&self, x: usize) -> usize { self.size[self.find(x)] }
    fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b { return false; }
        if self.size[a] < self.size[b] { std::mem::swap(&mut a, &mut b); }
        self.parent[b] = a;
        self.size[a] += self.size[b];
        self.history.push(b);
        true
    }
    fn rollback(&mut self, len: usize) {
        while self.history.len() > len {
            let b = self.history.pop().unwrap();
            let a = self.parent[b];
            self.size[a] -= self.size[b];
            self.parent[b] = b;
        }
    }
}

/// One-time setup: join traces that are already connected in the input.
fn link_existing(g: &[Vec<Cell>], dsu: &mut Dsu) {
    let cols = g[0].len();
    for r in 0..g.len() {
        for c in 0..cols {
            let Cell::Trace(mask) = g[r][c] else { continue };
            for &(dr, dc, mine, theirs) in &DIRS {
                if mask & mine == 0 { continue; }
                let Some((nr, nc)) = adj(g, r, c, dr, dc) else { continue };
                if let Cell::Trace(t) = g[nr][nc] {
                    if t & theirs != 0 { dsu.union(r * cols + c, nr * cols + nc); }
                }
            }
        }
    }
}

/// Join a newly placed trace to its connected neighbors.
/// Returns false if that closes a loop that doesn't cover every trace.
fn link(g: &[Vec<Cell>], dsu: &mut Dsu, total: usize, r: usize, c: usize) -> bool {
    let cols = g[0].len();
    let Cell::Trace(mask) = g[r][c] else { return true };
    for &(dr, dc, mine, theirs) in &DIRS {
        if mask & mine == 0 { continue; }
        let Some((nr, nc)) = adj(g, r, c, dr, dc) else { continue };
        if let Cell::Trace(t) = g[nr][nc] {
            if t & theirs != 0 && !dsu.union(r * cols + c, nr * cols + nc) {
                return dsu.size_of(r * cols + c) == total; // only legal as the final loop
            }
        }
    }
    true
}

/// Shapes that fit inside `possible` and include everything in `inbound`.
fn options(g: &[Vec<Cell>], r: usize, c: usize) -> Vec<u8> {
    let (ins, opts) = (inbound(g, r, c), possible(g, r, c));
    SHAPES
        .iter()
        .copied()
        .filter(|&m| m & !opts == 0 && m & ins == ins)
        .collect()
}

fn parse_cell(b: u8) -> Cell {
    match b {
        b'#' => Cell::Wall,              // obstruction
        b'.' => Cell::Damaged,           // damaged trace
        b'|' => Cell::Trace(VERTICAL),   // vertical
        b'-' => Cell::Trace(HORIZONTAL), // horizontal
        b'F' => Cell::Trace(F),          // corner connecting north and east
        b'7' => Cell::Trace(SEVEN),      // corner connecting east and south
        b'L' => Cell::Trace(L),          // corner connecting south and west
        b'J' => Cell::Trace(J),          // corner connecting west and north
        other => panic!("unexpected cell byte: {}", other as char),
    }
}

fn parse_mainboard(file: &str) -> Mainboard {
    file.lines()
        .map(|l| l.bytes().map(parse_cell).collect())
        .collect()
}

/// Returns the mask to place at (r, c), or 0 if the cell isn't certain yet.
fn repair_cell(g: &[Vec<Cell>], r: usize, c: usize) -> u8 {
    let ins = inbound(g, r, c);
    let opts = possible(g, r, c);

    if ins.count_ones() > 2 || opts.count_ones() < 2 {
        return 0; // unrepairable, leave it damaged
    }
    if ins.count_ones() == 2 {
        ins // two neighbors insist
    } else if opts.count_ones() == 2 {
        opts // only two ways out
    } else {
        0 // undecided for now
    }
}

fn repair_board(g: &mut [Vec<Cell>], trail: &mut Vec<(usize, usize)>) -> bool {
    // seed with only the cells that are repairable right now
    let mut queue: VecDeque<(usize, usize)> = (0..g.len())
        .flat_map(|r| (0..g[r].len()).map(move |c| (r, c)))
        .filter(|&(r, c)| g[r][c] == Cell::Damaged && repair_cell(g, r, c) != 0)
        .collect();

    while let Some((r, c)) = queue.pop_front() {
        if g[r][c] != Cell::Damaged {
            continue;
        } // already fixed via a duplicate entry

        let mask = repair_cell(g, r, c);
        if mask == 0 {
            continue;
        }

        g[r][c] = Cell::Trace(mask);
        trail.push((r, c));

        // a new trace changes what its damaged neighbors know
        for &(dr, dc, _, _) in &DIRS {
            if let Some((nr, nc)) = adj(g, r, c, dr, dc) {
                if g[nr][nc] == Cell::Damaged {
                    queue.push_back((nr, nc));
                }
            }
        }
    }

    // contradiction if any damaged cell has no shape that still fits
    g.iter().enumerate().all(|(r, row)| {
        row.iter().enumerate().all(|(c, &cell)| {
            cell != Cell::Damaged || !options(g, r, c).is_empty()
        })
    })
}

fn adj(g: &[Vec<Cell>], r: usize, c: usize, dr: isize, dc: isize) -> Option<(usize, usize)> {
    let (nr, nc) = (r.checked_add_signed(dr)?, c.checked_add_signed(dc)?);
    (nr < g.len() && nc < g[nr].len()).then_some((nr, nc))
}

// formerly `demand`: directions that neighboring traces already point in from
fn inbound(g: &[Vec<Cell>], r: usize, c: usize) -> u8 {
    let mut m = 0;
    for &(dr, dc, mine, theirs) in &DIRS {
        if let Some((nr, nc)) = adj(g, r, c, dr, dc) {
            if let Cell::Trace(t) = g[nr][nc] {
                if t & theirs != 0 {
                    m |= mine;
                }
            }
        }
    }
    m
}

// formerly `available`: directions that haven't been ruled out
fn possible(g: &[Vec<Cell>], r: usize, c: usize) -> u8 {
    let mut m = 0;
    for &(dr, dc, mine, theirs) in &DIRS {
        if let Some((nr, nc)) = adj(g, r, c, dr, dc) {
            match g[nr][nc] {
                Cell::Damaged => m |= mine,
                Cell::Trace(t) if t & theirs != 0 => m |= mine,
                _ => {}
            }
        }
    }
    m
}

fn print_time(mask: u8) -> usize {
    match mask {
        VERTICAL => 2,
        HORIZONTAL => 3,
        F => 5,
        SEVEN => 7,
        L => 11,
        J => 13,
        _ => unreachable!("invalid trace mask: {mask}"),
    }
}

fn print_board(board: &Mainboard) -> usize {
    board
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(c, cell)| match cell {
                    Cell::Trace(mask) => Some((r, c, mask)),
                    _ => None,
                })
        })
        .map(|(r, c, mask)| (1 + r + (c * 1000)) * print_time(*mask))
        .sum()

}


/// The still-damaged cell with the fewest shapes left that could fit it, if any.
/// Branching on this one first (rather than wherever a path walk happens to
/// land next) keeps the search from wandering deep before it can fail fast.
fn most_constrained(g: &[Vec<Cell>]) -> Option<(usize, usize, Vec<u8>)> {
    let mut best: Option<(usize, usize, Vec<u8>)> = None;
    for r in 0..g.len() {
        for c in 0..g[r].len() {
            if g[r][c] != Cell::Damaged {
                continue;
            }
            let opts = options(g, r, c);
            if best.as_ref().map_or(true, |(_, _, b)| opts.len() < b.len()) {
                best = Some((r, c, opts));
            }
        }
    }
    best
}

/// Repeatedly propagate forced repairs, then guess the most constrained
/// remaining cell and backtrack on contradiction, until nothing is damaged.
///
/// Every placed cell is linked into `dsu`, which rejects any shape that would
/// close a loop before it covers the whole board. Since every cell ends up
/// with exactly two connections, ruling that out for every placement all the
/// way through guarantees the final board is a single loop covering every
/// cell -- there's no need to separately walk it to confirm that.
fn solve_loop(g: &mut Mainboard) -> bool {
    let total = g.iter().flatten().filter(|&&c| c != Cell::Wall).count();
    let mut dsu = Dsu::new(g.len() * g[0].len());
    link_existing(g, &mut dsu);

    let mut queue: VecDeque<(usize, usize)> = (0..g.len())
        .flat_map(|r| (0..g[r].len()).map(move |c| (r, c)))
        .filter(|&(r, c)| g[r][c] == Cell::Damaged)
        .collect();
    if !propagate(g, &mut queue, &mut Vec::new(), &mut dsu, total) {
        return false;
    }

    let mut stack: Vec<Frame> = Vec::new();

    loop {
        match most_constrained(g) {
            None => return true,
            Some((r, c, opts)) => {
                stack.push(Frame { cell: (r, c), opts, next: 0, placed: Vec::new(), dsu_mark: dsu.history.len() });
            }
        }

        loop {
            let Some(top) = stack.last_mut() else { return false };
            let (r, c) = top.cell;

            for &(pr, pc) in &top.placed {
                g[pr][pc] = Cell::Damaged;
            }
            top.placed.clear();
            dsu.rollback(top.dsu_mark);

            if top.next == top.opts.len() {
                g[r][c] = Cell::Damaged;
                stack.pop();
                continue;
            }
            let mask = top.opts[top.next];
            top.next += 1;
            g[r][c] = Cell::Trace(mask);

            if !link(g, &mut dsu, total, r, c) {
                continue;
            }
            let mut queue = damaged_neighbors(g, r, c);
            if !propagate(g, &mut queue, &mut top.placed, &mut dsu, total) {
                continue;
            }

            break;
        }
    }
}

fn damaged_neighbors(g: &[Vec<Cell>], r: usize, c: usize) -> VecDeque<(usize, usize)> {
    DIRS.iter()
        .filter_map(|&(dr, dc, _, _)| adj(g, r, c, dr, dc))
        .filter(|&(nr, nc)| g[nr][nc] == Cell::Damaged)
        .collect()
}

fn propagate(
    g: &mut [Vec<Cell>],
    queue: &mut VecDeque<(usize, usize)>,
    placed: &mut Vec<(usize, usize)>,
    dsu: &mut Dsu,
    total: usize,
) -> bool {
    while let Some((r, c)) = queue.pop_front() {
        if g[r][c] != Cell::Damaged { continue; }
        if options(g, r, c).is_empty() { return false; }
        let mask = repair_cell(g, r, c);
        if mask == 0 { continue; }
        g[r][c] = Cell::Trace(mask);
        placed.push((r, c));
        if !link(g, dsu, total, r, c) { return false; }
        queue.extend(damaged_neighbors(g, r, c));
    }
    true
}

fn solve1(mainboard: &mut Mainboard) -> usize {
    repair_board(mainboard, &mut Vec::new());
    print_board(&mainboard)
}

fn solve2(mainboard: &Mainboard) -> usize {
    let mut board = mainboard.clone();
    solve_loop(&mut board);
    print_board(&board)
}

fn main() {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day09.txt"));
    let mut mainboard = parse_mainboard(&file);
    let part1 = solve1(&mut mainboard);
    println!("{part1:?}");
    let part2 = solve2(&mainboard);
    println!("{part2:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT_DIR: &str = env!("AOC_INPUT_DIR");

    fn read_file(name: &str) -> String {
        std::fs::read_to_string(format!("{INPUT_DIR}/2026/{name}"))
            .unwrap_or_else(|e| panic!("could not read {name}: {e}"))
    }

    fn parse_examples(text: &str) -> Vec<(Mainboard, usize)> {
        text.trim()
            .split("\n\n")
            .map(|block| {
                let (grid_part, expected) = block.rsplit_once('\n').unwrap();
                (parse_mainboard(grid_part), expected.trim().parse().unwrap())
            })
            .collect()
    }

    #[test]
    fn test_part1() {
        let file = read_file("day09_example.txt");
        let examples = parse_examples(&file);
        for (mut grid, expected) in examples {

            assert_eq!(solve1(&mut grid), expected)
        }
    }

    #[test]
    fn test_part2() {
        let file = read_file("day09_example_part2.txt");
        let examples = parse_examples(&file);
        for (grid, expected) in examples {

            assert_eq!(solve2(&grid), expected)
        }
    }
}
