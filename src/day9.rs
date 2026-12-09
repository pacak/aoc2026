#![allow(clippy::unnecessary_find_map)]

use std::collections::BTreeMap;

use aoc_runner_derive::{aoc, aoc_generator};
use grid::Grid;

// # is an obstruction; no traces can pass through this tile.
// . is a damaged trace. A trace clearly was supposed to be here, but you can't tell what shape it needs to be.
// | is a vertical trace. It connects to the tiles above and below it.
// - is a horizontal trace. It connects to its left and right.
// The last four types of tiles are all corner-shaped traces:
//     F connects to the tile below it and the tile to the right.
//     7 connects to the tile below it and the tile to the left.
//     L connects to the tile above it and the tile to the right.
//     J connects to the tile above it and the tile to the left.

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Cell {
    Block,
    Damaged,
    WireUD,
    WireLR,
    WireDR,
    WireDL,
    WireUR,
    WireUL,
}

impl Cell {
    fn has_wire(self, dir: Dir) -> bool {
        use Cell as C;
        use Dir as D;

        matches!(
            (self, dir),
            (C::WireUD, D::U | D::D)
                | (C::WireLR, D::R | D::L)
                | (C::WireDR, D::R | D::D)
                | (C::WireDL, D::D | D::L)
                | (C::WireUR, D::U | D::R)
                | (C::WireUL, D::U | D::L)
        )
    }

    fn from_dirs(dirs: [bool; 4]) -> Self {
        use Cell as C;

        match dirs {
            [true, false, true, false] => C::WireUD,
            [false, true, false, true] => C::WireLR,
            [false, true, true, false] => C::WireDR,
            [false, false, true, true] => C::WireDL,
            [true, true, false, false] => C::WireUR,
            [true, false, false, true] => C::WireUL,
            _ => unreachable!("invalid directions {dirs:?}"),
        }
    }
}

