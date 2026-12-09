use crate::helpers::{
    helpers_04::calculate_min_instruction,
    parse_puzzle_input::{parse_mode, parse_puzzle_input},
};

pub fn day_04_1() {
    let path = "inputs/04.txt";
    let r = parse_puzzle_input(path, parse_mode::ShippingBarCode).expect("Could not parse input");

    // let instructions = r
    //     .into_iter()
    //     .map(|input| {
    //         crate::helpers::helpers_04::calculate_min_instruction(&input)
    //             .unwrap()
    //             .len()
    //     })
    //     .sum::<usize>();
    //
    let mut instructions = 0;
    for (idx, code) in r.into_iter().enumerate().skip(25) {
        let inst = calculate_min_instruction(&code);
        if inst.is_err() {
            println!("Could not find instruction for <{}>{:?}", idx, code);
            break;
        }
        let a = inst.unwrap();
        instructions += a.len();
    }

    println!("Result 04/1: {instructions}");
}

pub fn day_04_2() {
    let path = "inputs/04.txt";
    // let r = parse_puzzle_input(path, parse_mode::TreeList).expect("Could not parse values");

    // println!("Result 03/2: {squares}");
}
