use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};
use itertools::Itertools;

type Graph = HashMap<i32, HashSet<i32>>;

fn build_graph(file: &str) -> Graph {
    let mut graph = Graph::new();
    for line in file.lines() {
        let (v, n) = line.split_once("-").unwrap();
        let val: i32 = v.trim().parse().unwrap();
        for neighbor in n.split(",") {
            let neighbor: i32 = neighbor.parse().unwrap();
            graph.entry(val).or_default().insert(neighbor);
            graph.entry(neighbor).or_default().insert(val);
        }
    }
    graph
}

fn distance(start: i32, graph: &Graph) -> i32 {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    seen.insert(start);
    queue.push_back((start, 0));

    let mut max = 0;
    while let Some((node, d)) = queue.pop_front() {
        max = d; // BFS pops in nondecreasing distance, so the last pop is the max
        for &next in &graph[&node] {
            if seen.insert(next) {
                queue.push_back((next, d + 1));
            }
        }
    }
    max
}

fn part1(graph: &Graph) -> i32 {
    graph
        .keys()
        .map(|&n| (distance(n, graph), n))
        .min()
        .map(|(_, n)| n)
        .unwrap()
}

fn main() -> std::io::Result<()> {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day06.txt"));
    let graph = build_graph(&file);
    println!("{}", part1(&graph));
    let sorted = graph.keys().sorted_unstable_by_key(|&x| Reverse(x));
    println!("{:?}", sorted.into_iter().take(5).collect::<Vec<_>>());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT_DIR: &str = env!("AOC_INPUT_DIR");

    fn read_file(name: &str) -> String {
        std::fs::read_to_string(format!("{INPUT_DIR}/2026/{name}"))
            .unwrap_or_else(|e| panic!("could not read {name}: {e}"))
    }

    fn prep_graph(name: &str) -> Graph {
        let file = read_file(name);
        build_graph(&file)
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&prep_graph("day06_example.txt")), 6);
    }
}
