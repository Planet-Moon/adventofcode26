use crate::helpers::{
    helpers_05::find_unique_numbers_for_buttons,
    parse_puzzle_input::{parse_mode, parse_puzzle_input},
};

const INPUT: &'static str = "inputs/05.txt";

pub fn day_05_1() {
    let path = INPUT;
    let buttons =
        parse_puzzle_input(path, parse_mode::ButtonCode).expect("Could not parse button codes");

    let a = find_unique_numbers_for_buttons(&buttons);
    let total_sum = a.iter().sum::<i64>();

    println!("Number: {:?}", total_sum);
}

pub fn day_05_2() {
    let path = INPUT;
    // let barcode =
    // parse_puzzle_input(path, parse_mode::MultiLineBarCode).expect("Could not parse input");
    // let r = parse_puzzle_input(path, parse_mode::TreeList).expect("Could not parse values");

    // println!("Result 04/2: {result}");
}
