use crate::helpers::{
    helpers_03::{count_rotated_squares, count_squares},
    parse_puzzle_input::{parse_mode, parse_puzzle_input},
};

pub fn day_03_1() {
    let path = "inputs/03.txt";
    let r = parse_puzzle_input(path, parse_mode::TreeList).expect("Could not parse values");

    let squares = count_squares(&r).expect("Could not count squares");
    println!("Result 03/1: {squares}");
}

pub fn day_03_2() {
    let path = "inputs/03.txt";
    let r = parse_puzzle_input(path, parse_mode::TreeList).expect("Could not parse values");

    let squares = count_rotated_squares(&r).expect("Could not count squares");
    println!("Result 03/2: {squares}");
}