#[allow(unused)]
fn pp(input: &Grid<Cell>, highlight: Option<(isize, isize)>) {
    let mut out = String::new();
    for row in 0..input.rows() {
        for (col, cell) in input.iter_row(row).enumerate() {
            if highlight == Some((col as isize, row as isize)) {
                out.push_str("\x1b[32m");
                out.push(cell.to_char());
                out.push_str("\x1b[0m");
            } else {
                out.push(cell.to_char());
            }
        }
        out.push('\n');
    }
    println!("{out}");
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum LocalView {
    NoWire,
    Wire,
    Unknown,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Dir {
    U,
    R,
    D,
    L,
}

impl Dir {
    const ALL: [Dir; 4] = [Dir::U, Dir::R, Dir::D, Dir::L];

    fn idx(self) -> usize {
        self as usize
    }

    fn opposite(self) -> Dir {
        match self {
            Dir::U => Dir::D,
            Dir::R => Dir::L,
            Dir::D => Dir::U,
            Dir::L => Dir::R,
        }
    }

    fn step(self) -> (isize, isize) {
        match self {
            Dir::U => (-1, 0),
            Dir::R => (0, 1),
            Dir::D => (1, 0),
            Dir::L => (0, -1),
        }
    }
}

#[aoc_generator(day9)]
fn parse(input: &str) -> Grid<Cell> {
    let cols = input.split_once('\n').unwrap().0.len();

    let v = input
        .lines()
        .flat_map(|l| {
            l.chars().map(|c| match c {
                '#' => Cell::Block,
                '.' => Cell::Damaged,
                '|' => Cell::WireUD,
                '-' => Cell::WireLR,
                'F' => Cell::WireDR,
                '7' => Cell::WireDL,
                'L' => Cell::WireUR,
                'J' => Cell::WireUL,
                _ => unreachable!("Wrong char {c:?}?"),
            })
        })
        .collect();

    Grid::from_vec(v, cols)
}

fn forced(a: LocalView, b: LocalView, c: LocalView, d: LocalView) -> Option<Cell> {
    use Cell as C;
    use LocalView as L;
    Some(match (a, b, c, d) {
        // blocked corners
        (L::NoWire, _, _, L::NoWire) => C::WireDR,
        (L::NoWire, L::NoWire, _, _) => C::WireDL,
        (_, L::NoWire, L::NoWire, _) => C::WireUL,
        (_, _, L::NoWire, L::NoWire) => C::WireUR,

        // blocked straight
        (L::NoWire, _, L::NoWire, _) => C::WireLR,
        (_, L::NoWire, _, L::NoWire) => C::WireUD,

        // forced corners
        (L::Wire, _, _, L::Wire) => C::WireUL,
        (L::Wire, L::Wire, _, _) => C::WireUR,
        (_, L::Wire, L::Wire, _) => C::WireDR,
        (_, _, L::Wire, L::Wire) => C::WireDL,

        // forced straight
        (L::Wire, _, L::Wire, _) => C::WireUD,
        (_, L::Wire, _, L::Wire) => C::WireLR,
        _ => return None,
    })
}

fn surround(a: Cell, b: Cell, c: Cell, d: Cell) -> [LocalView; 4] {
    use Cell as C;
    use LocalView as L;

    // one up. is there a wire facing down?
    let a = match a {
        C::Block => L::NoWire,
        C::Damaged => L::Unknown,
        C::WireUD | C::WireDR | C::WireDL => L::Wire,
        C::WireLR | C::WireUR | C::WireUL => L::NoWire,
    };

    // one right, is there a wire facing left?
    let b = match b {
        C::Block => L::NoWire,
        C::Damaged => L::Unknown,
        C::WireLR | C::WireDL | C::WireUL => L::Wire,
        C::WireUD | C::WireDR | C::WireUR => L::NoWire,
    };
    // one down, is there a wire facing up?
    let c = match c {
        C::Block => L::NoWire,
        C::Damaged => L::Unknown,
        C::WireUD | C::WireUR | C::WireUL => L::Wire,
        C::WireLR | C::WireDR | C::WireDL => L::NoWire,
    };
    // one left, is there a wire facing right?
    let d = match d {
        C::Block => L::NoWire,
        C::Damaged => L::Unknown,
        C::WireUR | C::WireDR | C::WireLR => L::Wire,
        C::WireDL | C::WireUD | C::WireUL => L::NoWire,
    };
    [a, b, c, d]
}

fn brute(input: &mut Grid<Cell>) {
    loop {
        let get = |row: isize, col: isize| input.get(row, col).copied().unwrap_or(Cell::Block);
        let vv = input
            .indexed_iter()
            .filter(|c| *c.1 == Cell::Damaged)
            .find_map(|((y, x), _)| {
                let (y, x) = (y as isize, x as isize);
                //  a
                // d?b
                //  c
                let a = get(y - 1, x);
                let b = get(y, x + 1);
                let c = get(y + 1, x);
                let d = get(y, x - 1);
                let [a, b, c, d] = surround(a, b, c, d);

                Some((x, y, forced(a, b, c, d)?))
            });
        if let Some((x, y, v)) = vv {
            *input.get_mut(y, x).unwrap() = v;
        } else {
            break;
        };
    }
}

#[aoc(day9, part1)]
fn part1(input: &Grid<Cell>) -> usize {
    let mut input = input.clone();
    brute(&mut input);
    time(&input)
}

impl Cell {
    #[allow(unused)]
    fn to_char(self) -> char {
        match self {
            Cell::Block => '#',
            Cell::Damaged => '.',
            Cell::WireUD => '┃',
            Cell::WireLR => '━',
            Cell::WireDR => '┏',
            Cell::WireDL => '┓',
            Cell::WireUR => '┗',
            Cell::WireUL => '┛',
        }
    }

    fn score(self) -> usize {
        match self {
            Cell::Block => 0,
            Cell::Damaged => 0,
            Cell::WireUD => 2,
            Cell::WireLR => 3,
            Cell::WireDR => 5,
            Cell::WireDL => 7,
            Cell::WireUR => 11,
            Cell::WireUL => 13,
        }
    }
}

fn time(input: &Grid<Cell>) -> usize {
    input
        .indexed_iter()
        .map(|((y, x), cell)| (1 + y + x * 1000) * cell.score())
        .sum()
}

#[aoc(day9, part2)]
fn part2(input: &Grid<Cell>) -> usize {
    use z3::{Solver, ast::Bool};

    let mut input = input.clone();
    brute(&mut input);

    let get = |row: isize, col: isize| input.get(row, col).copied().unwrap_or(Cell::Block);
    let mut vars: BTreeMap<(usize, usize), [Bool; 4]> = BTreeMap::new();

    for ((y, x), cell) in input.indexed_iter() {
        if *cell != Cell::Damaged {
            continue;
        }
        let dirs =
            std::array::from_fn(|i| Bool::fresh_const(&format!("{y},{x},{}", Dir::ALL[i].idx())));
        vars.insert((y, x), dirs);
    }

    let solver = Solver::new();

    // set the initial problem
    for (&(y, x), dirs) in &vars {
        // out of 4 connections from the cell 2 must be true
        solver.assert(Bool::pb_eq(
            &[
                (&dirs[Dir::U.idx()], 1),
                (&dirs[Dir::R.idx()], 1),
                (&dirs[Dir::D.idx()], 1),
                (&dirs[Dir::L.idx()], 1),
            ],
            2,
        ));

        for dir in Dir::ALL {
            let (dy, dx) = dir.step();
            let (ny, nx) = (y as isize + dy, x as isize + dx);
            let here = &dirs[dir.idx()];

            match get(ny, nx) {
                Cell::Damaged => {
                    let there = &vars[&(ny as usize, nx as usize)][dir.opposite().idx()];
                    solver.assert(here.eq(there));
                }
                Cell::Block => solver.assert(here.not()),
                neighbor => {
                    if neighbor.has_wire(dir.opposite()) {
                        solver.assert(here);
                    } else {
                        solver.assert(here.not());
                    }
                }
            }
        }
    }

    let rows = input.rows();
    let cols = input.cols();

    let dirs = loop {
        assert_eq!(solver.check(), z3::SatResult::Sat);
        let model = solver.get_model().unwrap();

        // Are we done yet? The problem is set locally, so Z3 will
        // try to print all sort of disjoint closed loops while we
        // need a single closed one.
        //
        // The idea is to check if there's a single loop
        // and if it is not - add a constraint that not all items in this loop can be present
        let mut dirs = Grid::from_vec(vec![[false; 4]; rows * cols], cols);
        for ((y, x), cell) in input.indexed_iter() {
            if *cell == Cell::Block {
                continue;
            }
            dirs[(y, x)] = if *cell == Cell::Damaged {
                std::array::from_fn(|i| {
                    model
                        .eval(&vars[&(y, x)][i], true)
                        .unwrap()
                        .as_bool()
                        .unwrap()
                })
            } else {
                std::array::from_fn(|i| cell.has_wire(Dir::ALL[i]))
            };
        }

        let mut seen = vec![false; rows * cols];
        let mut comp_id = vec![usize::MAX; rows * cols];
        let mut components: Vec<Vec<(usize, usize)>> = Vec::new();

        for ((y, x), cell) in input.indexed_iter() {
            if *cell == Cell::Block || seen[y * cols + x] {
                continue;
            }

            let id = components.len();
            let mut component = Vec::new();
            let mut stack = vec![(y, x)];
            seen[y * cols + x] = true;
            comp_id[y * cols + x] = id;

            while let Some((cy, cx)) = stack.pop() {
                component.push((cy, cx));
                for dir in Dir::ALL {
                    if !dirs[(cy, cx)][dir.idx()] {
                        continue;
                    }
                    let (dy, dx) = dir.step();
                    let (ny, nx) = (cy as isize + dy, cx as isize + dx);
                    if ny < 0 || nx < 0 || ny >= rows as isize || nx >= cols as isize {
                        continue;
                    }
                    let (ny, nx) = (ny as usize, nx as usize);
                    if input[(ny, nx)] == Cell::Block || seen[ny * cols + nx] {
                        continue;
                    }
                    seen[ny * cols + nx] = true;
                    comp_id[ny * cols + nx] = id;
                    stack.push((ny, nx));
                }
            }
            components.push(component);
        }

        if components.len() == 1 {
            break dirs;
        }

        for id in 1..components.len() {
            let mut break_cycle = Vec::new();
            for &(cy, cx) in &components[id] {
                let cell = input[(cy, cx)];
                for dir in Dir::ALL {
                    if !dirs[(cy, cx)][dir.idx()] {
                        continue;
                    }
                    let (dy, dx) = dir.step();
                    let (ny, nx) = (cy as isize + dy, cx as isize + dx);
                    if ny < 0 || nx < 0 || ny >= rows as isize || nx >= cols as isize {
                        continue;
                    }
                    let (ny, nx) = (ny as usize, nx as usize);
                    if comp_id[ny * cols + nx] != id {
                        continue;
                    }
                    if cell == Cell::Damaged {
                        break_cycle.push(vars[&(cy, cx)][dir.idx()].not());
                    }
                }
            }

            if break_cycle.is_empty() {
                solver.assert(Bool::from_bool(false));
            } else {
                solver.assert(Bool::or(&break_cycle));
            }
        }
    };

    for &(y, x) in vars.keys() {
        *input.get_mut(y, x).unwrap() = Cell::from_dirs(dirs[(y, x)]);
    }
    pp(&input, None);

    time(&input)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE0: &str = "F-7\n|#|\nL-J";
    const SAMPLE1: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
    const SAMPLE2: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n";

    #[test]
    fn timing() {
        assert_eq!(time(&parse(SAMPLE0)), 50104);
    }

    #[test]
    fn part1_example1() {
        assert_eq!(part1(&parse(SAMPLE1)), 290521);
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1(&parse(SAMPLE2)), 1853455);
    }

    #[test]
    fn part2_example1() {
        assert_eq!(part2(&parse(SAMPLE1)), 662985);
    }

    #[test]
    fn part2_example2() {
        assert_eq!(part2(&parse(SAMPLE2)), 2663193);
    }
}
