use crate::helpers::{
    helpers_05::{execute_button_actions, find_all_variants},
    parse_puzzle_input::{parse_mode, parse_puzzle_input},
};

const INPUT: &'static str = "inputs/05.txt";

pub fn day_05_1() {
    let path = INPUT;
    let buttons =
        parse_puzzle_input(path, parse_mode::ButtonCode).expect("Could not parse button codes");

    let mut total_sum: i64 = 0;
    // The puzzle asks for sequences of 1, 2, and 3 buttons
    for n in 1..=3 {
        let permutations = find_all_variants(&buttons, n);
        for i in permutations.into_iter() {
            let slice = i.into_iter().map(|b| b.clone()).collect::<Vec<_>>();
            let screen = execute_button_actions(&slice);
            let v = screen.parse::<i64>().unwrap();
            total_sum += v;
        }
    }

    println!("Number: {:?}", total_sum);
}

pub fn day_05_2() {
    let path = INPUT;
    // let barcode =
    // parse_puzzle_input(path, parse_mode::MultiLineBarCode).expect("Could not parse input");
    // let r = parse_puzzle_input(path, parse_mode::TreeList).expect("Could not parse values");

    // println!("Result 04/2: {result}");
}
