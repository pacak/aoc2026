use aoc_runner_derive::{aoc, aoc_generator};

type Barcode = Vec<Option<Line>>;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Line {
    Red,    // (r)
    Orange, // (o)
    Yellow, // (y)
    Green,  // (g),
    Blue,   // (b),
    Violet, // (v),
}

impl Line {
    fn parse(value: char) -> Option<Self> {
        Some(match value {
            'r' => Line::Red,
            'o' => Line::Orange,
            'y' => Line::Yellow,
            'g' => Line::Green,
            'b' => Line::Blue,
            'v' => Line::Violet,
            '?' => return None,
            _ => unreachable!("Invalid input {value:?}?"),
        })
    }
}

#[aoc_generator(day4)]
fn parse(input: &str) -> Vec<Barcode> {
    input
        .lines()
        .map(|l| l.chars().map(Line::parse).collect::<Vec<_>>())
        .collect()
}

// https://mathworld.wolfram.com/ResidueClass.html
fn fits(period: usize, input: &[Option<Line>]) -> bool {
    (0..period).all(|p| {
        let mut xs = input.iter().skip(p).step_by(period).flatten();
        let Some(known) = xs.clone().next() else {
            return true;
        };
        xs.all(|x| x == known)
    })
}

fn with_rc(input: &[Option<Line>]) -> usize {
    (1..).find(|p| fits(*p, input)).unwrap()
}

fn guess_single(input: &[Option<Line>]) -> usize {
    'outer: for period in 1..input.len() + 1 {
        let mut pat = input[..period].to_vec();
        for (pos, bc) in input.iter().enumerate() {
            if pat[pos % period].is_none() {
                pat[pos % period] = *bc;
            }

            let Some(pc) = pat[pos % period] else {
                continue;
            };
            let Some(bc) = bc else {
                continue;
            };
            if pc != *bc {
                continue 'outer;
            }
        }
        return period;
    }
    input.len()
}

#[aoc(day4, part1)]
fn part1(input: &[Barcode]) -> usize {
    input.iter().map(|l| guess_single(l)).sum()
}

#[aoc(day4, part2)]
fn part2(input: &[Barcode]) -> usize {
    let input = input.concat();
    guess_single(&input)
}

#[aoc(day4, part1, residue_class)]
fn part1_rc(input: &[Barcode]) -> usize {
    input.iter().map(|l| with_rc(l)).sum()
}

#[aoc(day4, part2, residue_class)]
fn part2_rc(input: &[Barcode]) -> usize {
    with_rc(&input.concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("?rv")), 2);
        assert_eq!(part1(&parse("rgbrgbrgbr")), 3);
        assert_eq!(part1(&parse("??rv")), 2);
        assert_eq!(part1(&parse("??rv??")), 2);
        assert_eq!(part1(&parse("o??v???y")), 5);
        assert_eq!(part1(&parse("??bg?v??")), 4);
        assert_eq!(part1(&parse("??b?????")), 1);
        assert_eq!(part1(&parse("???")), 1);
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(&parse(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            )),
            16
        );
    }
}
