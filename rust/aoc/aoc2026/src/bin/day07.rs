use std::collections::{HashMap, VecDeque};

type Point = (f32, f32);
type Graph = HashMap<String, Point>;

#[derive(Debug)]
enum Instruction {
    From {
        node: String,
        base: String,
        diff: Point,
    },
    Between {
        node: String,
        a: String,
        b: String,
    },
}

// fn between(a: &str, b: &str, graph: &Graph) -> Point {
//     let node_a = graph[a];
//     let node_b = graph[b];
//     ((node_a.0 - node_b.0) / 2, (node_a.1 - node_b.1) / 2)
// }

fn parse_diff(diff: &str) -> Point {
    let (a, b) = diff.split_once(",").unwrap();
    (a.trim().parse().unwrap(), b.trim().parse().unwrap())
}

fn resolve(locations: &mut Graph, mut queue: VecDeque<Instruction>) -> VecDeque<Instruction> {
    let mut stalled = 0;

    while let Some(instr) = queue.pop_front() {
        match &instr {
            Instruction::From { node, base, diff } => {
                let Some(&(x, y)) = locations.get(base) else {
                    queue.push_back(instr);
                    stalled += 1;
                    if stalled >= queue.len() {
                        break;
                    }
                    continue;
                };
                assert!(
                    locations
                        .insert(node.clone(), (x + diff.0, y + diff.1))
                        .is_none(),
                    "duplicate: {node}"
                );
            }
            Instruction::Between { node, a, b } => {
                let (Some(&pa), Some(&pb)) = (locations.get(a), locations.get(b)) else {
                    queue.push_back(instr);
                    stalled += 1;
                    if stalled >= queue.len() {
                        break;
                    }
                    continue;
                };
                if (pa.0 + pb.0) % 2.0 != 0.0 || (pa.1 + pb.1) % 2.0 != 0.0 {
                    eprintln!("odd midpoint for {node}: {a} {pa:?} {b} {pb:?}");
                }
                assert!(
                    locations
                        .insert(node.clone(), ((pa.0 + pb.0) / 2.0, (pa.1 + pb.1) / 2.0))
                        .is_none(),
                    "duplicate: {node}"
                );
            }
        }
        stalled = 0;
    }
    queue // whatever is left could not be resolved
}

fn parse_instructions(file: &str) -> Graph {
    let mut locations = Graph::new();
    let mut queue: VecDeque<Instruction> = VecDeque::new();

    for line in file.lines() {
        let raw: Vec<&str> = line.split(' ').collect();
        let node = raw[0].to_string();
        match raw[2] {
            "at" => {
                assert!(
                    locations.insert(node, parse_diff(raw[3])).is_none(),
                    "duplicate: {line}"
                );
            }
            "between" => queue.push_back(Instruction::Between {
                node,
                a: raw[3].to_string(),
                b: raw[5].to_string(),
            }),
            diff => queue.push_back(Instruction::From {
                node,
                base: raw[4].to_string(),
                diff: parse_diff(diff),
            }),
        }
    }
    resolve(&mut locations, queue);
    locations
}

fn main() {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day07.txt"));
    let locations = parse_instructions(&file);
    let part1 = locations.get("SHOVEL").unwrap();
    println!("{:?}", part1);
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
        let file = read_file("day07_example.txt");
        let instructions = parse_instructions(&file);
        let point = instructions.get("SHOVEL").unwrap();
        assert_eq!(point.0, 10185.0);
        assert_eq!(point.1, 13797.0);
    }
}
