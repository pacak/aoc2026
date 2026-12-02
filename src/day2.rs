use aoc_runner_derive::{aoc, aoc_generator};

#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Waypoint {
    Red,    // (r)
    Orange, // (o)
    Yellow, // (y)
    Green,  // (g),
    Blue,   // (b),
    Violet, // (v),
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => unreachable!("Invalid input {value:?}?"),
        }
    }
}

impl From<u32> for Waypoint {
    fn from(value: u32) -> Self {
        const POINTS: &[Waypoint] = &[
            Waypoint::Red,
            Waypoint::Orange,
            Waypoint::Yellow,
            Waypoint::Green,
            Waypoint::Blue,
            Waypoint::Violet,
        ];
        POINTS[value as usize]
    }
}

impl Waypoint {
    const COUNT: u32 = 6;
    fn steps_to(self, next: Waypoint) -> u32 {
        (next as u32 + Self::COUNT - 1 - self as u32) % Self::COUNT + 1
    }
}

#[aoc_generator(day2)]
fn parse(input: &str) -> Vec<Waypoint> {
    input.chars().map(Waypoint::from).collect()
}

#[aoc(day2, part1)]
fn part1(input: &[Waypoint]) -> u32 {
    let mut current = Waypoint::Red;
    let mut distance = 0;
    for next in input.iter().copied() {
        distance += current.steps_to(next);
        current = next;
    }
    distance
}

#[aoc(day2, part2)]
fn part2(input: &[Waypoint]) -> u32 {
    let mut input = input.to_vec();
    input.sort_by_key(|w| std::cmp::Reverse(Waypoint::Red.steps_to(*w)));
    part1(&input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("obbvb")), 16);
        assert_eq!(part1(&parse("roygbv")), 11);
        assert_eq!(part1(&parse("vbgyor")), 30);
        assert_eq!(part1(&parse("vvvvvv")), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("rybryb")), 32);
        assert_eq!(part2(&parse("vrvbvg")), 33);
        assert_eq!(part2(&parse("groovyyoyo")), 55);
        assert_eq!(part2(&parse("roygbvroygbvroygbv")), 103);
    }
}
