use std::{collections::BTreeMap, sync::LazyLock};

use regex::Regex;

#[derive(Debug)]
pub(crate) struct Position {
    x: i64,
    y: i64,
}

#[derive(Debug)]
pub(crate) struct Vector {
    dx: i64,
    dy: i64,
}

#[derive(Debug)]
pub(crate) enum LocationDescription {
    Absolute {
        name: String,
        position: Position,
    },
    Relative {
        name: String,
        from: String,
        vector: Vector,
    },
    Between {
        name: String,
        others: [String; 2],
    },
}

static OPERATION_REGEX: LazyLock<Vec<regex::Regex>> = LazyLock::new(|| {
    vec![
        Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap(), // absolute position
        Regex::new(r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)").unwrap(), // relative position
        Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap(), // between
    ]
});

fn to_type<T>(value: &str) -> T
where
    T: std::str::FromStr,
{
    match value.parse() {
        Ok(v) => v,
        Err(_) => panic!("Failed trying to convert {value}"),
    }
}

impl From<&str> for LocationDescription {
    fn from(value: &str) -> Self {
        let test = OPERATION_REGEX
            .iter()
            .map(|re| re.captures(value))
            .collect::<Vec<_>>();
        if let Some(captures_absolute) = &test[0] {
            LocationDescription::Absolute {
                name: captures_absolute[1].to_string(),
                position: Position {
                    x: to_type(&captures_absolute[2]),
                    y: to_type(&captures_absolute[3]),
                },
            }
        } else if let Some(captures_relative) = &test[1] {
            LocationDescription::Relative {
                name: captures_relative[1].to_string(),
                from: captures_relative[4].to_string(),
                vector: Vector {
                    dx: to_type(&captures_relative[2]),
                    dy: to_type(&captures_relative[3]),
                },
            }
        } else if let Some(captures_between) = &test[2] {
            LocationDescription::Between {
                name: captures_between[1].to_string(),
                others: [
                    captures_between[2].to_string(),
                    captures_between[3].to_string(),
                ],
            }
        } else {
            println!("{value}");
            unreachable!("Undefined location description: {value}");
        }
    }
}

#[cfg(test)]
mod helpers_07_test {
    use crate::helpers::parse_puzzle_input::{Parser, parse_mode};

    use super::*;

    const INPUT: &str = "A is at 10606,13707\n
    B is +17,-161 from A\n
    C is -91,+60 from D\n
    E is at 10379,13888\n
    G is +0,-0 from H\n
    SHOVEL is between F and C\n
    F is at 9960,13817\n
    D is between E and B";

    #[test]
    fn example_0() {
        let lines = parse_mode::LocationDescription::parse_str(INPUT).unwrap();
        println!("lines: {:?}", lines);

        todo!()
    }
}
