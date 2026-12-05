fn process_line(text: &str) -> i32 {
    'candidates: for p in 1..text.len() {
        let mut slots = vec![None; p];
        for (i, &b) in text.as_bytes().iter().enumerate() {
            if b == b'?' {
                continue
            }
            match slots[i % p] {
                None => slots[i % p] = Some(b),
                Some(existing) if existing != b => continue 'candidates,
                Some(_) => ()
            }
        }
        return p as i32;
    }
    text.len() as i32
}

fn part1(input: &str) -> i32 {
    input.lines().map(|l| process_line(l)).sum()
}

fn part2(input: &str) -> i32 {
    let text = input.lines().collect::<String>();
    process_line(&text)
}

fn main() -> std::io::Result<()> {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day04.txt"));
    println!("{}", part1(file));
    println!("{}", part2(file));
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
    fn test_process_line() {
        let file = read_file("day04_example.txt");
        let line_vals: Vec<i32> = file.lines().map(|l| process_line(l)).collect();
        println!("{:?}", line_vals)
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&read_file("day04_example.txt")), 16)
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&read_file("day04_example_part2.txt")), 16)
    }
}