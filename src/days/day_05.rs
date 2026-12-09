use crate::helpers::{
    helpers_05::{execute_button_actions, find_all_variants},
    parse_puzzle_input::{parse_mode, parse_puzzle_input},
};

const INPUT: &'static str = "inputs/05.txt";

pub fn day_05_1() {
    let path = INPUT;
    let buttons =
        parse_puzzle_input(path, parse_mode::ButtonCode).expect("Could not parse button codes");
    let permutations = find_all_variants(&buttons, 3);

    let mut numbers: Vec<i32> = vec![];
    for (idx, i) in permutations.iter().enumerate() {
        let screen = execute_button_actions(i);

        match screen.parse() {
            Ok(v) => numbers.push(v),
            Err(e) => println!("Help me in idx {idx}! {e}"),
        }
    }
    let number: i32 = numbers.iter().sum();

    // let number = permutations
    //     .iter()
    //     .map(|b| execute_button_actions(b).parse::<i32>().unwrap())
    //     .sum::<i32>();
    println!("Number: {:?}", number);
}

pub fn day_05_2() {
    let path = INPUT;
    // let barcode =
    // parse_puzzle_input(path, parse_mode::MultiLineBarCode).expect("Could not parse input");
    // let r = parse_puzzle_input(path, parse_mode::TreeList).expect("Could not parse values");

    // println!("Result 04/2: {result}");
}
