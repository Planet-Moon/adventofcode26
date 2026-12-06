use crate::helpers::{
    helpers_02,
    parse_puzzle_input::{parse_mode, parse_puzzle_input},
};

pub fn day_02_1() {
    let input =
        parse_puzzle_input("inputs/02.txt", parse_mode::String).expect("Could not read input");

    let a = input.chars().collect::<Vec<char>>();
    let (a, _) = a.split_last_chunk::<2>().expect("No elements in string");
    let distance = helpers_02::calculate_robot_distance(a).expect("Could not calculate distance");
    println!("Result 02/1: {distance}");
}

pub fn day_02_2() {
    let input =
        parse_puzzle_input("inputs/02.txt", parse_mode::String).expect("Could not read input");

    let a = input.chars().collect::<Vec<char>>();
    let (a, _) = a.split_last_chunk::<2>().expect("No elements in string");
    let sorted = helpers_02::sort_program(a).expect("Could not sort program");

    let distance =
        helpers_02::calculate_robot_distance(&sorted).expect("Could not calculate distance");
    println!("Result 02/2: {distance}");
}
