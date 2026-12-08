#[derive(Debug)]
struct PuzzleInput {
    seed: String,
    password_start: usize,
    password_length: usize,
}

fn parse_file(file: &str) -> PuzzleInput {
    let (mut seed, mut start, mut length) = (String::new(), 0, 0);

    for line in file.lines() {
        let (k, v) = line.split_once(":").unwrap();
        let v = v.trim();
        match k.trim() {
            "Seed" => seed = v.to_string(),
            "Password start" => start = v.parse().unwrap(),
            "Password length" => length = v.parse().unwrap(),
            _ => unreachable!(),
        }
    }
    PuzzleInput { seed, password_start: start, password_length: length }
}

fn expand(puzzle_input: &PuzzleInput) -> String {
    let PuzzleInput { seed, password_start, password_length } = puzzle_input;
    let mut word = String::from(seed);
    let mut idx = 0;
    while word.len() < password_start + password_length {
        let chars: String = word[idx..(idx + idx + 1)].chars().rev().collect();
        word += &*chars;
        // println!("{word:?}");
        idx += 1;
    }
    word.chars().skip(password_start-1).take(*password_length).collect()
}

fn main() {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day08.txt"));
    let pi = parse_file(&file);
    let part1 = expand(&pi);
    println!("{part1:?}");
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
        let file = read_file("day08_example.txt");
        let config = parse_file(&file);
        let word = expand(&config);
        println!("{word:?}");
    }
}