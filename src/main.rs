use std::error::Error;

use aoc2025::day01;

type Solver = fn(&str) -> Result<String, Box<dyn Error>>;

static SOLUTIONS: &[(Solver, Solver)] = &[(day01::part1, day01::part2)];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let day: usize = match std::env::args().nth(1) {
        Some(day) => day.parse()?,
        None => return Err("Usage: cargo run --release -- [day]".into()),
    };

    if day > SOLUTIONS.len() {
        return Err(format!("Day {day} not yet implemented").into());
    }

    let input = std::fs::read_to_string(format!("inputs/day{day:02}.txt"))?;

    println!("Part 1: {}", SOLUTIONS[day - 1].0(&input)?);
    println!("Part 2: {}", SOLUTIONS[day - 1].1(&input)?);

    Ok(())
}
