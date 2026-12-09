use crate::helpers::{
    helpers_04::calculate_min_instruction,
    parse_puzzle_input::{parse_mode, parse_puzzle_input},
};

pub fn day_04_1() {
    let path = "inputs/04.txt";
    let r = parse_puzzle_input(path, parse_mode::ShippingBarCode).expect("Could not parse input");

    let instructions = r
        .into_iter()
        .map(|input| calculate_min_instruction(&input).unwrap().len())
        .sum::<usize>();

    println!("Result 04/1: {instructions}");
}

pub fn day_04_2() {
    let path = "inputs/04.txt";
    let barcode =
        parse_puzzle_input(path, parse_mode::MultiLineBarCode).expect("Could not parse input");
    // let r = parse_puzzle_input(path, parse_mode::TreeList).expect("Could not parse values");

    let result = calculate_min_instruction(&barcode).unwrap().len();

    println!("Result 04/2: {result}");
}
