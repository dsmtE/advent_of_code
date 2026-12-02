use itertools::Itertools;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

advent_of_code::solution!(10);

fn part_one(input: &str) -> Option<usize> {
    Some(parse_machines(input).iter().map(|machine| {
            find_minimal_button_combinations_count(machine).unwrap()
        }).sum())
}

fn part_two(input: &str) -> Option<u32> {
    None
}

#[derive(Debug, PartialEq)]
struct Machine {
    // use bitmask for lights and buttons for efficient and easy toggling
    lights: usize,
    buttons: Vec<usize>,
    joltages: Vec<usize>,
}

fn parse_machines(input: &str) -> Vec<Machine> {
    input.lines().map(parse_machine).collect()
}

fn parse_machine(line: &str) -> Machine {
    let mut parts = line.split([']', '{']);

    let lights= parts.next().unwrap()
        .chars()
        .skip(1)
        .map(|c| c == '#')
        .enumerate()
        .fold(0usize, |bitmask, (i, light)| if light { bitmask | (1 << i) } else { bitmask });
    
    let buttons =  parts.next().unwrap().split_whitespace().map(|btn| {
        btn.trim_matches(&['(', ')'])
            .split(',')
            .map(str::parse::<usize>)
            .map(|r| r.unwrap())
            // .fold(0usize, |bitmask, b| bitmask | 1usize << b)
            .map(|btn| 1usize << btn).sum() // same as above because no duplicates in button definition
    }).collect::<Vec<usize>>();

    let joltages = parts.next().unwrap()
        .trim_matches(&['{', '}'])
        .split(',')
        .filter_map(|s| s.parse::<_>().ok())
        .collect();
    
    Machine {lights, buttons, joltages}
}

// return the number of button presses needed to turn on all needed lights
fn find_minimal_button_combinations_count(machine: &Machine) -> Option<usize> {
    for k in 0..machine.buttons.len() {
        if let Some(_) = (0..machine.buttons.len())
            .combinations(k).map(|btn_selection| {
            btn_selection.iter().map(|&btn_idx| machine.buttons[btn_idx]).fold(0usize, core::ops::BitXor::bitxor)
        }).find(|&btn_combination| {
            btn_combination ^ machine.lights == 0
        }) {
            // found a valid combination with k buttons
            return Some(k);
        }
    }
    // no valid combination found
    None
}

fn get_all_indices_combinations(size: usize) -> impl Iterator<Item = Vec<usize>>  {
    (0..size).clone().into_iter().flat_map(move |k| (0..size).into_iter().combinations(k))
}

fn combine_xor<T: std::ops::BitXor<Output = T>>(values: impl IntoIterator<Item = T>) -> T {
    values.into_iter().reduce(core::ops::BitXor::bitxor).unwrap()    
}

// https://www.reddit.com/r/adventofcode/comments/1pk87hl/2025_day_10_part_2_bifurcate_your_way_to_victory/
// https://github.com/janek37/advent-of-code/blob/main/2025/day10.rs

fn get_all_buttons_combination_and_bitmasj(buttons: &Vec<usize>) -> impl Iterator<Item = () {
    // generate all possible button combinations (only indices)
    get_all_indices_combinations(buttons.len())
    // map to the combined bitmask of the selected buttons
    .map(|btn_indices| {
        // map the button indices to their bitmask values
        // keep track of both the selected button indices to return later
        (btn_indices, combine_xor(btn_indices.iter().map(|&i| buttons[i])))
    })
    // filter only the valid combinations that match the lights_bitmask
    .filter(|&(_, btn_combination)| btn_combination == *lights)
    // collect only the selected button indices of the valid combinations
    .map(|(btn_selection, _)| btn_selection.clone()).collect::<Vec<_>>()
}


// return  all valid button combinations that can turn on the lights
fn compute_valid_button_combinations_for_light(buttons: &Vec<usize>, lights: &usize) -> Vec<Vec<usize>> {
    // generate all possible button combinations (only indices)
    get_all_indices_combinations(buttons.len())
    // collect to be able to use in parallel iterator
    .collect::<Vec<_>>()
    // every combination is processed in parallel
    .par_iter()
    // map to the combined bitmask of the selected buttons
    .map(|btn_indices| {
        // map the button indices to their bitmask values
        // keep track of both the selected button indices to return later
        (btn_indices, combine_xor(btn_indices.iter().map(|&i| buttons[i])))
    })
    // filter only the valid combinations that match the lights_bitmask
    .filter(|&(_, btn_combination)| btn_combination == *lights)
    // collect only the selected button indices of the valid combinations
    .map(|(btn_selection, _)| btn_selection.clone()).collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
    
    #[test]
    fn test_parsing() {

        let machines = parse_machines(TEST_INPUT);

        let expected_machines = vec![
            Machine {
                lights: 0b0110,
                buttons: vec![0b1000, 0b1010, 0b0100, 0b1100, 0b0101, 0b0011],
                joltages: vec![3,5,4,7],
            },
            Machine {
                lights: 0b01000,
                buttons: vec![0b11101, 0b01100, 0b10001, 0b00111, 0b11110],
                joltages: vec![7,5,12,7,2],
            },
            Machine {
                lights: 0b101110,
                buttons: vec![0b011111, 0b011001, 0b110111, 0b000110],
                joltages: vec![10,11,11,5,10,5],
            },
        ];
        
        for (i, (machine, expected)) in machines.iter().zip(expected_machines.iter()).enumerate() {
            assert_eq!(machine, expected, "Machine {} did not match expected", i);
        }
    }


    #[test]
    fn test_part_one() {
        let machines = parse_machines(TEST_INPUT);

        assert_eq!(machines.iter().map(|machine| {
            find_minimal_button_combinations_count(machine).unwrap()
        }).collect::<Vec<_>>(), vec![2, 3, 2]);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(TEST_INPUT);
        assert_eq!(result, None);
    }
}