use aoc_runner_derive::{aoc, aoc_generator};
use grid::Grid;
#[aoc_generator(day3)]
fn parse(input: &str) -> Grid<bool> {
    let col = input.lines().next().unwrap().len();
    let vec = input
        .lines()
        .flat_map(|l| l.chars().map(|c| c == '#'))
        .collect::<Vec<_>>();
    Grid::from_vec(vec, col)
}

#[aoc(day3, part1)]
fn part1(input: &Grid<bool>) -> usize {
    let w = input.cols();
    let h = input.rows();

    let mut cnt = 0;

    for x0 in 0..(w - 1) {
        for y0 in 0..(h - 1) {
            if !input[(y0, x0)] {
                continue;
            }
            for s in 1..w - x0 {
                let x1 = x0 + s;
                let y1 = y0 + s;
                if let Some(true) = input.get(y0, x1)
                    && let Some(true) = input.get(y1, x0)
                    && let Some(true) = input.get(y1, x1)
                {
                    cnt += 1;
                }
            }
        }
    }

    cnt
}

#[aoc(day3, part2)]
fn part2(input: &Grid<bool>) -> usize {
    let w = input.cols() as i32;
    let h = input.rows() as i32;

    let mut cnt = 0;

    for x0 in 0..(w - 1) {
        for y0 in 0..(h - 1) {
            if input.get(y0, x0).copied() != Some(true) {
                continue;
            }
            for dx in 1..w - x0 {
                for dy in 0..h - y0 {
                    if let Some(true) = input.get(y0 + dy, x0 + dx)
                        && let Some(true) = input.get(y0 + dy + dx, x0 + dx - dy)
                        && let Some(true) = input.get(y0 + dx, x0 - dy)
                    {
                        cnt += 1;
                    }
                }
            }
        }
    }

    cnt
}

#[aoc(day3, part2, smarter)]
fn smarter(input: &Grid<bool>) -> usize {
    let trees = input
        .indexed_iter()
        .filter_map(|((y, x), tree)| tree.then_some((y as i32, x as i32)))
        .collect::<Vec<_>>();

    let mut cnt = 0;
    for (c, (y0, x0)) in trees.iter().enumerate() {
        for (y1, x1) in &trees[c + 1..] {
            let dx = x1 - x0;
            let dy = y1 - y0;

            if let Some(true) = input.get(y0 + dy + dx, x0 + dx - dy)
                && let Some(true) = input.get(y0 + dx, x0 - dy)
            {
                cnt += 1;
            }
        }
    }
    cnt / 2 // each square is double counted
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUTS1: &[&str] = &[
        "#...#\n.....\n.....\n.....\n#...#",
        ".#..#\n.....\n.....\n.#..#\n.....",
        ".....\n.....\n.##..\n.##..\n.....",
        "#.###\n.##.#\n##.##\n.#.#.\n.##.#",
        "#..#\n.##.\n.##.\n#..#",
        "#...#\n.....\n..#.#\n.....\n#.#.#",
        "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
        ".##..\n.##.#\n.....\n#.##.\n..##.",
        "#.#.#\n.....\n#.#.#\n.....\n#.#.#",
        "#####\n#####\n#####\n#####\n#####",
    ];
    const INPUTS2: &[&str] = &[
        "#...#\n.....\n.....\n.....\n#...#\n",
        ".#...\n....#\n.....\n#....\n...#.\n",
        "..#..\n.....\n#...#\n.....\n..#..\n",
        "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
        "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
        "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
        "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n",
        "#######\n#######\n#######\n#######\n#######\n#######\n#######\n",
    ];
    #[test]
    fn part1_example() {
        const SIZES: &[usize] = &[1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
        for (m, s) in std::iter::zip(INPUTS1, SIZES) {
            assert_eq!(part1(&parse(m)), *s);
        }
    }

    #[test]
    fn part2_example() {
        const SIZES: &[usize] = &[1, 1, 1, 1, 6, 6, 5, 196];
        for (m, s) in std::iter::zip(INPUTS2, SIZES) {
            assert_eq!(part2(&parse(m)), *s, "while parsing {m:?}");
            assert_eq!(smarter(&parse(m)), *s, "while parsing {m:?}");
        }
    }
}
