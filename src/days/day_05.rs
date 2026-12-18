use crate::helpers::{
    helpers_05::{find_unique_numbers_for_buttons, walk_button_combinations},
    parse_puzzle_input::{parse_mode, parse_puzzle_input},
};

const INPUT: &'static str = "inputs/05.txt";

pub fn day_05_1() {
    let path = INPUT;
    let buttons =
        parse_puzzle_input(path, parse_mode::ButtonCode).expect("Could not parse button codes");

    let a = find_unique_numbers_for_buttons(&buttons);
    let total_sum = a.iter().sum::<i64>();

    println!("Result 05/1: {:?}", total_sum);
}

pub fn day_05_2() {
    let path = INPUT;
    let buttons =
        parse_puzzle_input(path, parse_mode::ButtonCode).expect("Could not parse button codes");

    let builder = std::thread::Builder::new().stack_size(32 * 1024 * 1024); // 32 MByte

    let handler = builder
        .spawn(|| {
            let (tree, numbers) = walk_button_combinations(buttons);
            println!("numbers: {:?}", numbers);
            let sum = numbers.iter().sum::<i64>();
            println!("Result 05/2: {sum}");
            println!("Depth: {}", tree.find_longest_branch())
        })
        .unwrap();
    handler.join().unwrap();
}
