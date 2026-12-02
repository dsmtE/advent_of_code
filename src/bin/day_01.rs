use itertools::Itertools;

use aoc_utils::top_k_by;

aoc_utils::solution!(1);

fn parse_input(input: &str) -> impl Iterator<Item = u32> {
    input.lines().map(|l| l.parse::<u32>().unwrap())
}

fn three_most_common(values: impl IntoIterator<Item = u32>) -> Result<[u32; 3], &'static str>
{
    let keys_and_values = values.into_iter()
        .counts()
        .into_iter()
        .collect::<Vec<_>>();

    // try select_nth_unstable
    let select_3 = top_k_by(keys_and_values, |&(_, c)| c, 3);

    select_3.into_iter()
        .map(|(key, _)| key)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "unable to convert vec to array")
} 

fn part_one(input: &str) -> Option<u32> {
    Some(three_most_common(parse_input(input)).unwrap().into_iter().product())
}

fn part_two(_input: &str) -> Option<u32> {
    Some(
        parse_input(_input)
        .counts()
        .into_iter()
        .collect::<Vec<_>>()
        .iter()
        .sorted_by_key(|&(_, count)| count)
        .take(3)
        .map(|(value, _)| value)
        .product()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    
    #[test]
    fn test_part_one() {
        let mut three_most_common = three_most_common(parse_input(TEST_INPUT)).unwrap();
        three_most_common.sort();
        assert_eq!(three_most_common, [43, 57, 76]);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(TEST_INPUT), Some(193050));
    }
}