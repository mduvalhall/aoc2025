use std::{env, error, str};

use aoc2025::{AocResult, day01, day02};

type Solver = fn(&str) -> AocResult;
static SOLUTIONS: &[(Solver, Solver)] =
    &[(day01::part1, day01::part2), (day02::part1, day02::part2)];

#[derive(Default)]
enum Part {
    #[default]
    Both,
    First,
    Second,
}

impl str::FromStr for Part {
    type Err = Box<dyn error::Error>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let i: usize = s.parse()?;
        match i {
            1 => Ok(Self::First),
            2 => Ok(Self::Second),
            _ => Err("Part can only be 1 or 2".into()),
        }
    }
}

fn main() -> Result<(), Box<dyn error::Error>> {
    let day: usize = match env::args().nth(1) {
        Some(day) => day.parse()?,
        None => return Err("Usage: cargo run --release -- [day]".into()),
    };

    let part: Part = match env::args().nth(2) {
        Some(part) => part.parse()?,
        None => Part::default(),
    };

    if day > SOLUTIONS.len() {
        return Err(format!("Day {day} not yet implemented").into());
    }

    let input = std::fs::read_to_string(format!("inputs/day{day:02}.txt"))?;

    if matches!(part, Part::Both | Part::First) {
        println!("Part 1: {}", SOLUTIONS[day - 1].0(&input)?);
    }
    if matches!(part, Part::Both | Part::Second) {
        println!("Part 2: {}", SOLUTIONS[day - 1].1(&input)?);
    }

    Ok(())
}
