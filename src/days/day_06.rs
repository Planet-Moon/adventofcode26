use std::collections::BTreeMap;

use crate::helpers::{
    helpers_06::{Position, find_center_number, find_position_of_light},
    parse_puzzle_input::{parse_mode, parse_puzzle_input},
};

const INPUT: &str = "inputs/06.txt";

pub fn day_06_1() {
    let path = INPUT;
    let light_node = parse_puzzle_input(path, parse_mode::LightNode).unwrap();
    let center_light = find_center_number(&light_node);
    // let buttons =
    //     parse_puzzle_input(path, parse_mode::).expect("Could not parse button codes");

    println!("Result 06/1: {:?}", center_light);
}

pub fn day_06_2() {
    let path = INPUT;
    let light_node = parse_puzzle_input(path, parse_mode::LightNode).unwrap();
    let mut orientation = BTreeMap::new();
    orientation.insert(1, Position::new(30, 47));
    orientation.insert(2, Position::new(59, 29));
    orientation.insert(3, Position::new(35, 56));

    let position = find_position_of_light(2026, &orientation, &light_node);
    println!("Result 06/2: {},{}", position.y, position.x);
}
