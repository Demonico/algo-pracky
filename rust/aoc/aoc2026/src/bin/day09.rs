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

fn repair_board(g: &mut [Vec<Cell>]) -> bool {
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

fn solve1(mainboard: &mut Mainboard) -> usize {
    repair_board(mainboard);
    print_board(&mainboard)
}

/// The damaged cell with the fewest candidate shapes, or None if none remain.
fn pick_cell(g: &[Vec<Cell>]) -> Option<(usize, usize)> {
    (0..g.len())
        .flat_map(|r| (0..g[r].len()).map(move |c| (r, c)))
        .filter(|&(r, c)| g[r][c] == Cell::Damaged)
        .min_by_key(|&(r, c)| options(g, r, c).len())
}

/// Walk the loop from any trace. It must return to the start and visit every trace.
fn is_single_loop(g: &[Vec<Cell>]) -> bool {
    let total = g.iter().flatten().filter(|c| matches!(c, Cell::Trace(_))).count();

    let start = g.iter().enumerate().find_map(|(r, row)| {
        row.iter().enumerate().find_map(|(c, &cell)| match cell {
            Cell::Trace(m) => Some((r, c, m)),
            _ => None,
        })
    });
    let Some((sr, sc, smask)) = start else { return false };

    let (mut r, mut c) = (sr, sc);
    let mut heading = 1u8 << smask.trailing_zeros(); // leave by the lowest set direction
    let mut steps = 0;

    loop {
        let &(dr, dc, _, back) = DIRS.iter().find(|d| d.2 == heading).unwrap();
        let Some((nr, nc)) = adj(g, r, c, dr, dc) else { return false };
        let Cell::Trace(m) = g[nr][nc] else { return false };
        if m & back == 0 { return false; } // neighbor doesn't connect back

        steps += 1;
        (r, c) = (nr, nc);
        heading = m & !back; // leave by the direction we didn't arrive from

        if (r, c) == (sr, sc) { return steps == total; }
        if steps > total { return false; }
    }
}

fn repair_missing(mut board: Mainboard) -> Option<Mainboard> {
    if !repair_board(&mut board) {
        return None; // propagation hit a contradiction
    }
    match pick_cell(&board) {
        // nothing left to guess, so verify the loop
        None => is_single_loop(&board).then_some(board),
        Some((r, c)) => {
            for mask in options(&board, r, c) {
                let mut next = board.clone();
                next[r][c] = Cell::Trace(mask);
                if let Some(done) = repair_missing(next) {
                    return Some(done);
                }
            }
            None // every option failed, so the caller's guess was wrong
        }
    }
}

fn solve2(mainboard: &Mainboard) -> usize {
    let repaired = repair_missing(mainboard.clone()).unwrap();
    print_board(&repaired)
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
