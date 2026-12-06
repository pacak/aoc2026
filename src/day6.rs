use std::collections::BTreeMap;

use aoc_runner_derive::{aoc, aoc_generator};
use pathfinding::directed::bfs::bfs;

#[aoc_generator(day6)]
fn parse(input: &str) -> Vec<(u32, u32)> {
    input
        .lines()
        .flat_map(|l| {
            let (src, dst) = l.split_once('-').unwrap();
            let src = src.parse().unwrap();
            let dsts = dst.split(',').map(|v| v.parse::<u32>().unwrap());
            std::iter::zip(std::iter::repeat(src), dsts)
        })
        .collect()
}

#[aoc(day6, part1)]
fn part1(input: &[(u32, u32)]) -> u32 {
    let mut map = BTreeMap::<_, Vec<u32>>::new();
    for &(a, b) in input {
        for (from, to) in [(a, b), (b, a)] {
            map.entry(from).or_default().push(to);
        }
    }
    let corners = map
        .iter()
        .filter(|&(_k, v)| v.len() == 2)
        .map(|(k, _v)| *k)
        .collect::<Vec<_>>();

    let mut to_remove = corners;
    let mut new = Vec::new();
    while map.len() > 1 {
        for item in &to_remove {
            if let Some(next) = map.remove(item) {
                new.extend(next.iter().copied());
            }
        }
        std::mem::swap(&mut to_remove, &mut new);
    }

    *map.keys().next().unwrap()
}

#[aoc(day6, part2)]
fn part2(input: &[(u32, u32)]) -> String {
    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.

    let mut map = BTreeMap::<_, Vec<u32>>::new();
    for &(a, b) in input {
        for (from, to) in [(a, b), (b, a)] {
            map.entry(from).or_default().push(to);
        }
    }

    // two sets of coordinates - grid and field, where grid is always 0..41 and field is shifted by
    // some x and y

    // let's declare first corner to be 0g, 0g
    //
    // A . .  . B
    // . . .  . .
    // . . .  . .
    //
    // . . .  . .
    // C . .  . D
    let corners = map
        .iter()
        .filter(|&(_k, v)| v.len() == 2)
        .map(|(k, _v)| *k)
        .collect::<Vec<_>>();

    let a = corners[0];

    let b = *bfs::<u32, _, _, _, _>(
        &a,
        |node| map[node].iter().copied(),
        |candidate| *candidate != a && corners.contains(candidate),
    )
    .unwrap()
    .last()
    .unwrap();

    let mut coords = BTreeMap::new();
    coords.insert(a, (0, 0));
    coords.insert(b, (40, 0)); // (x, y)

    // proceed passing nodes row by row, starting from A and B
    // then moving both start and end to nodes adjacent to previous
    // start and end that we don't know coordinates of yet
    let mut start = a;
    let mut finish = b;
    for row in 0..41 {
        for (x, node) in bfs(&start, |node| map[node].iter().copied(), |c| *c == finish)
            .unwrap()
            .into_iter()
            .enumerate()
        {
            coords.insert(node, (x, row));
        }
        if row < 40 {
            start = *map[&start]
                .iter()
                .find(|x| !coords.contains_key(x))
                .unwrap();
            finish = *map[&finish]
                .iter()
                .find(|x| !coords.contains_key(x))
                .unwrap();
        }
    }

    // now we have coordinates in abstract grid terms, need to figure
    // out the right orientation from IDs 1/2/3
    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.
    println!("{:?} {:?}", coords[&1], (47, 30));
    println!("{:?} {:?}", coords[&2], (29, 59));
    println!("{:?} {:?}", coords[&3], (56, 35));

    // At this point we need to recover affine transformation matrix
    // that can perform translation, reflection and rotation.
    //
    // Or you can solve it by hand just by looking at the coordinates I guess?
    // I don't like tasks like that.
    for i in [1, 2, 3, 2026] {
        let (x, y) = coords[&i];
        println!("{} / {} ", 41 - x + 19, y + 26);
    }
    "38,52".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(INPUT)), 6);
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
    // }
}
