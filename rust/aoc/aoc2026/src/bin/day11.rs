#[derive(Clone)]
struct Instruction {
    instruction: isize,
    subtract_from: bool,
    condition: Option<(char, isize)>,
}

fn parse_logistics(file: &str) -> Vec<Instruction> {
    file.lines().map(|line| {
        let (_, instr) = line.split_once(" = ").unwrap();
        let (instr, cond) = instr
            .split_once(" if ")
            .map_or((instr, None), |(i, c)| (i, Some(c)));

        let inst_split: Vec<&str> = instr.split(" ").collect();
        let subtract_from = inst_split[1] == "-";
        let instruction: isize = if subtract_from {
            inst_split[0].parse().unwrap()
        } else {
            inst_split[2].parse().unwrap()
        };

        let condition = cond.map(|c| {
            let w: Vec<&str> = c.split(" ").collect();
            (w[1].chars().next().unwrap(), w[2].parse().unwrap())
        });

        Instruction { instruction, subtract_from, condition }
    }).collect()
}

fn cond_ok(inst: &Instruction, acc: isize) -> bool {
    match inst.condition {
        Some(('<', y)) => acc < y,
        Some(('>', y)) => acc > y,
        _ => true,
    }
}

fn undo(inst: &Instruction, acc: isize) -> Vec<isize> {
    let mut out = vec![];
    // it ran, so undo the math, and the old value must have passed the condition
    let prev = if inst.subtract_from { inst.instruction - acc } else { acc - inst.instruction };
    if cond_ok(inst, prev) { out.push(prev); }
    // it was skipped, so the value is unchanged, and it must have failed the condition
    if !cond_ok(inst, acc) && !out.contains(&acc) { out.push(acc); }
    out
}

fn run(inst: &Instruction, acc: isize) -> isize {
    let ok = cond_ok(inst, acc);
    if !ok { acc }
    else if inst.subtract_from { inst.instruction - acc }
    else { acc + inst.instruction }
}

// Solution scaffolding ---------------------------------
fn part1(item_id: isize, instructions: Vec<Instruction>) -> isize {
    instructions.iter().fold(item_id, |acc, i| run(i, acc))
}

fn part2(item_id: isize, instructions: Vec<Instruction>) -> isize {
    let mut cands = vec![item_id];
    for inst in instructions.iter().rev() {
        cands = cands.iter().flat_map(|&a| undo(inst, a)).collect();
    }
    cands.len() as isize
}

fn main() -> std::io::Result<()> {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day11.txt"));
    let instructions = parse_logistics(&file);
    println!("{:?}", part1(2026, instructions.clone()));
    println!("{:?}", part2(2026, instructions));
    Ok(())
}

// Tests ---------------------------------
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
        let file = read_file("day11_example.txt");
        let instructions = parse_logistics(&file);
        assert_eq!(part1(2026, instructions), 3545)
    }

    #[test]
    fn test_part2() {
        let file = read_file("day11_example.txt");
        let instructions = parse_logistics(&file);
        assert_eq!(part2(2026, instructions), 40)
    }
}
