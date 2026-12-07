use std::collections::{HashMap, HashSet, VecDeque};
use std::collections::hash_map::Entry;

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

type Point = (i32, i32);

fn manhattan(a: Point, b: Point) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn hop_distances(start: i32, graph: &Graph) -> HashMap<i32, i32> {
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();
    dist.insert(start, 0);
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        for &next in &graph[&node] {
            if let Entry::Vacant(e) = dist.entry(next) {
                e.insert(d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

fn diamond(center: Point, d: i32) -> Vec<Point> {
    let (cx, cy) = center;
    let mut pts = Vec::new();
    for dx in -d..=d {
        let dy = d - dx.abs();
        pts.push((cx + dx, cy + dy));
        if dy != 0 {
            pts.push((cx + dx, cy - dy));
        }
    }
    pts
}

fn part2(graph: &Graph, anchors: &HashMap<i32, Point>, target: i32) -> Point {
    let hops: Vec<(Point, HashMap<i32, i32>)> = anchors
        .iter()
        .map(|(&id, &p)| (p, hop_distances(id, graph)))
        .collect();

    let (p0, h0) = &hops[0];
    let candidates = |v: i32| -> Vec<Point> {
        diamond(*p0, h0[&v])
            .into_iter()
            .filter(|&q| hops[1..].iter().all(|(p, h)| manhattan(q, *p) == h[&v]))
            .collect()
    };

    let mut pos = anchors.clone();
    let mut occupied: HashSet<Point> = pos.values().copied().collect();

    loop {
        for &v in graph.keys() {
            if pos.contains_key(&v) {
                continue;
            }

            let open: Vec<Point> = candidates(v)
                .into_iter()
                .filter(|q| !occupied.contains(q))
                .filter(|&q| {
                    graph[&v]
                        .iter()
                        .all(|u| pos.get(u).map_or(true, |&pu| manhattan(q, pu) == 1))
                })
                .collect();

            if let [p] = open.as_slice() {
                pos.insert(v, *p);
                occupied.insert(*p);
                if v == target {
                    return *p;
                }
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day06.txt"));
    let graph = build_graph(&file);
    println!("{}", part1(&graph));
    let anchors: HashMap<i32, Point> = HashMap::from([
        (1, (47, 30)),
        (2, (29, 59)),
        (3, (56, 35)),
    ]);
    println!("{:?}", part2(&graph, &anchors, 2026));

    // let sorted = graph.keys().sorted_unstable_by_key(|&x| Reverse(x));
    // println!("{:?}", sorted.into_iter().take(5).collect::<Vec<_>>());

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

    #[test]
    fn test_part2() {
        let graph = prep_graph("day06_example.txt");
        let anchors: HashMap<i32, Point> = HashMap::from([
            (1, (11, 20)),
            (2, (10, 22)),
            (3, (12, 20)),
        ]);
        assert_eq!(part2(&graph, &anchors, 7), (12,22));
    }
}
