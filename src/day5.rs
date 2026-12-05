use std::collections::BTreeSet;

use aoc_runner_derive::{aoc, aoc_generator};

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(usize),
    Mul(usize),
    Div(usize),
    Subst(usize, usize),
    Oct,
}

#[aoc_generator(day5)]
fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|x| {
            let text = x.strip_circumfix("[", "]").unwrap();
            if let Some(num) = text.strip_prefix("/") {
                Button::Div(num.parse().unwrap())
            } else if let Some(num) = text.strip_prefix("*") {
                Button::Mul(num.parse().unwrap())
            } else if text == "oct" {
                Button::Oct
            } else if text == "bksp" {
                Button::Div(10)
            } else {
                if let Some((from, to)) = text.split_once("->") {
                    Button::Subst(from.parse().unwrap(), to.parse().unwrap())
                } else {
                    Button::Append(text.parse().unwrap())
                }
            }
        })
        .collect()
}

fn eval(v: usize, button: &Button) -> usize {
    match button {
        Button::Append(d) => v * 10 + d,
        Button::Mul(d) => v * d,
        Button::Div(d) => v / d,
        Button::Subst(f, t) => v
            .to_string()
            .replace(&f.to_string(), &t.to_string())
            .parse()
            .unwrap(),
        Button::Oct => format!("{v:o}").parse().unwrap(),
    }
}

#[aoc(day5, part1)]
fn part1(input: &[Button]) -> usize {
    let mut cur = BTreeSet::<usize>::new();
    let mut new = Vec::<usize>::new();
    cur.insert(0);
    for _ in 0..3 {
        for v in cur.iter().copied() {
            for button in input {
                new.push(eval(v, button))
            }
        }
        cur.extend(new.drain(..));
    }
    cur.into_iter().sum()
}

#[aoc(day5, part2)]
fn part2(input: &[Button]) -> usize {
    let mut cur = BTreeSet::new();
    cur.insert(0);
    let mut next = vec![0usize];
    let mut new = Vec::<usize>::new();
    while !next.is_empty() {
        for v in next.drain(..) {
            for button in input {
                let v = eval(v, button);
                if v > 9999 || cur.contains(&v) {
                    continue;
                }
                new.push(v);
                cur.insert(v);
            }
        }
        std::mem::swap(&mut next, &mut new);
    }
    cur.into_iter().sum()
}

#[aoc(day5, part2, pf)]
fn part2_pf(buttons: &[Button]) -> usize {
    use pathfinding::directed::bfs::bfs_reach;
    bfs_reach(0, |&v| {
        buttons.iter().filter_map(move |button| {
            let next = eval(v, button);
            (next < 10000).then_some(next)
        })
    })
    .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUTTONS: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(BUTTONS)), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(BUTTONS)), 35332647);
    }
}
