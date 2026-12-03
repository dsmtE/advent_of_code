aoc_utils::solution!(2);

const PATTERN: &str = "roygbv";
const PATTERN_SIZE: usize = PATTERN.len();

fn part_one(input: &str) -> Option<usize> {
    let mut robot_position = 0;
    for char in input.chars() {
        robot_position += PATTERN
            .chars()
            .cycle()
            // This could avoid infinite loop on unknown chars
            //.take(PATTERN_SIZE*2)
            .skip(robot_position%PATTERN_SIZE)
            .skip(1)
            .position(|c| c == char)
            .unwrap()+1;
    }

    Some(robot_position)
}

fn part_two(_input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "obbvb";
    
    #[test]
    fn test_part_one() {
        let mut robot_position = 0;

        let mut steps = Vec::with_capacity(TEST_INPUT.len());

        for char in TEST_INPUT.chars() {
            let offsetted_pattern_iter = PATTERN.chars().cycle().skip(robot_position%PATTERN_SIZE);

            let step = offsetted_pattern_iter.skip(1).position(|c| c == char).unwrap()+1;
            robot_position += step;
            steps.push(step);
        }

        assert_eq!(steps.iter().sum::<usize>(), 16);
        assert_eq!(steps, vec![1, 3, 6, 1, 5]);
    }

    #[test]
    fn test_part_two() {
    }
}