use aoc_runner_derive::{aoc, aoc_generator};
use z3::{Solver, ast::Int};

#[derive(Debug, Copy, Clone)]
enum Op {
    Add(i64),
    RevSub(i64),
}
#[derive(Debug, Copy, Clone)]
enum Cmp {
    Above(i64),
    Below(i64),
    None,
}

type Inst = (Op, Cmp);

#[aoc_generator(day11)]
fn parse(input: &str) -> Vec<(Op, Cmp)> {
    input
        .lines()
        .map(|l| {
            let l = l.strip_prefix("acc = ").unwrap();

            let mut cond = Cmp::None;
            let l = match l.split_once(" if acc ") {
                Some((l, cmp)) => {
                    cond = if let Some(n) = cmp.strip_prefix("< ") {
                        Cmp::Below(n.parse().unwrap())
                    } else if let Some(n) = cmp.strip_prefix("> ") {
                        Cmp::Above(n.parse().unwrap())
                    } else {
                        todo!("{cmp:?}");
                    };
                    l
                }
                None => l,
            };

            let op = if let Some(add) = l.strip_prefix("acc + ") {
                Op::Add(add.parse().unwrap())
            } else if let Some(sub) = l.strip_suffix(" - acc") {
                Op::RevSub(sub.parse().unwrap())
            } else {
                todo!("{l:?}");
            };
            (op, cond)
        })
        .collect()
}

#[aoc(day11, part1)]
fn part1(input: &[(Op, Cmp)]) -> i64 {
    let mut acc = 2026;
    for &(op, cond) in input {
        match cond {
            Cmp::Above(v) if acc <= v => continue,
            Cmp::Below(v) if acc >= v => continue,
            _ => {}
        }
        acc = match op {
            Op::Add(v) => acc + v,
            Op::RevSub(v) => v - acc,
        }
    }

    acc
}

fn invert(intervals: &[(i64, i64)], op: Op) -> Vec<(i64, i64)> {
    intervals
        .iter()
        .map(|&(lo, hi)| match op {
            Op::Add(v) => (lo - v, hi - v),
            Op::RevSub(v) => (v - hi, v - lo),
        })
        .collect()
}

fn intersect(intervals: &[(i64, i64)], lo: i64, hi: i64) -> Vec<(i64, i64)> {
    intervals
        .iter()
        .filter_map(|&(a, b)| {
            let lo = a.max(lo);
            let hi = b.min(hi);
            (lo <= hi).then_some((lo, hi))
        })
        .collect()
}

fn merge(intervals: &mut Vec<(i64, i64)>) {
    intervals.sort_unstable();
    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(intervals.len());
    for &(lo, hi) in intervals.iter() {
        match merged.last_mut() {
            Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    *intervals = merged;
}

#[aoc(day11, part2)]
fn part2(input: &[(Op, Cmp)]) -> usize {
    // Values that can still lead to 2026 after the instructions seen so far.
    let mut possible = vec![(2026, 2026)];
    let mut new = Vec::new();
    for &(op, cond) in input.iter().rev() {
        new.clear();
        match cond {
            Cmp::None => new.extend(invert(&possible, op)),
            Cmp::Above(a) => {
                new.extend(intersect(&possible, i64::MIN, a));
                new.extend(intersect(
                    &invert(&possible, op),
                    a.saturating_add(1),
                    i64::MAX,
                ));
            }
            Cmp::Below(b) => {
                new.extend(intersect(&possible, b, i64::MAX));
                new.extend(intersect(
                    &invert(&possible, op),
                    i64::MIN,
                    b.saturating_sub(1),
                ));
            }
        }
        merge(&mut new);
        std::mem::swap(&mut possible, &mut new);
    }

    possible
        .iter()
        .map(|&(lo, hi)| (hi - lo + 1) as usize)
        .sum()
}

// well, that didn't work :)
fn part2_z3_short(input: &[(Op, Cmp)]) -> usize {
    let solver = Solver::new();

    let mut vars = Vec::new();
    let mut cur = Int::new_const("acc0");
    for &(op, cond) in input {
        let mut next = Int::new_const(format!("acc{}", vars.len() + 1));
        solver.assert(match (cond, op) {
            (Cmp::Above(a), Op::Add(v)) => next.eq(cur.gt(a).ite(&(&cur + v), &cur)),
            (Cmp::Above(a), Op::RevSub(v)) => next.eq(cur.gt(a).ite(&(v - &cur), &cur)),
            (Cmp::Below(b), Op::Add(v)) => next.eq(cur.lt(b).ite(&(&cur + v), &cur)),
            (Cmp::Below(b), Op::RevSub(v)) => next.eq(cur.lt(b).ite(&(v - &cur), &cur)),
            (Cmp::None, Op::Add(v)) => next.eq(&cur + v),
            (Cmp::None, Op::RevSub(v)) => next.eq(v - &cur),
        });
        std::mem::swap(&mut cur, &mut next);
        vars.push(next);
    }

    solver.assert(cur.eq(2026));
    solver.solutions(&vars, true).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(INPUT)), 3545);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(INPUT)), 40);
    }
}
