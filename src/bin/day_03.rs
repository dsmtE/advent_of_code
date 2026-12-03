use std::collections::HashSet;

use aoc_utils::cartesian::{p2, Cartesian2};
use itertools::Itertools;

aoc_utils::solution!(3);

fn hash_set_from_str_2d_grid(input: &str, symbol: char) -> HashSet<(usize, usize)> {
    let width = input.lines().next().unwrap().len();
    let height = input.lines().count();

    (0..(width*height)).into_iter().map(|i| (i%width, i/width))
    .zip(input.lines().flat_map(|line| line.chars()))
    .filter_map(|(pos, c)| (c == symbol).then_some(pos))
    .collect()
}

fn count_rect(input: &str) -> usize {
    let width = input.lines().next().unwrap().len();
    let positions = hash_set_from_str_2d_grid(input, '#');

    positions.iter()
        .map(|&(x, y)|
            (1..(width-x))
            // possible rect size
            .filter(|&s| positions.contains(&(x+s, y)))
            // real check for four corners
            .filter(|&s | positions.contains(&(x+s, y+s)) && positions.contains(&(x, y+s)))
            .count()
        ).sum()
}

fn count_rect_rotated(input: &str) -> usize {
    let width = input.lines().next().unwrap().len();
    let width_as_i64 = width as i64;
    let positions = hash_set_from_str_2d_grid(input, '#');

    positions.iter()
        .map(|&(x, y)| p2(x as _, y as _))
        .sorted_by_key(|&p| p.x() + p.y() * (width as i64))
        .combinations(2)
        .map(|x| x.into_iter().collect_array::<2>().unwrap())
        // keep only tree pair down right to the first tree corner
        .filter(|&[up_l, up_r]| up_r.x() > up_l.x() && up_r.y() >= up_l.y())
        // map to four corners
        .map(|[up_l, up_r]| {
            let offset = (up_r - up_l).rotate_right();
            [up_l, up_r, up_r+offset, up_l+offset]
        })
        //filter out invalid (outside of the grid)
        .filter(|corners|
            corners.iter()
                // first two corner come from the grid, no need to test them
                .skip(2)
                .all(|pos| pos.x() >= 0 && pos.y() >= 0 && pos.x() < width_as_i64 && pos.y() < width_as_i64)
        )
        // positions are tree
        .filter(|corners| corners.iter().skip(2).all(|pos| positions.contains(&(pos.x() as _, pos.y() as _))))
        .count()
}

fn part_one(input: &str) -> Option<usize> {
    Some(count_rect(input))
}

fn part_two(input: &str) -> Option<usize> {
    Some(count_rect_rotated(input))
}

#[cfg(test)]
mod tests {
    use super::*;
    
    const TEST_INPUTS_WITH_EXPECTED_COUNT: [(&str, usize); 10] = [
        ("#...#\n.....\n.....\n.....\n#...#", 1),
        (".#..#\n.....\n.....\n.#..#\n.....", 1),
        (".....\n.....\n.##..\n.##..\n.....", 1),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
        ("#..#\n.##.\n.##.\n#..#", 2),
        ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
        ("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2),
        (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
        ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
        ("#####\n#####\n#####\n#####\n#####", 30)
    ];

    const TEST_INPUTS_ROTATED_WITH_EXPECTED_COUNT: [(&str, usize); 8] = [
        ("#...#\n.....\n.....\n.....\n#...#", 1),
        (".#...\n....#\n.....\n#....\n...#.", 1),
        ("..#..\n.....\n#...#\n.....\n..#..", 1),
        ("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1),
        ("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6),
        ("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
        ("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196)
    ];
    
    #[test]
    fn test_part_one() {
        let test_counts = TEST_INPUTS_WITH_EXPECTED_COUNT
            .map(|(input, _)| count_rect(input));

        assert_eq!(test_counts, TEST_INPUTS_WITH_EXPECTED_COUNT.map(|(_, expected)| expected));
    }

    #[test]
    fn test_part_two() {
        let test_counts = TEST_INPUTS_ROTATED_WITH_EXPECTED_COUNT
            .map(|(input, _)| count_rect_rotated(input));

        assert_eq!(test_counts, TEST_INPUTS_ROTATED_WITH_EXPECTED_COUNT.map(|(_, expected)| expected));
    }
}