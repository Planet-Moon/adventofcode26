use std::collections::HashMap;

use anyhow::{Result, anyhow};

const PATTERN: &'static str = "roygbv";

type PatternMap = HashMap<char, usize>;
fn init_pattern() -> PatternMap {
    let mut pattern = PatternMap::new();
    for (i, c) in ['r', 'o', 'y', 'g', 'b', 'v'].into_iter().enumerate() {
        pattern.insert(c, i);
    }
    pattern
}

pub fn calculate_forward_distance(pattern: &PatternMap, start: &char, end: &char) -> Result<usize> {
    if let Some(s) = pattern.get(start)
        && let Some(e) = pattern.get(end)
    {
        if e <= s {
            Ok(e + pattern.len() - s)
        } else {
            Ok(e - s)
        }
    } else {
        Err(anyhow!("One or both elements not found"))
    }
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
        println!("distance travelled: {distance_traveled}");
        assert_eq!(distance_traveled, 16);
    }
}
