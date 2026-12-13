use std::collections::HashSet;

use itertools::Itertools;

use crate::helpers::{
    helpers_05::{check_if_btn_sequence_allowed, execute_button_actions, find_all_variants},
    parse_puzzle_input::{parse_mode, parse_puzzle_input},
};

const INPUT: &'static str = "inputs/05.txt";

pub fn day_05_1() {
    let path = INPUT;
    let buttons =
        parse_puzzle_input(path, parse_mode::ButtonCode).expect("Could not parse button codes");

    let mut distinct_numbers = HashSet::new();
    let mut total_sum: i64 = 0;

    let btn_variants = vec![
        find_all_variants(&buttons, 1),
        find_all_variants(&buttons, 2),
        find_all_variants(&buttons, 3),
    ]
    .into_iter()
    .flatten()
    .filter(check_if_btn_sequence_allowed)
    .collect::<Vec<_>>();
    let pretty = btn_variants
        .iter()
        .map(|btn_vec| btn_vec.iter().map(|&btn| String::from(btn)).join(" "))
        .join("\n");
    println!("Combinations: {}", pretty);

    for i in btn_variants.into_iter() {
        let slice = i.into_iter().map(|b| b.clone()).collect::<Vec<_>>();
        let screen = execute_button_actions(&slice);
        let number = screen.parse::<i64>().unwrap();
        let button_display = slice.iter().map(|btn| String::from(btn)).join(" ");
        println!("{}: {}", number, button_display);
        if distinct_numbers.get(&number).is_none() {
            total_sum += number;
            distinct_numbers.insert(number);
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
