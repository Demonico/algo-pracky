use std::collections::HashSet;

enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn apply(&self, value: u64) -> u64 {
        match self {
            Button::Append(a) => {
                if value == 0 {
                    *a
                } else {
                    format!("{value}{a}").parse().unwrap()
                }
            }
            Button::Mul(a) => value * a,
            Button::Div(a) => value / a,
            Button::Replace(from, to) => value
                .to_string()
                .replace(from.as_str(), to)
                .parse()
                .unwrap(),
            Button::Oct => to_octal_display(value),
            Button::Bksp => value / 10,
        }
    }
}

fn parse_button(token: &str) -> Button {
    let inner = token.trim_start_matches('[').trim_end_matches(']');

    match inner {
        "oct" => Button::Oct,
        "bksp" => Button::Bksp,
        s if s.starts_with('*') => Button::Mul(s.trim_start_matches('*').parse().unwrap()),
        s if s.starts_with('/') => Button::Div(s.trim_start_matches('/').parse().unwrap()),
        s if s.contains("->") => {
            let (from, to) = s.split_once("->").unwrap();
            Button::Replace(from.to_string(), to.to_string())
        }
        s => Button::Append(s.parse().unwrap()),
    }
}

fn parse_buttons(line: &str) -> Vec<Button> {
    line.split_whitespace().map(parse_button).collect()
}

fn generate_sequences(n: usize) -> Vec<Vec<usize>> {
    let mut all = vec![vec![]];
    let mut level = vec![vec![]];
    for _ in 0..3 {
        let mut next = Vec::new();
        for seq in &level {
            for b in 0..n {
                let mut s = seq.clone();
                s.push(b);
                next.push(s);
            }
        }
        all.extend(next.iter().cloned());
        level = next;
    }
    all
}

fn run_sequence(buttons: &[Button], seq: &[usize]) -> u64 {
    seq.iter().fold(0, |value, &i| buttons[i].apply(value))
}

fn to_octal_display(mut n: u64) -> u64 {
    let mut result = 0;
    let mut place = 1;
    while n > 0 {
        result += (n % 8) * place;
        place *= 10;
        n /= 8;
    }
    result
}

fn part1(text: &str) -> u64 {
    /*
        1. map button indexes to button functions
        2. generate possible button sequences based on indexes
        3. apply the buttons to the sequences and store results in a set
        4. return the sum of the set
    */
    let buttons = parse_buttons(text);
    let sequences: HashSet<u64> = generate_sequences(buttons.len())
        .iter()
        .map(|seq| run_sequence(&buttons, seq))
        .collect();
    sequences.iter().sum()
}

fn main() -> std::io::Result<()> {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day05.txt"));
    println!("{}", part1(file));
    // println!("{}", part2(file));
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

    #[test]
    fn test_part1() {assert_eq!(part1(&read_file("day05_example.txt")), 4268)}
}