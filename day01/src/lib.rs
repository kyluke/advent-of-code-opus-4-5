//! Day 1: Secret Entrance
//!
//! Simulate a safe dial with 100 positions (0-99).
//! Count how many times the dial lands on 0 after rotations.

/// Represents a rotation direction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
}

/// Represents a single rotation instruction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rotation {
    pub direction: Direction,
    pub distance: u32,
}

impl Rotation {
    /// Parse a rotation from a string like "L68" or "R48"
    pub fn parse(s: &str) -> Self {
        let s = s.trim();
        let direction = match s.chars().next() {
            Some('L') => Direction::Left,
            Some('R') => Direction::Right,
            _ => panic!("Invalid direction: {}", s),
        };
        let distance: u32 = s[1..].parse().expect("Invalid distance");
        Rotation { direction, distance }
    }
}

/// Parse all rotations from input
pub fn parse_input(input: &str) -> Vec<Rotation> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(Rotation::parse)
        .collect()
}

/// Simulate the dial and count how many times it lands on 0
pub fn count_zeros(rotations: &[Rotation]) -> u32 {
    let mut position: i32 = 50; // Dial starts at 50
    let mut zero_count = 0;

    for rotation in rotations {
        let delta = rotation.distance as i32;
        position = match rotation.direction {
            Direction::Left => position - delta,
            Direction::Right => position + delta,
        };
        // Wrap around using modulo (handle negative values)
        position = position.rem_euclid(100);

        if position == 0 {
            zero_count += 1;
        }
    }

    zero_count
}

/// Solve part 1: count times dial lands on 0
pub fn solve_part1(input: &str) -> u32 {
    let rotations = parse_input(input);
    count_zeros(&rotations)
}

/// Optimized single-pass solution - no allocations
pub fn solve_part1_fast(input: &str) -> u32 {
    let bytes = input.as_bytes();
    let mut position: i32 = 50;
    let mut zero_count: u32 = 0;
    let mut i = 0;
    let len = bytes.len();

    while i < len {
        // Skip whitespace/newlines
        while i < len && (bytes[i] == b'\n' || bytes[i] == b'\r' || bytes[i] == b' ') {
            i += 1;
        }
        if i >= len {
            break;
        }

        // Parse direction
        let is_left = bytes[i] == b'L';
        i += 1;

        // Parse number directly from bytes
        let mut distance: i32 = 0;
        while i < len && bytes[i].is_ascii_digit() {
            distance = distance * 10 + (bytes[i] - b'0') as i32;
            i += 1;
        }

        // Apply rotation
        if is_left {
            position -= distance;
        } else {
            position += distance;
        }

        // Fast modulo for position in [0, 100)
        position = position.rem_euclid(100);

        if position == 0 {
            zero_count += 1;
        }
    }

    zero_count
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = "\
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
";

    #[test]
    fn test_parse_rotation() {
        let rot = Rotation::parse("L68");
        assert_eq!(rot.direction, Direction::Left);
        assert_eq!(rot.distance, 68);

        let rot = Rotation::parse("R48");
        assert_eq!(rot.direction, Direction::Right);
        assert_eq!(rot.distance, 48);
    }

    #[test]
    fn test_parse_input() {
        let rotations = parse_input(EXAMPLE_INPUT);
        assert_eq!(rotations.len(), 10);
        assert_eq!(rotations[0].direction, Direction::Left);
        assert_eq!(rotations[0].distance, 68);
    }

    #[test]
    fn test_dial_movement_step_by_step() {
        // Verify each step from the example
        let mut position: i32 = 50;

        // L68: 50 -> 82
        position = (position - 68).rem_euclid(100);
        assert_eq!(position, 82);

        // L30: 82 -> 52
        position = (position - 30).rem_euclid(100);
        assert_eq!(position, 52);

        // R48: 52 -> 0
        position = (position + 48).rem_euclid(100);
        assert_eq!(position, 0);

        // L5: 0 -> 95
        position = (position - 5).rem_euclid(100);
        assert_eq!(position, 95);

        // R60: 95 -> 55
        position = (position + 60).rem_euclid(100);
        assert_eq!(position, 55);

        // L55: 55 -> 0
        position = (position - 55).rem_euclid(100);
        assert_eq!(position, 0);

        // L1: 0 -> 99
        position = (position - 1).rem_euclid(100);
        assert_eq!(position, 99);

        // L99: 99 -> 0
        position = (position - 99).rem_euclid(100);
        assert_eq!(position, 0);

        // R14: 0 -> 14
        position = (position + 14).rem_euclid(100);
        assert_eq!(position, 14);

        // L82: 14 -> 32
        position = (position - 82).rem_euclid(100);
        assert_eq!(position, 32);
    }

    #[test]
    fn test_example_part1() {
        assert_eq!(solve_part1(EXAMPLE_INPUT), 3);
    }

    #[test]
    fn test_wrap_around_left_from_zero() {
        // If at 5, L10 -> 95
        let _input = "L45\nL10\n"; // 50 - 45 = 5, then 5 - 10 = 95
        let mut pos: i32 = 50;
        pos = (pos - 45).rem_euclid(100);
        assert_eq!(pos, 5);
        pos = (pos - 10).rem_euclid(100);
        assert_eq!(pos, 95);
    }

    #[test]
    fn test_wrap_around_right_from_99() {
        // Going right from 99 wraps to 0
        let input = "R49\nR1\n"; // 50 + 49 = 99, then 99 + 1 = 0
        assert_eq!(solve_part1(input), 1);
    }

    #[test]
    fn test_fast_version_matches_original() {
        assert_eq!(solve_part1_fast(EXAMPLE_INPUT), solve_part1(EXAMPLE_INPUT));
        assert_eq!(solve_part1_fast(EXAMPLE_INPUT), 3);
    }

    #[test]
    fn test_fast_version_edge_cases() {
        let input = "R49\nR1\n";
        assert_eq!(solve_part1_fast(input), 1);

        let input2 = "L50\n"; // 50 - 50 = 0
        assert_eq!(solve_part1_fast(input2), 1);
    }
}
