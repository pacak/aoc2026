use std::collections::BTreeSet;

use aoc_runner_derive::{aoc, aoc_generator};
use grid::Grid;
use pathfinding::{NodeRefs, directed::astar::astar};

#[derive(Debug)]
struct Map {
    maze: Grid<bool>,
    robots: Vec<(isize, isize)>,
    shelters: Vec<(isize, isize)>,
}

#[aoc_generator(day10)]
fn parse(input: &str) -> Vec<Map> {
    input
        .trim()
        .split("\n\n")
        .map(|m| {
            let cols = m.lines().next().unwrap().len();
            let mut maze = Vec::with_capacity(m.len());
            let mut robots = Vec::new();
            let mut shelters = Vec::new();
            for (row, line) in m.lines().enumerate() {
                for (col, c) in line.chars().enumerate() {
                    maze.push(c == '#');
                    match c {
                        '@' => robots.push((row as isize, col as isize)),
                        'S' => shelters.push((row as isize, col as isize)),
                        _ => {}
                    }
                }
            }
            Map {
                maze: Grid::from_vec(maze, cols),
                robots,
                shelters,
            }
        })
        .collect()
}

#[aoc(day10, part1)]
fn part1(input: &[Map]) -> usize {
    input.iter().map(solve_map).product()
}

#[derive(Debug, Clone)]
struct Spot {
    x: isize,
    y: isize,
    distance: usize,
}

impl PartialEq for Spot {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}
impl Eq for Spot {}
impl std::hash::Hash for Spot {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.x.hash(state);
        self.y.hash(state);
    }
}

fn solve_map(input: &Map) -> usize {
    let dummy = input
        .shelters
        .iter()
        .copied()
        .map(|(y, x)| Spot { x, y, distance: 0 })
        .collect::<Vec<_>>();
    let start: NodeRefs<Spot> = dummy.iter().collect();

    let succ = |spot: &Spot| succf(spot, input);

    let mut robots = input.robots.iter().copied().collect::<BTreeSet<_>>();
    let mut result = 0;
    let success = |spot: &Spot| -> bool {
        if robots.remove(&(spot.y, spot.x)) {
            result += spot.distance;
        }
        robots.is_empty()
    };
    _ = pathfinding::directed::bfs::bfs(start, succ, success);

    result
}

fn succf(spot: &Spot, input: &Map) -> Vec<Spot> {
    [(-1, 0), (0, 1), (1, 0), (0, -1)]
        .iter()
        .filter_map(|(dx, dy)| {
            let y = spot.y + dy;
            let x = spot.x + dx;
            let distance = spot.distance + 1;
            let spot = Spot { x, y, distance };
            (!input.maze.get(y, x).unwrap()).then_some(spot)
        })
        .collect::<Vec<_>>()
}

fn solve_map2(input: &Map) -> usize {
    // Distances to the nearest shelter
    let mut distances = Grid::from_vec(
        vec![usize::MAX; input.maze.rows() * input.maze.cols()],
        input.maze.cols(),
    );
    let dummy = input
        .shelters
        .iter()
        .copied()
        .map(|(y, x)| Spot { x, y, distance: 0 })
        .collect::<Vec<_>>();
    let start_spots: NodeRefs<Spot> = dummy.iter().collect();

    let succ = |spot: &Spot| succf(spot, input);

    let success = |spot: &Spot| -> bool {
        let cell = distances.get_mut(spot.y as usize, spot.x as usize).unwrap();
        if spot.distance < *cell {
            *cell = spot.distance;
        }
        false
    };
    // bfs abuse to traverse all the things
    _ = pathfinding::directed::bfs::bfs(start_spots, succ, success);

    let start = input.robots.clone();

    // apply broadcast instruction to each robot
    let successors = |robots: &Vec<(isize, isize)>| -> Vec<(Vec<(isize, isize)>, usize)> {
        [(-1, 0), (0, 1), (1, 0), (0, -1)]
            .iter()
            .map(|(dy, dx)| {
                let next = robots
                    .iter()
                    .map(|&(y, x)| {
                        let (ny, nx) = (y + dy, x + dx);
                        // Robots that cannot move stay where they are.
                        if input.maze.get(ny, nx).copied().unwrap_or(true) {
                            (y, x)
                        } else {
                            (ny, nx)
                        }
                    })
                    .collect();
                (next, 1)
            })
            .collect()
    };

    // heuristic - maximum distance to the shelter for a robot
    let heuristic = |robots: &Vec<(isize, isize)>| -> usize {
        robots
            .iter()
            .map(|&(y, x)| distances.get(y as usize, x as usize).copied().unwrap())
            .max()
            .unwrap_or(0)
    };

    let shelters = input.shelters.iter().copied().collect::<BTreeSet<_>>();
    let success = |robots: &Vec<(isize, isize)>| -> bool {
        robots.iter().all(|spot| shelters.contains(spot))
    };

    // path includes starting point - remove that
    astar(&start, successors, heuristic, success)
        .unwrap()
        .0
        .len()
        - 1
}

#[aoc(day10, part2)]
fn part2(input: &[Map]) -> usize {
    input.iter().map(solve_map2).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(INPUT)), 48384);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(INPUT)), 21 * 16 * 34);
    }
}
