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

fn parse_diff(diff: &str) -> Point {
    let (a, b) = diff.split_once(',').unwrap();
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
                locations.insert(node.clone(), (x + diff.0, y + diff.1));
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
                locations.insert(node.clone(), ((pa.0 + pb.0) / 2.0, (pa.1 + pb.1) / 2.0));
            }
        }
        stalled = 0;
    }
    queue
}

fn parse_instructions(file: &str) -> Graph {
    let mut locations = Graph::new();
    let mut queue: VecDeque<Instruction> = VecDeque::new();

    for line in file.lines() {
        let raw: Vec<&str> = line.split(' ').collect();
        let node = raw[0].to_string();
        match raw[2] {
            "at" => {
                locations.insert(node, parse_diff(raw[3]));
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

fn propagate(file: &str) -> (Graph, Vec<String>) {
    let mut locations = Graph::new();
    let mut eqs: Vec<Instruction> = Vec::new();
    let mut defined = std::collections::HashSet::new();
    let mut referenced = std::collections::HashSet::new();

    for line in file.lines() {
        let raw: Vec<&str> = line.split(' ').collect();
        let node = raw[0].to_string();
        defined.insert(node.clone());
        match raw[2] {
            "at" => {
                locations.insert(node, parse_diff(raw[3]));
            }
            "between" => {
                referenced.insert(raw[3].to_string());
                referenced.insert(raw[5].to_string());
                eqs.push(Instruction::Between {
                    node,
                    a: raw[3].to_string(),
                    b: raw[5].to_string(),
                });
            }
            diff => {
                referenced.insert(raw[4].to_string());
                eqs.push(Instruction::From {
                    node,
                    base: raw[4].to_string(),
                    diff: parse_diff(diff),
                });
            }
        }
    }

    let mut changed = true;
    while changed {
        changed = false;
        for eq in &eqs {
            match eq {
                Instruction::From { node, base, diff } => {
                    match (locations.get(node).copied(), locations.get(base).copied()) {
                        (None, Some(b)) => {
                            locations.insert(node.clone(), (b.0 + diff.0, b.1 + diff.1));
                            changed = true;
                        }
                        (Some(n), None) => {
                            locations.insert(base.clone(), (n.0 - diff.0, n.1 - diff.1));
                            changed = true;
                        }
                        _ => {}
                    }
                }
                Instruction::Between { node, a, b } => {
                    let found = (
                        locations.get(node).copied(),
                        locations.get(a).copied(),
                        locations.get(b).copied(),
                    );
                    match found {
                        (None, Some(pa), Some(pb)) => {
                            locations.insert(node.clone(), ((pa.0 + pb.0) / 2.0, (pa.1 + pb.1) / 2.0));
                            changed = true;
                        }
                        (Some(pn), Some(pa), None) => {
                            locations.insert(b.clone(), (2.0 * pn.0 - pa.0, 2.0 * pn.1 - pa.1));
                            changed = true;
                        }
                        (Some(pn), None, Some(pb)) => {
                            locations.insert(a.clone(), (2.0 * pn.0 - pb.0, 2.0 * pn.1 - pb.1));
                            changed = true;
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // names that appear in an instruction but never have a line of their own
    let mut missing: Vec<String> = referenced
        .difference(&defined)
        .filter(|n| locations.contains_key(*n))
        .cloned()
        .collect();
    missing.sort();
    (locations, missing)
}

fn main() {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day07.txt"));
    let locations = parse_instructions(file);
    let part1 = locations.get("SHOVEL").unwrap();
    println!("{part1:?}");
    let (graph, missing) = propagate(&file);
    let part2 = graph.get("JHH");
    println!("{part2:?}");
    // println!("{graph:?}");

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
        let graph = parse_instructions(&read_file("day07_example.txt"));
        let point = graph.get("SHOVEL").unwrap();
        assert_eq!(point.0, 10185.0);
        assert_eq!(point.1, 13797.0);
    }
}
