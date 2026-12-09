use anyhow::{Result, anyhow};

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
    Some(number_of_cycles)
}

pub(crate) fn calculate_min_instruction(input: &ShippingBarCode) -> Result<ShippingBarCode> {
    for length in 1..=input.len() {
        let base_instruction = &input[0..length];

        for variant in try_all_combinations(base_instruction) {
            if check_printable(&variant, input).is_some() {
                return Ok(variant);
            }
        }
    }
    Err(anyhow!("No instruction was found"))
}

fn try_all_combinations(base: &[ShippingBarCodeColor]) -> Vec<ShippingBarCode> {
    let mut variants = Vec::new();
    let mut current = base.to_vec();
    let quest_indices = base
        .iter()
        .enumerate()
        .filter(|(_, c)| **c == ShippingBarCodeColor::Any)
        .map(|(i, _)| i)
        .collect::<Vec<_>>();

    if quest_indices.is_empty() {
        variants.push(current);
        return variants;
    }

    fn solve(
        indices: &[usize],
        colors: &[ShippingBarCodeColor],
        current: &mut Vec<ShippingBarCodeColor>,
        variants: &mut Vec<ShippingBarCode>,
    ) {
        if indices.is_empty() {
            variants.push(current.clone());
            return;
        }

        let idx = indices[0];
        for color in colors {
            current[idx] = *color;
            solve(&indices[1..], colors, current, variants);
        }
    }

    solve(
        &quest_indices,
        &ShippingBarCodeColor::specifics(),
        &mut current,
        &mut variants,
    );
    variants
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
