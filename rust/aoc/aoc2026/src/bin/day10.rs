use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

#[derive(Debug)]
struct Region {
    height: usize,
    width: usize,
    is_shelter: Vec<bool>,
    is_wall: Vec<bool>,
    robots: Vec<usize>,
}

fn build_regions(lines: Vec<&str>) -> Region {
    let height = lines.len();
    let width = lines.first().unwrap().len();
    let n = height * width;

    let mut robots = Vec::new();
    let mut is_shelter = vec![false; n];
    let mut is_wall = vec![false; n];

    for (y, row) in lines.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            let idx = y * width + x;
            match ch {
                '#' => is_wall[idx] = true,
                'S' => is_shelter[idx] = true,
                '@' => robots.push(idx),
                _ => {}
            }
        }
    }
    Region {
        height,
        width,
        is_shelter,
        is_wall,
        robots,
    }
}

fn parse_regions(text: &str) -> Vec<Region> {
    text.trim()
        .split("\n\n")
        .map(|block| build_regions(block.split("\n").collect()))
        .collect()
}

fn move_to_shelter(region: &Region) -> usize {
    let rows = region.height;
    let cols = region.width;

    let mut dist: Vec<Vec<Option<usize>>> = vec![vec![None; cols]; rows];
    let mut queue = VecDeque::new();

    for robot in region.robots.iter() {
        let x = robot % region.width; // column
        let y = robot / region.width; // row
        dist[y][x] = Some(0);
        queue.push_back((y, x))
    }

    let dirs: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let mut walked = 0usize;
    while let Some((r, c)) = queue.pop_front() {
        let idx = r * region.width + c;
        let d = dist[r][c].unwrap();
        if region.is_shelter[idx] {
            walked += d;
        }
        for (dr, dc) in dirs {
            let nr = r as i32 + dr;
            let nc = c as i32 + dc;

            if nr < 0 || nc < 0 || nr >= rows as i32 || nc >= cols as i32 {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if region.is_wall[idx] || dist[nr][nc].is_some() {
                continue;
            }
            dist[nr][nc] = Some(d + 1);
            queue.push_back((nr, nc));
        }
    }
    walked
}

// The four instructions as flat-index offsets.
fn directions(region: &Region) -> [isize; 4] {
    let w = region.width as isize;
    [-1, 1, -w, w]
}

// How many moves each cell is from its shelter (one BFS from all shelters at once).
fn distances_to_shelter(region: &Region) -> Vec<usize> {
    let mut dist = vec![usize::MAX; region.is_wall.len()];
    let mut queue = VecDeque::new();
    for (cell, &is_s) in region.is_shelter.iter().enumerate() {
        if is_s {
            dist[cell] = 0;
            queue.push_back(cell);
        }
    }
    while let Some(cell) = queue.pop_front() {
        for delta in directions(region) {
            let np = (cell as isize + delta) as usize;
            if !region.is_wall[np] && dist[np] == usize::MAX {
                dist[np] = dist[cell] + 1;
                queue.push_back(np);
            }
        }
    }
    dist
}

// Send one instruction to every robot. A blocked robot stays put.
fn apply(region: &Region, state: &[usize], delta: isize) -> Vec<usize> {
    state
        .iter()
        .map(|&p| {
            let np = (p as isize + delta) as usize;
            if region.is_wall[np] { p } else { np }
        })
        .collect()
}

fn all_sheltered(region: &Region, state: &[usize]) -> bool {
    state.iter().all(|&p| region.is_shelter[p])
}

// At least this many more instructions are needed: the farthest robot's distance.
fn lower_bound(state: &[usize], to_shelter: &[usize]) -> usize {
    state.iter().map(|&p| to_shelter[p]).max().unwrap_or(0)
}

fn broadcast(region: &Region) -> Option<usize> {
    let to_shelter = distances_to_shelter(region);
    let start = region.robots.clone();
    let h0 = lower_bound(&start, &to_shelter);
    if h0 == usize::MAX {
        return None;
    }

    let mut best: HashMap<Vec<usize>, usize> = HashMap::new();
    let mut heap = BinaryHeap::new();
    best.insert(start.clone(), 0);
    heap.push(Reverse((h0, 0usize, start)));

    while let Some(Reverse((_, g, state))) = heap.pop() {
        if all_sheltered(region, &state) {
            return Some(g);
        }
        if g > best[&state] {
            continue; // stale entry
        }
        for delta in directions(region) {
            let next = apply(region, &state, delta);
            if best.get(&next).map_or(true, |&b| g + 1 < b) {
                best.insert(next.clone(), g + 1);
                let f = g + 1 + lower_bound(&next, &to_shelter);
                heap.push(Reverse((f, g + 1, next)));
            }
        }
    }
    None
}

fn part1(file: &str) -> usize {
    // parse regions
    // find robots and shelters
    let regions: Vec<Region> = parse_regions(file);
    // kick off bfs for each robot
    regions.iter().map(move_to_shelter).product()
}

fn part2(file: &str) -> usize {
    // parse regions
    // find robots and shelters
    let regions: Vec<Region> = parse_regions(file);
    match regions.iter().map(broadcast).product() {
        Some(n) => n,
        _ => 0,
    }
}

fn main() {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day10.txt"));
    println!("{}", part1(&file));
    println!("{}", part2(&file));
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT_DIR: &str = env!("AOC_INPUT_DIR");

    fn read_file(name: &str) -> String {
        std::fs::read_to_string(format!("{INPUT_DIR}/2026/{name}"))
            .unwrap_or_else(|e| panic!("could not read {name}: {e}"))
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&read_file("day10_example.txt")), 48384);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&read_file("day10_example.txt")), 11424);
    }
}
