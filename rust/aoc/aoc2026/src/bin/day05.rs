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
    fn press(&self, value: u64) -> u64 {
        let result = self.apply(value);
        if result > 9999 { value } else { result }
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

// One round: press every button on every frontier value.
// Returns only the results that haven't been seen before.
fn expand(frontier: &[u64], buttons: &[Button], seen: &mut HashSet<u64>) -> Vec<u64> {
    let mut next = Vec::new();
    for &value in frontier {
        for button in buttons {
            let result = button.press(value);
            if seen.insert(result) {
                next.push(result);
            }
        }
    }
    next
}

// Repeat rounds up to the press limit and return every value reached.
fn reachable(buttons: &[Button], max_presses: u32) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..max_presses {
        frontier = expand(&frontier, buttons, &mut seen);
        if frontier.is_empty() {
            break;
        }
    }
    seen
}

/*
    1. map button indexes to button functions
    2. generate possible button sequences based on indexes
    3. apply the buttons to the sequences and store results in a set
    4. return the sum of the set
*/
fn solve(buttons: &[Button], max_presses: u32) -> u64 {
    reachable(buttons, max_presses).iter().sum()
}

fn main() -> std::io::Result<()> {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day05.txt"));
    let buttons = parse_buttons(file);
    let part1 = solve(&buttons, 3);
    println!("{part1}");
    let part2 = solve(&buttons, u32::MAX);
    println!("{part2}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT_DIR: &str = env!("AOC_INPUT_DIR");

    fn get_buttons(name: &str) -> Vec<Button> {
        let file = std::fs::read_to_string(format!("{INPUT_DIR}/2026/{name}"))
            .unwrap_or_else(|e| panic!("could not read {name}: {e}"));
        parse_buttons(&file)
    }

    #[test]
    fn test_part1() {
        assert_eq!(solve(&get_buttons("day05_example.txt"), 3), 4268)
    }

    #[test]
    fn test_part2() {
        assert_eq!(solve(&get_buttons("day05_example.txt"), u32::MAX), 35332647)
    }
}
