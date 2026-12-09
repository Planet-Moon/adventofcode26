use std::{cmp::Reverse, collections::HashMap};

use anyhow::{Result, anyhow};
use itertools::Itertools;

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub(crate) enum ShippingBarCodeColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

impl ShippingBarCodeColor {
    fn specifics() -> [ShippingBarCodeColor; 6] {
        [
            Self::Red,
            Self::Orange,
            Self::Yellow,
            Self::Green,
            Self::Blue,
            Self::Violet,
        ]
    }
}

impl TryFrom<&char> for ShippingBarCodeColor {
    type Error = anyhow::Error;

    fn try_from(value: &char) -> Result<Self> {
        match value {
            'r' => Ok(ShippingBarCodeColor::Red),
            'o' => Ok(ShippingBarCodeColor::Orange),
            'y' => Ok(ShippingBarCodeColor::Yellow),
            'g' => Ok(ShippingBarCodeColor::Green),
            'b' => Ok(ShippingBarCodeColor::Blue),
            'v' => Ok(ShippingBarCodeColor::Violet),
            '?' => Ok(ShippingBarCodeColor::Any),
            _ => Err(anyhow!("Unrecognised colour")),
        }
    }
}

pub(crate) type ShippingBarCode = Vec<ShippingBarCodeColor>;

fn find_occurences(
    refernce: &[ShippingBarCodeColor],
    searched: &[ShippingBarCodeColor],
) -> Result<Vec<usize>> {
    if searched.is_empty() {
        return Err(anyhow!("Empty search slice"));
    } else if refernce.is_empty() {
        return Err(anyhow!("Empty reference slice"));
    } else if searched.len() > refernce.len() {
        return Err(anyhow!(
            "Search slice too long - {} vs. {}",
            searched.len(),
            refernce.len()
        ));
    }
    let a = refernce
        .windows(searched.len())
        .enumerate()
        .filter_map(|(index, window)| (window == searched).then_some(index))
        .collect();
    Ok(a)
}

use find_all::FindAll;
fn find_patterns(input: &[ShippingBarCodeColor]) -> HashMap<ShippingBarCode, usize> {
    let mut result = HashMap::new();
    // println!("find patterns");
    for subslice_len in 0..input.len() {
        // add to subslice length here
        for start_idx in 0..(input.len() - subslice_len) {
            // move subslice starting position here
            // input.len() - subslice_len is to avoid reading outside of input slice
            let end_idx = start_idx + subslice_len;
            // println!("start idx: {start_idx}, end idx: {end_idx}");
            let slice = &input[start_idx..=end_idx];
            // println!("sub: {slice:?}");

            let mut variants = Vec::new();

            // handle "?" here as well...
            let quest_count = slice
                .iter()
                .find_all(|color| **color == ShippingBarCodeColor::Any);
            if let Some(quest_count) = quest_count {
                let quest_permutations = ShippingBarCodeColor::specifics()
                    .into_iter()
                    .permutations(quest_count.len())
                    .collect::<Vec<_>>();
                for permutation in quest_permutations {
                    let mut local_slice = slice.to_vec();
                    for (i, quest_idx) in quest_count.iter().enumerate() {
                        local_slice[*quest_idx] = permutation[i];
                    }
                    variants.push(local_slice);
                }
            } else {
                variants.push(slice.to_vec());
            }
            // now there should be no questionmarks left and instead all permutations in variariants
            // println!("Variants {variants:?}");
            for variant in variants.iter().filter(|code| !code.is_empty()) {
                assert!(
                    variant
                        .iter()
                        .find(|&e| *e == ShippingBarCodeColor::Any)
                        .is_none()
                );
                let occuring_idx = find_occurences(input, variant).expect("Sould've found one...");
                if result.contains_key(variant) {
                    *result.get_mut(variant).unwrap() += occuring_idx.len();
                } else {
                    result.insert(variant.to_vec(), occuring_idx.len());
                }
            }
        }
    }
    result
}

