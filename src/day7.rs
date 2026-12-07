use std::collections::{BTreeMap, HashMap};

use ndarray::{Array1, Array2};
use ndarray_linalg::LeastSquaresSvd;

use aoc_runner_derive::{aoc, aoc_generator};

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x as i64, self.y as i64)
    }
}

impl std::ops::Add for Point {
    type Output = Point;

    fn add(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::Mul<f64> for Point {
    type Output = Point;

    fn mul(self, rhs: f64) -> Self::Output {
        Point {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl std::ops::Div<f64> for Point {
    type Output = Point;

    fn div(self, rhs: f64) -> Self::Output {
        Point {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

#[derive(Debug, Clone)]
enum Hint {
    At(Point),
    Offset(Point, String), // doesn't have to own the input name, that's a harness limitation :(,
    Between(String, String),
}

#[aoc_generator(day7)]
fn parse(input: &str) -> Vec<(String, Hint)> {
    fn parse(input: &str) -> f64 {
        input.parse().unwrap()
    }
    fn parse_point(pos: &str) -> Point {
        let (x, y) = pos.split_once(',').unwrap();
        Point {
            x: parse(x),
            y: parse(y),
        }
    }

    input
        .lines()
        .map(|l| {
            let (name, l) = l.split_once(" is ").unwrap();
            let name = name.to_owned();
            if let Some(pos) = l.strip_prefix("at ") {
                (name, Hint::At(parse_point(pos)))
            } else if let Some((offset, base)) = l.split_once(" from ") {
                (name, Hint::Offset(parse_point(offset), base.to_owned()))
            } else if let Some(between) = l.strip_prefix("between ") {
                let (first, second) = between.split_once(" and ").unwrap();
                let (first, second) = if first < second {
                    (first, second)
                } else {
                    (second, first)
                };
                (name, Hint::Between(first.to_owned(), second.to_owned()))
            } else {
                todo!("{l:?}")
            }
        })
        .collect()
}

#[aoc(day7, part1)]
fn part1(input: &[(String, Hint)]) -> Point {
    solve(input)
}

fn solve_linear(input: &[(String, Hint)]) -> Point {
    let nodes = input
        .iter()
        .fold(BTreeMap::<&str, usize>::new(), |mut m, (name, r)| {
            let l = m.len();
            m.entry(name).or_insert(l);
            match r {
                Hint::At(_) => {}
                Hint::Offset(_, o) => {
                    let l = m.len();
                    m.entry(o).or_insert(l);
                }
                Hint::Between(p1, p2) => {
                    let l = m.len();
                    m.entry(p1).or_insert(l);
                    let l = m.len();
                    m.entry(p2).or_insert(l);
                }
            }
            m
        });

    // we are going to solve a system of linear equation
    // A * x = b
    let mut a: Array2<f64> = Array2::zeros((input.len(), nodes.len()));
    let mut bx = Vec::new();
    let mut by = Vec::new();

    for (ix, (name, rule)) in input.iter().enumerate() {
        let to_id = |n: &str| (ix, nodes[n]);
        match rule {
            Hint::At(point) => {
                // name = C
                // name * 1 = C
                a[to_id(name)] = 1.0;
                bx.push(point.x);
                by.push(point.y);
            }
            Hint::Offset(point, other) => {
                // name = other + C
                // name * 1 + other * (-1) = C
                a[to_id(name)] = 1.0;
                a[to_id(other)] = -1.0;
                bx.push(point.x);
                by.push(point.y);
            }
            Hint::Between(p1, p2) => {
                // name = (p1 + p2) / 2
                // name * 1 + p1 * (-0.5) + p2 * (-0.5) = 0
                a[to_id(name)] = 1.0;
                a[to_id(p1)] = -0.5;
                a[to_id(p2)] = -0.5;
                bx.push(0.0);
                by.push(0.0);
            }
        }
    }

    let bx: Array1<f64> = Array1::from_vec(bx);
    let by: Array1<f64> = Array1::from_vec(by);

    let sx = a.least_squares(&bx).unwrap();
    let sy = a.least_squares(&by).unwrap();

    Point {
        x: (&sx.solution)[nodes["X"]],
        y: (&sy.solution)[nodes["X"]],
    }
}

fn solve(input: &[(String, Hint)]) -> Point {
    let unknown = input.to_vec();
    let mut known = HashMap::<String, Point>::new();

    loop {
        let before = known.len();
        for (name, p) in &unknown {
            match p {
                Hint::At(point) => {
                    known.insert(name.clone(), *point);
                }
                Hint::Offset(offset, base) => {
                    if let Some(base) = known.get(base) {
                        known.insert(name.clone(), *offset + *base);
                    }
                }
                Hint::Between(b1, b2) => {
                    if let (Some(b1), Some(b2)) = (known.get(b1), known.get(b2)) {
                        known.insert(name.clone(), (*b1 + *b2) / 2.0);
                    }
                }
            }
        }

        assert!(before != known.len(), "Can't advance?");

        if let Some(goal) = known.get("SHOVEL") {
            return *goal;
        }
    }
}

#[aoc(day7, part2)]
fn part2(input: &[(String, Hint)]) -> Point {
    solve_linear(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B\n";

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(INPUT)),
            Point {
                x: 10185.0,
                y: 13797.0
            }
        );
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
    // }
}
