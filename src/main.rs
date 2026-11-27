use aoc2025::{day01, day02, day03, day04, day05};

static SOLUTIONS: &[(fn(&str) -> String, fn(&str) -> String)] = &[
    (day01::part1, day01::part2),
    (day02::part1, day02::part2),
    (day03::part1, day03::part2),
    (day04::part1, day04::part2),
    (day05::part1, day05::part2),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let day: usize = match std::env::args().nth(1) {
        Some(day) => day.parse()?,
        None => return Err("Usage: cargo run --release -- [day]".into()),
    };

    if day >= SOLUTIONS.len() {
        return Err(format!("Day {day} not yet implemented").into());
    }

    let input = std::fs::read_to_string(format!("inputs/day{day:02}.txt"))?;

    println!("Part 1: {}", SOLUTIONS[day - 1].0(&input));
    println!("Part 2: {}", SOLUTIONS[day - 1].1(&input));

    Ok(())
}