fn check_printable(
    instruction: &[ShippingBarCodeColor],
    damaged_barcode_reference: &[ShippingBarCodeColor],
) -> Option<usize> {
    let mut print_output = ShippingBarCode::new();
    let mut number_of_cycles = 0;
    while print_output.len() < damaged_barcode_reference.len() {
        print_output.extend_from_slice(instruction);
        number_of_cycles += 1;
    }
    for (damaged_ref, printed) in damaged_barcode_reference.iter().zip(print_output.iter()) {
        if *damaged_ref == ShippingBarCodeColor::Any {
            continue;
        } else if *damaged_ref != *printed {
            return None;
        }
    }
    // println!(
    //     "Expected: {:?}, Instruction: {:?}, Printed: {:?}, Cycles: {:?}",
    //     damaged_barcode_reference, instruction, print_output, number_of_cycles
    // );
    Some(number_of_cycles)
}

#[derive(Debug)]
struct Instruction {
    code: ShippingBarCode,
    _frequency: usize,
    _print_cycles: usize,
}

#[derive(Debug)]
struct InstructionUnchecked {
    code: ShippingBarCode,
    frequency: usize,
}

pub(crate) fn calculate_min_instruction(input: &ShippingBarCode) -> Result<ShippingBarCode> {
    let possible_instructions = find_patterns(input)
        .into_iter()
        .map(|(code, freq)| InstructionUnchecked {
            code,
            frequency: freq,
        })
        .sorted_by_key(|InstructionUnchecked { code, .. }| Reverse(code.len()))
        .collect::<Vec<_>>();

    let instructions_ranked = possible_instructions
        .into_iter()
        .map(|InstructionUnchecked { code, frequency }| {
            let code_clone = code.clone();
            (
                InstructionUnchecked { code, frequency },
                check_printable(&code_clone, input),
            )
        })
        .filter(|(_, number_of_print_cycles)| number_of_print_cycles.is_some())
        .map(|(unchecked_instruction, print_cycles)| Instruction {
            code: unchecked_instruction.code,
            _frequency: unchecked_instruction.frequency,
            _print_cycles: print_cycles.unwrap(),
        })
        .sorted_by_key(|Instruction { code, .. }| code.len())
        .collect::<Vec<_>>();
    {
        let _length = if instructions_ranked.len() > 5 {
            5
        } else {
            instructions_ranked.len()
        };
        // println!("Patterns ranked: {:?}", &instructions_ranked[0.._length]);
    }
    if instructions_ranked.is_empty() {
        // eprintln!("Could not find pattern for {:?}", input);
        Err(anyhow!("Couldn't find instruction"))
    } else {
        Ok(instructions_ranked.first().unwrap().code.clone())
    }
}

#[cfg(test)]
mod helpers_04_test {

    use crate::helpers::parse_puzzle_input::Parser;

    use super::*;

    #[derive(Debug)]
    struct TestInput {
        barcode: &'static str,
        expected_instructions: &'static str,
        expected_output: &'static str,
    }

    const TEST_INPUTS_1: [TestInput; 6] = [
        TestInput {
            barcode: "rgbrgbrgbr",
            expected_instructions: "rgb",
            expected_output: "rgbrgbrgbr",
        },
        // ("rgbrgbrgbr", "rgb", "rgbrgbrgbr", 3),
        TestInput {
            barcode: "?rv",
            expected_instructions: "vr",
            expected_output: "vrv",
        },
        // ("?rv", "vr", "vrv", 2),
        TestInput {
            barcode: "o??v???y",
            expected_instructions: "ovyvo",
            expected_output: "ovyvoovy",
        },
        // ("o??v???y", "ovyvo", "ovyvoovy", 5),
        TestInput {
            barcode: "??bg?v??",
            expected_instructions: "bvbg",
            expected_output: "bvbgbvbg",
        },
        // ("??bg?v??", "bvbg", "bvbgbvbg", 4),
        TestInput {
            barcode: "??b?????",
            expected_instructions: "b",
            expected_output: "bbbbbbbb",
        },
        // ("??b?????", "b", "bbbbbbbb", 1),
        TestInput {
            barcode: "???",
            expected_instructions: "r",
            expected_output: "rrr",
        },
        // ("???", "r", "rrr", 1),
    ];

