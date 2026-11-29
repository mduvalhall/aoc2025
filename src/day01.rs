use std::{error, fmt, str};

struct Rotation {
    direction: Direction,
    distance: i32,
}

impl str::FromStr for Rotation {
    type Err = ParseRotationError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let direction = match s.chars().nth(0) {
            Some(c) => c.try_into()?,
            None => return Err("Rotation must start with a direction".into()),
        };
        let distance: i32 = s
            .trim_start_matches(['L', 'R'])
            .parse()
            .map_err(|_| "Distance must be an integer")?;
        Ok(Self {
            direction,
            distance,
        })
    }
}

#[derive(Debug)]
enum Direction {
    Left,
    Right,
}

impl TryFrom<char> for Direction {
    type Error = ParseRotationError;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'L' => Ok(Self::Left),
            'R' => Ok(Self::Right),
            _ => Err("Direction must be either L or R".into()),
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
        state = match rotation.direction {
            Direction::Left => state - rotation.distance,
            Direction::Right => state + rotation.distance,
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
        zero_count += match rotation.direction {
            Direction::Left => (((100 - state) % 100) + rotation.distance) / 100,
            Direction::Right => (state + rotation.distance) / 100,
        };
        state = match rotation.direction {
            Direction::Left => state - rotation.distance,
            Direction::Right => state + rotation.distance,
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
