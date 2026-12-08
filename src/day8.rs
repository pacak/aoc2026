use aoc_runner_derive::{aoc, aoc_generator};

#[derive(Debug, Clone)]
struct Seed {
    seed: String,
    start: usize,
    length: usize,
}

#[aoc_generator(day8)]
fn parse(input: &str) -> Seed {
    let mut r = input.lines();
    let seed = r
        .next()
        .unwrap()
        .split_whitespace()
        .last()
        .unwrap()
        .to_owned();
    let start = r
        .next()
        .unwrap()
        .split_whitespace()
        .last()
        .unwrap()
        .parse()
        .unwrap();
    let length = r
        .next()
        .unwrap()
        .split_whitespace()
        .last()
        .unwrap()
        .parse()
        .unwrap();

    Seed {
        seed,
        start,
        length,
    }
}

#[aoc(day8, part1)]
fn part1(input: &Seed) -> String {
    let mut pass = input.seed.clone();
    let mut snip = String::new();

    for i in 0.. {
        snip.clear();
        let frag = i..i * 2 + 1;
        snip.push_str(&pass[frag.clone()]);
        pass.extend(snip.chars().rev());
        if pass.len() > input.start + input.length {
            break;
        }
    }
    pass[input.start - 1..input.start + input.length - 1].to_owned()
}

#[aoc(day8, part2)]
fn part2(input: &Seed) -> String {
    // character in i-th position
    // start length + 1 + 1+2 + 1+2+3 + ...
    // 1. subtract starting length
    // 1 + 1+2 + 1+2+3 + 1+2+3+4 + ...
    //     1
    //    1 2
    //   1 2 3
    //  1 2 3 4
    // ...
    //
    // Those are triangular numbers
    //
    // offset for row n is T(n) = n(n+1)/2

    let mut pass = String::new();
    for l in 0..input.length {
        let mut n = l + input.start - 1 + 100_000_000_000_000;

        //        a b c d e
        //            a
        //           c b
        //          e d c
        //         c a e d
        //        e b c a e
        //       c d e b c a
        //      a c c d e b c
        //     d e a c c d e b
        //    b e d e a c c d e
        //   a c b e d e a c c d
        //  c e a c b e d e a c c
        //
        //  each row R contains R items starting at T(R) and ending at T(R) + R in reverse order
        //  so row R T(R) + R, T(R) + R - 1, ... T(R)
        //  need to correct for seed size
        //  they were copied from

        while n >= input.seed.len() {
            // locate current password letter in triangle `row` with offset `offset`
            let (row, offset) = split_tri(n - input.seed.len());

            // it was taken from position that starts at row + (row - offset)
            let src = 2 * row - offset;
            // it was copied from seed.len()
            assert!(src < n, "{src} < {n}");
            n = src;
        }
        pass.push(input.seed.chars().nth(n).unwrap());
    }
    pass
}

/// for a number N returns a row it is in and the offset
/// numbers are zero based
fn split_tri(v: usize) -> (usize, usize) {
    // v - delta = n*(n+1) / 2
    // solve for n
    let root = (8 * v + 1).isqrt();
    let mut n = (root - 1) / 2;

    // Ensure strict inequality n * (n + 1) < 2 * v
    while n > 0 && n * (n + 1) > 2 * v {
        n -= 1;
    }

    let delta = v - n * (n + 1) / 2;
    (n, delta)
}
#[test]
fn tri_makes_sense() {
    assert_eq!(split_tri(0), (0, 0));
    assert_eq!(split_tri(1), (1, 0));
    assert_eq!(split_tri(2), (1, 1));
    assert_eq!(split_tri(3), (2, 0));
    assert_eq!(split_tri(4), (2, 1));
    assert_eq!(split_tri(5), (2, 2));
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(INPUT)), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(INPUT)), "edebcaac");
    }
}