    use crate::helpers::parse_puzzle_input::parse_mode;

    #[derive(Debug)]
    struct TestInputData {
        barcode: ShippingBarCode,
        instruction: ShippingBarCode,
        instruction_len: usize,
    }

    fn convert_input_to_testable_data(ti: &TestInput) -> Result<TestInputData> {
        let barcode = parse_mode::ShippingBarCode::parse_str(ti.barcode)
            .expect("Could not parse barcode")[0]
            .clone();
        let instruction = parse_mode::ShippingBarCode::parse_str(ti.expected_instructions)
            .expect("Could not parse instruction")[0]
            .clone();
        let instruction_len = ti.expected_instructions.len();
        Ok(TestInputData {
            barcode,
            instruction,
            instruction_len,
        })
    }

    fn compare_instructions(
        to_test: &[ShippingBarCodeColor],
        expected: &[ShippingBarCodeColor],
    ) -> Result<()> {
        if to_test.len() != expected.len() {
            return Err(anyhow!(
                "Length mismatch.\n\tGot\t\t{:?}({})\n\tExpected\t{:?}({})",
                to_test,
                to_test.len(),
                expected,
                expected.len()
            ));
        }
        for (t, e) in to_test.iter().zip(expected) {
            if *e == ShippingBarCodeColor::Any {
                continue;
            } else if *t != *e {
                return Err(anyhow!(
                    "Content mismatch: got {:?}, expected {:?}",
                    to_test,
                    expected
                ));
            }
        }
        Ok(())
    }

    #[test]
    fn example_1() {
        let test_inputs =
            TEST_INPUTS_1.map(|ti| convert_input_to_testable_data(&ti).expect("Test data fail"));
        // let test_inputs = vec![TEST_INPUTS[3]];
        let mut sum = 0;
        for (idx, ti) in test_inputs[0..].iter().enumerate() {
            println!("Input {idx}: {:?}", ti.barcode);
            let instruction =
                calculate_min_instruction(&ti.barcode).expect("Could not create instruction");

            println!("\tInstruction: {:?}", instruction);
            assert!(
                check_printable(&ti.instruction, &ti.barcode).is_some(),
                "Test input instruction is not printable. Bug in \"check_printable\""
            );
            assert!(
                check_printable(&instruction, &ti.barcode).is_some(),
                "Found instruction is not printable. Bug in \"calculate_min_instruction\""
            );
            assert_eq!(instruction.len(), ti.instruction_len);
            println!("  Ok");
            sum += instruction.len();
        }
        assert_eq!(sum, 16);
    }

    #[test]
    fn test_slicing() {
        let input = "abcd";
        for length in 0..input.len() {
            for start in 0..(input.len() - length) {
                let end = start + length;
                let slice = &input[start..=end];
                println!("{slice}");
            }
        }
    }

    const TEST_INPUTS_2: [(&'static str, usize); 8] = [
        ("#...#\r\n.....\r\n.....\r\n.....\r\n#...#\r\n", 1),
        (".#...\r....#\r.....\r#....\r...#.", 1),
        ("..#..\r.....\r#...#\r.....\r..#..", 1),
        (
            "....#..\r.......\r#......\r.......\r......#\r.......\r..#....",
            1,
        ),
        (
            "#..#..#\r.......\r.......\r#..#..#\r.......\r.......\r#..#..#",
            6,
        ),
        (
            "..#....\r....#..\r.#....#\r...#...\r#....#.\r..#....\r....#..",
            6,
        ),
        ("#.###\r.##.#\r##.##\r.#.#.\r.##.#", 5),
        (
            "#######\r#######\r#######\r#######\r#######\r#######\r#######",
            196,
        ),
    ];

    #[test]
    fn example_2() {
        let test_inputs = TEST_INPUTS_2;
    }
}
