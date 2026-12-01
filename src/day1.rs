use std::collections::HashMap;

use aoc_runner_derive::{aoc, aoc_generator};

#[aoc_generator(day1)]
fn parse(input: &str) -> Vec<u32> {
    input.lines().map(|l| l.parse::<u32>().unwrap()).collect()
}

#[aoc(day1, part1)]
fn part1(input: &[u32]) -> u32 {
    let m = input.iter().fold(HashMap::<u32, usize>::new(), |mut m, v| {
        *(m.entry(*v).or_default()) += 1;
        m
    });

    let mut m = m.into_iter().collect::<Vec<_>>();
    m.sort_by_key(|v| std::cmp::Reverse(v.1));
    m.iter().map(|v| v.0).take(3).product::<u32>()
}

#[aoc(day1, part2)]
fn part2(input: &[u32]) -> u32 {
    let m = input.iter().fold(HashMap::<u32, usize>::new(), |mut m, v| {
        *(m.entry(*v).or_default()) += 1;
        m
    });

    let mut m = m.into_iter().collect::<Vec<_>>();
    m.sort_by_key(|v| v.1);
    m.iter().map(|v| v.0).take(3).product::<u32>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(INPUT)), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(INPUT)), 193050);
    }
}
