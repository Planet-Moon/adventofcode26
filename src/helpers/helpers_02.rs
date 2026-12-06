use std::{cmp::Reverse, collections::HashMap};

use anyhow::{Ok, Result, anyhow};

type PatternMap = HashMap<char, usize>;
fn init_pattern() -> PatternMap {
    let mut pattern = PatternMap::new();
    for (i, c) in ['r', 'o', 'y', 'g', 'b', 'v'].into_iter().enumerate() {
        pattern.insert(c, i);
    }
    pattern
}

fn calculate_forward_distance(pattern: &PatternMap, start: &char, end: &char) -> Result<usize> {
    match (pattern.get(start), pattern.get(end)) {
        (None, None) => Err(anyhow!(
            "Start <{:?}> and End <{:?}> char not found",
            *start,
            *end
        )),
        (None, Some(_)) => Err(anyhow!("Start <{:?}> char not found", *start)),
        (Some(_), None) => Err(anyhow!("End <{:?}> char not found", *end)),
        (Some(s), Some(e)) => {
            if e <= s {
                Ok(e + pattern.len() - s)
            } else {
                Ok(e - s)
            }
        }
    }
}

pub fn calculate_robot_distance(input: &[char]) -> Result<usize> {
    let pattern = init_pattern();
    let mut distance_traveled = 0;
    let mut current_char = 'r';
    for c in input {
        distance_traveled += calculate_forward_distance(&pattern, &current_char, c)?;
        current_char = *c;
    }
    Ok(distance_traveled)
}

fn calculate_distance_map_from_current_pos(
    pattern: &PatternMap,
    position: &char,
) -> Result<PatternMap> {
    let mut result = PatternMap::new();
    for char in pattern.keys() {
        result.insert(*char, calculate_forward_distance(pattern, position, char)?);
    }
    Ok(result)
}

pub fn sort_program(program: &[char]) -> Result<Vec<char>> {
    let mut result = Vec::new();
    result.reserve_exact(program.len());
    let pattern = init_pattern();
    let mut histogram = crate::helpers::helpers_01::create_histogram(program);
    let initial_char = 'r'; // starting point always on r
    loop {
        if histogram.is_empty() {
            break;
        }
        let map = calculate_distance_map_from_current_pos(
            &pattern,
            result.last().unwrap_or(&initial_char),
        )?;
        let map_vec = {
            let mut tmp = map.into_iter().collect::<Vec<_>>();
            tmp.sort_by_key(|(_, distance)| Reverse(*distance));
            tmp
        };
        for (i_char, _) in map_vec {
            if let Some(n) = histogram.remove(&i_char) {
                for _ in 0..n {
                    result.push(i_char);
                }
                break;
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let mut distance_traveled = 0;
        let program = "obbvb";
        let pattern = init_pattern();
        let mut current_char = 'r';
        for i in program.chars().into_iter() {
            distance_traveled += calculate_forward_distance(&pattern, &current_char, &i).unwrap();
            current_char = i;
        }
        println!("distance traveled: {distance_traveled}");
        assert_eq!(distance_traveled, 16);
    }

    #[test]
    fn example_2() {
        let input: Vec<char> = "obbvb".chars().collect();
        let distance = calculate_robot_distance(&input).expect("Could not calculate distance");
        println!("distance traveled: {distance}");
        assert_eq!(distance, 16);
    }

    #[test]
    fn sort_program_example_1() {
        let input: Vec<char> = "rybryb".chars().collect();
        let sorted = sort_program(&input).unwrap();
        println!("{:?}", sorted);
        let expected: Vec<char> = "rrbbyy".chars().collect();
        assert_eq!(sorted, expected);

        let distance = calculate_robot_distance(&sorted).expect("Could not calculate distance");
        println!("distance traveled: {distance}");
        assert_eq!(distance, 32);
    }

    #[test]
    fn sort_program_example_2() {
        let input: Vec<char> = "vrvbvg".chars().collect();
        let sorted = sort_program(&input).unwrap();
        println!("{:?}", sorted);
        let expected: Vec<char> = "rvvvbg".chars().collect();
        assert_eq!(sorted, expected);

        let distance = calculate_robot_distance(&sorted).expect("Could not calculate distance");
        println!("distance traveled: {distance}");
        assert_eq!(distance, 33);
    }

    #[test]
    fn sort_program_example_3() {
        let input: Vec<char> = "groovyyoyo".chars().collect();
        let sorted = sort_program(&input).unwrap();
        println!("{:?}", sorted);
        // let expected: Vec<char> = "rvvvbg".chars().collect();
        // assert_eq!(sorted, expected);

        let distance = calculate_robot_distance(&sorted).expect("Could not calculate distance");
        println!("distance traveled: {distance}");
        assert_eq!(distance, 55);
    }

    #[test]
    fn sort_program_example_4() {
        let input: Vec<char> = "roygbvroygbvroygbv".chars().collect();
        let sorted = sort_program(&input).unwrap();
        println!("{:?}", sorted);
        // let expected: Vec<char> = "rvvvbg".chars().collect();
        // assert_eq!(sorted, expected);

        let distance = calculate_robot_distance(&sorted).expect("Could not calculate distance");
        println!("distance traveled: {distance}");
        assert_eq!(distance, 103);
    }
}
