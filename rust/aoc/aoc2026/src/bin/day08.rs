#[derive(Debug, Clone)]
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

// Number of characters appended before chunk k starts: k * (k + 1) / 2
fn tri(k: u64) -> u64 {
    k * (k + 1) / 2
}

// Largest k with tri(k) <= q, i.e. the chunk that contains position q
// (q counts from the end of the seed).
fn chunk_of(q: u64) -> u64 {
    let (mut lo, mut hi) = (0u64, 1u64 << 31);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if tri(mid) <= q {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

// Character at 0-indexed position p of the fully expanded string,
fn char_at(seed: &[u8], mut p: u64) -> u8 {
    let seed_len = seed.len() as u64;
    while p >= seed_len {
        let q = p - seed_len; // position within the appended text
        let k = chunk_of(q); // which chunk holds it
        let j = q - tri(k); // offset inside that chunk (0..=k)
        p = 2 * k - j; // the chunk is word[k..=2k] reversed, so this is its source
    }
    seed[p as usize]
}

fn expand(puzzle_input: &PuzzleInput) -> String {
    let PuzzleInput { seed, password_start, password_length } = puzzle_input;
    let seed = seed.as_bytes();
    let start = (*password_start - 1) as u64; // convert to 0-indexed
    (start..start + *password_length as u64)
        .map(|p| char_at(seed, p) as char)
        .collect()
}

fn main() {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day08.txt"));
    let pi = parse_file(&file);
    let part1 = expand(&pi);
    println!("{part1:?}");
    let mut pi2 = pi.clone();
    pi2.password_start += 100000000000000;
    let part2 = expand(&pi2);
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
        let file = read_file("day08_example.txt");
        let config = parse_file(&file);
        let word = expand(&config);
        assert_eq!(word, "dceacbed")
    }

    #[test]
    fn test_part2() {
        let file = read_file("day08_example.txt");
        let mut config = parse_file(&file);
        config.password_start += 100000000000000;
        let word = expand(&config);
        assert_eq!(word, "edebcaac")
    }
}