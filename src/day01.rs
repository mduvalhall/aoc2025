use std::{error, fmt, str};

use crate::AocResult;

const START: i32 = 50;
const DIAL_SIZE: i32 = 100;

enum Rotation {
    Left(i32),
    Right(i32),
}

impl str::FromStr for Rotation {
    type Err = ParseRotationError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        let direction = match chars.next() {
            Some(c) => c,
            None => return Err("Rotation must start with direction".into()),
        };
        let distance: i32 = match chars.as_str().parse() {
            Ok(d) => d,
            Err(_) => return Err("Distance must be an i32".into()),
        };
        match direction {
            'L' => Ok(Self::Left(distance)),
            'R' => Ok(Self::Right(distance)),
            _ => Err("Direction should be either L or R".into()),
        }
    }
}

#[derive(Debug)]
struct ParseRotationError(&'static str);
impl error::Error for ParseRotationError {}

impl From<&'static str> for ParseRotationError {
    fn from(s: &'static str) -> Self {
        Self(s)
    }
}

impl fmt::Display for ParseRotationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

fn parse_input(input: &str) -> Result<Vec<Rotation>, ParseRotationError> {
    input.lines().map(|l| l.parse()).collect()
}

pub fn part1(input: &str) -> AocResult {
    simulate(input, |rotation, state| {
        let position = match rotation {
            Rotation::Left(distance) => state.position - distance,
            Rotation::Right(distance) => state.position + distance,
        }
        .rem_euclid(DIAL_SIZE);
        let zero_count = if position == 0 {
            state.zero_count + 1
        } else {
            state.zero_count
        };
        State {
            zero_count,
            position,
        }
    })
}

pub fn part2(input: &str) -> AocResult {
    simulate(input, |rotation, state| match rotation {
        Rotation::Left(distance) => State {
            zero_count: (((DIAL_SIZE - state.position).rem_euclid(DIAL_SIZE) + distance)
                / DIAL_SIZE)
                + state.zero_count,
            position: (state.position - distance).rem_euclid(DIAL_SIZE),
        },
        Rotation::Right(distance) => State {
            zero_count: ((state.position + distance) / DIAL_SIZE) + state.zero_count,
            position: (state.position + distance).rem_euclid(DIAL_SIZE),
        },
    })
}

struct State {
    zero_count: i32,
    position: i32,
}

fn simulate(input: &str, apply: impl Fn(Rotation, State) -> State) -> AocResult {
    let rotations = parse_input(input)?;
    let mut state = State {
        zero_count: 0,
        position: START,
    };
    for rotation in rotations {
        state = apply(rotation, state);
    }
    Ok(state.zero_count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT).unwrap(), "3")
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT).unwrap(), "6")
    }
}
