use std::collections::{HashSet, VecDeque};
use std::os::macos::raw::stat;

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

fn broadcast(region: &Region) -> Option<usize> {
    let w = region.width as isize;
    let start = region.robots.clone();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();

    seen.insert(start.clone());
    queue.push_back((start, 0usize));

    while let Some((state, d)) = queue.pop_front() {
        if state.iter().all(|&point| region.is_shelter[point]) {
            return Some(d);
        }

        for delta in [-1, 1, -w, w] {
            let next: Vec<usize> = state
                .iter()
                .map(|&point| {
                    let np = (point as isize + delta) as usize;
                    if region.is_wall[np] { point } else { np } // blocked so don't move
                })
                .collect();
            if seen.insert(next.clone()) {
                queue.push_back((next, d + 1))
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
