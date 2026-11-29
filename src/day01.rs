use std::{error, fmt, str};

enum Rotation {
    Left(i32),
    Right(i32),
}

impl str::FromStr for Rotation {
    type Err = ParseRotationError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() < 2 {
            Err("Rotation must be at least 2 characters")?;
        }
        let mut chars = s.chars();
        let (direction, distance) = (chars.next().unwrap(), chars.collect::<String>());
        let distance: i32 = distance.parse().map_err(|_| "Distance should be an i32")?;
        match direction {
            'L' => Ok(Self::Left(distance)),
            'R' => Ok(Self::Right(distance)),
            _ => Err("Direction should be either L or R")?,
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
    input.lines().map(|l| l.parse::<Rotation>()).collect()
}

pub fn part1(input: &str) -> Result<String, Box<dyn error::Error>> {
    let rotations = parse_input(input)?;
    let mut state: i32 = 50;
    let mut zero_count = 0;
    for rotation in rotations {
        state = match rotation {
            Rotation::Left(distance) => state - distance,
            Rotation::Right(distance) => state + distance,
        }
        .rem_euclid(100);
        if state % 100 == 0 {
            zero_count += 1;
        }
    }
    Ok(zero_count.to_string())
}

pub fn part2(input: &str) -> Result<String, Box<dyn error::Error>> {
    let rotations = parse_input(input)?;
    let mut state: i32 = 50;
    let mut zero_count = 0;
    for rotation in rotations {
        zero_count += match rotation {
            Rotation::Left(distance) => (((100 - state) % 100) + distance) / 100,
            Rotation::Right(distance) => (state + distance) / 100,
        };
        state = match rotation {
            Rotation::Left(distance) => state - distance,
            Rotation::Right(distance) => state + distance,
        }
        .rem_euclid(100);
    }
    Ok(zero_count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &'static str = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT).unwrap(), "3".to_string())
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT).unwrap(), "6".to_string())
    }
}
