use std::collections::HashMap;

type Point = (f32, f32);
type Graph = HashMap<String, Point>;

fn parse_diff(diff: &str) -> Point {
    let (a, b) = diff.split_once(',').unwrap();
    (a.trim().parse().unwrap(), b.trim().parse().unwrap())
}

struct Row {
    terms: HashMap<String, f32>,
    rhs: Point,
}

const EPS: f32 = 1e-9;

fn parse_rows(file: &str) -> Vec<Row> {
    file.lines()
        .map(|line| {
            let raw: Vec<&str> = line.split(' ').collect();
            let subject = raw[0].to_string();
            let mut terms: HashMap<String, f32> = HashMap::new();
            let rhs = match raw[2] {
                "at" => {
                    *terms.entry(subject).or_insert(0.0) += 1.0;
                    parse_diff(raw[3])
                }
                "between" => {
                    *terms.entry(subject).or_insert(0.0) += 2.0;
                    *terms.entry(raw[3].to_string()).or_insert(0.0) -= 1.0;
                    *terms.entry(raw[5].to_string()).or_insert(0.0) -= 1.0;
                    (0.0, 0.0)
                }
                diff => {
                    *terms.entry(subject).or_insert(0.0) += 1.0;
                    *terms.entry(raw[4].to_string()).or_insert(0.0) -= 1.0;
                    parse_diff(diff)
                }
            };
            Row { terms, rhs }
        })
        .collect()
}

// row -= k * other
fn subtract(row: &mut Row, k: f32, other: &Row) {
    for (name, c) in &other.terms {
        *row.terms.entry(name.clone()).or_insert(0.0) -= k * c;
    }
    row.rhs.0 -= k * other.rhs.0;
    row.rhs.1 -= k * other.rhs.1;
    row.terms.retain(|_, c| c.abs() > EPS);
}

fn eliminate(rows: Vec<Row>) -> HashMap<String, Row> {
    let mut pivots: HashMap<String, Row> = HashMap::new();

    for mut row in rows {
        row.terms.retain(|_, c| c.abs() > EPS);

        // substitute out every variable that already has a pivot row
        let present: Vec<String> = row.terms.keys().cloned().collect();
        for name in present {
            let k = match row.terms.get(&name) {
                Some(&k) => k,
                None => continue,
            };
            if let Some(p) = pivots.get(&name) {
                subtract(&mut row, k, p);
            }
        }

        // pick a pivot variable and scale the row so its coefficient is 1
        let Some(pivot_name) = row.terms.keys().min().cloned() else { continue };
        let c = row.terms[&pivot_name];
        for v in row.terms.values_mut() {
            *v /= c;
        }
        row.rhs = (row.rhs.0 / c, row.rhs.1 / c);

        // remove the new pivot variable from every existing pivot row
        let names: Vec<String> = pivots.keys().cloned().collect();
        for name in names {
            let k = match pivots[&name].terms.get(&pivot_name) {
                Some(&k) => k,
                None => continue,
            };
            let p = pivots.get_mut(&name).unwrap();
            subtract(p, k, &row);
        }
        pivots.insert(pivot_name, row);
    }
    pivots
}

// a node is determined when its row mentions nothing but itself
fn determined(pivots: &HashMap<String, Row>) -> Graph {
    pivots
        .iter()
        .filter(|(name, row)| row.terms.len() == 1 && row.terms.contains_key(*name))
        .map(|(name, row)| (name.clone(), row.rhs))
        .collect()
}

fn main() {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day07.txt"));
    let locations = determined(&eliminate(parse_rows(file)));

    let part1 = locations.get("SHOVEL").unwrap();
    println!("{part1:?}");

    let part2 = locations.get("X").unwrap();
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

    #[test]
    fn test_part1() {
        let file = read_file("day07_example.txt");
        let locations = determined(&eliminate(parse_rows(&file)));
        let point = locations.get("SHOVEL").unwrap();
        assert_eq!(point.0, 10185.0);
        assert_eq!(point.1, 13797.0);
    }

}
