use crate::helpers::{
    helpers_01::{find_3_least_common, find_3_most_common},
    parse_puzzle_input::{InputType, ParseMode, parse_puzzle_input},
};

pub fn day_01_1() {
    let InputType::VectorU32(values) = parse_puzzle_input("inputs/01.txt", ParseMode::VectorU32)
        .expect("Could not read values from file");

    let a = find_3_most_common(&values);
    println!("Result 01: {}", a[0] * a[1] * a[2]);
}

pub fn day_01_2() {
    let InputType::VectorU32(values) = parse_puzzle_input("inputs/01.txt", ParseMode::VectorU32)
        .expect("Could not read values from file");

    let a = find_3_least_common(&values);
    println!("Result 02: {}", a[0] * a[1] * a[2]);
}
