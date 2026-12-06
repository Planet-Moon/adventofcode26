use crate::helpers::{
    helpers_01::{find_3_least_common, find_3_most_common},
    parse_puzzle_input::{parse_mode, parse_puzzle_input},
};

pub fn day_01_1() {
    let values = parse_puzzle_input("inputs/01.txt", parse_mode::VectorU32)
        .expect("Could not read values from file");

    let a = find_3_most_common(&values);
    println!("Result 01/1: {}", a[0] * a[1] * a[2]);
}

pub fn day_01_2() {
    let values = parse_puzzle_input("inputs/01.txt", parse_mode::VectorU32)
        .expect("Could not read values from file");

    let a = find_3_least_common(&values);
    println!("Result 01/2: {}", a[0] * a[1] * a[2]);
}
