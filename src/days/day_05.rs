use crate::helpers::parse_puzzle_input::{parse_mode, parse_puzzle_input};

const INPUT: &'static str = "inputs/05.txt";

pub fn day_05_1() {
    let path = INPUT;
    let r = parse_puzzle_input(path, parse_mode::ButtonCode).expect("Could not parse button codes");
    // let r = parse_puzzle_input(path, parse_mode::ShippingBarCode).expect("Could not parse input");

    // println!("Result 04/1: {instructions}");
}

pub fn day_05_2() {
    let path = INPUT;
    // let barcode =
    // parse_puzzle_input(path, parse_mode::MultiLineBarCode).expect("Could not parse input");
    // let r = parse_puzzle_input(path, parse_mode::TreeList).expect("Could not parse values");

    // println!("Result 04/2: {result}");
}
