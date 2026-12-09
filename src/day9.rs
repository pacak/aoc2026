#![allow(clippy::unnecessary_find_map)]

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

fn nowire(input: &[LocalView]) -> usize {
    input.iter().filter(|v| **v == LocalView::NoWire).count()
}

fn wire(input: &[LocalView]) -> usize {
    input.iter().filter(|v| **v == LocalView::Wire).count()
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
            Cell::WireUD => '|',
            Cell::WireLR => '-',
            Cell::WireDR => 'F',
            Cell::WireDL => '7',
            Cell::WireUR => 'L',
            Cell::WireUL => 'J',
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

// #[aoc(day9, part2)]
// fn part2(input: &str) -> String {
//     todo!()
// }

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

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
    // }
}
