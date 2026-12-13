use std::sync::LazyLock;

use anyhow::anyhow;
use regex::Regex;

#[derive(Debug, Clone, PartialEq)]
pub enum ButtonPress {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(char, char),
    ToOctal,
    Backspace,
}

static OPERATION_REGEX: LazyLock<Vec<regex::Regex>> = LazyLock::new(|| {
    vec![
        Regex::new(r"\[.+\]").unwrap(),         // common pattern
        Regex::new(r"\[(\d+)\]").unwrap(),      // digit
        Regex::new(r"\[\*(\d+)\]").unwrap(),    // muliply digit
        Regex::new(r"\[\/(\d+)\]").unwrap(),    // divide digit
        Regex::new(r"\[(\d)->(\d)\]").unwrap(), // replace digit with digit
        Regex::new(r"\[oct\]").unwrap(),        // convert to octal
        Regex::new(r"\[bksp\]").unwrap(),       // backspace
    ]
});

impl TryFrom<String> for ButtonPress {
    type Error = anyhow::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        ButtonPress::try_from(value.as_str())
    }
}

impl TryFrom<&str> for ButtonPress {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let tests = OPERATION_REGEX
            .iter()
            .map(|re| re.captures(value))
            .collect::<Vec<_>>();

        if tests[0].is_none() {
            Err(anyhow!("Pattern mismatch"))
        } else if tests[1].is_some() {
            let captures = tests[1].as_ref().unwrap();
            Ok(ButtonPress::Append(
                captures
                    .get(1)
                    .map(|e| e.as_str())
                    .unwrap()
                    .parse()
                    .unwrap(),
            ))
        } else if tests[2].is_some() {
            let captures = tests[2].as_ref().unwrap();
            Ok(ButtonPress::Multiply(
                captures
                    .get(1)
                    .map(|e| e.as_str())
                    .unwrap()
                    .parse()
                    .unwrap(),
            ))
        } else if tests[3].is_some() {
            let captures = tests[3].as_ref().unwrap();
            Ok(ButtonPress::Divide(
                captures
                    .get(1)
                    .map(|e| e.as_str())
                    .unwrap()
                    .parse()
                    .unwrap(),
            ))
        } else if tests[4].is_some() {
            let captures = tests[4].as_ref().unwrap();
            Ok(ButtonPress::Replace(
                captures
                    .get(1)
                    .map(|e| e.as_str())
                    .unwrap()
                    .parse()
                    .unwrap(),
                captures
                    .get(2)
                    .map(|e| e.as_str())
                    .unwrap()
                    .parse()
                    .unwrap(),
            ))
        } else if tests[5].is_some() {
            Ok(ButtonPress::ToOctal)
        } else if tests[6].is_some() {
            Ok(ButtonPress::Backspace)
        } else {
            Err(anyhow!("How did I get here? Nothing matched"))
        }
    }
}

pub fn find_all_variants<T>(input: &[T], n: usize) -> Vec<Vec<&T>> {
    itertools::Itertools::multi_cartesian_product(itertools::repeat_n(input.iter(), n)).collect()
}

fn button_action(screen: &mut String, button: &ButtonPress) {
    let screen_number = screen.parse::<i64>().unwrap();
    match button {
        ButtonPress::Append(v) => {
            if screen == "0" {
                *screen = v.to_string();
            } else {
                screen.push_str(&v.to_string())
            }
        }
        ButtonPress::Multiply(v) => {
            *screen = format!("{}", screen_number * (*v));
        }
        ButtonPress::Divide(v) => {
            *screen = format!("{}", screen_number / (*v));
        }
        ButtonPress::Replace(r, v) => {
            *screen = screen.replace(&r.to_string(), &v.to_string());
        }
        ButtonPress::ToOctal => {
            *screen = format!("{:o}", screen_number);
        }
        ButtonPress::Backspace => {
            if screen.len() == 1 {
                *screen = "0".to_string();
            } else {
                screen.pop();
            }
        }
    }
    // println!("button: {button:?}, number: {screen_number}, screen: {screen}");
}

pub fn execute_button_actions(input: &[ButtonPress]) -> String {
    let mut screen = "0".to_string();
    for button in input {
        button_action(&mut screen, button);
    }
    screen
}

#[cfg(test)]
mod helpers_05_test {

    use crate::helpers::parse_puzzle_input::{self, Parser};

    use super::*;

    const INPUT: &'static str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    const EXAMPLE_PERMUTATIONS: [(i32, &'static str); 21] = [
        (1, "[9] [oct] [bksp]"),
        (2, "[9] [/2] [/2]"),
        (4, "[9] [/2]"),
        (5, "[9] [oct] [/2]"),
        (8, "[9] [*9] [bksp]"),
        (9, "[9]"),
        (11, "[9] [oct]"),
        (13, "[9] [oct] [oct]"),
        (36, "[9] [/2] [*9]"),
        (40, "[9] [*9] [/2]"),
        (49, "[9] [9] [/2]"),
        (81, "[9] [*9]"),
        (89, "[9] [*9] [1->9]"),
        (99, "[9] [9]"),
        (119, "[9] [oct] [9]"),
        (121, "[9] [*9] [oct]"),
        (143, "[9] [9] [oct]"),
        (729, "[9] [*9] [*9]"),
        (819, "[9] [*9] [9]"),
        (891, "[9] [9] [*9]"),
        (999, "[9] [9] [9]"),
    ];

    #[test]
    fn example_input_0() {
        for (idx, (number, instruction)) in EXAMPLE_PERMUTATIONS.iter().enumerate() {
            let buttons =
                <parse_puzzle_input::parse_mode::ButtonCode as Parser>::parse_str(instruction)
                    .unwrap();
            let screen = execute_button_actions(&buttons);
            let v: i32 = screen.parse().unwrap();
            println!("Idx {idx}");
            println!("Inst: {instruction}, got {v}, expected {number}");
            assert_eq!(v, *number);
        }
    }

    #[test]
    fn example_input_1() {
        let buttons =
            <parse_puzzle_input::parse_mode::ButtonCode as Parser>::parse_str(INPUT).unwrap();
        println!("Buttons: {:?}", buttons);
        let permutations = find_all_variants(&buttons, 3);
        println!("Permutations: {:?}", permutations);
        println!("Testing permutation: {:?}", permutations[0]);
        let number = execute_button_actions(&permutations[0]);
        println!("Number: {:?}", number);
    }

    #[test]
    fn btn_append() {
        let mut screen = &mut "0".to_string();
        let action = "[3]";
        let btn = action.try_into().unwrap();
        button_action(&mut screen, &btn);
        assert_eq!("3", screen);
    }

    #[test]
    fn btn_multiply() {
        let mut screen = &mut "123".to_string();
        let action = "[*11]";
        let btn = action.try_into().unwrap();
        button_action(&mut screen, &btn);
        assert_eq!("1353", screen);
    }

    #[test]
    fn btn_divide() {
        let mut screen = &mut "118".to_string();
        let action = "[/7]";
        let btn = action.try_into().unwrap();
        button_action(&mut screen, &btn);
        assert_eq!("2", screen);
    }

    #[test]
    fn btn_replace() {
        let mut screen = &mut "808".to_string();
        let action = "[8->1]";
        let btn = action.try_into().unwrap();
        button_action(&mut screen, &btn);
        assert_eq!("101", screen);
    }

    #[test]
    fn btn_octal() {
        let mut screen = &mut "123".to_string();
        let action = "[oct]";
        let btn = action.try_into().unwrap();
        button_action(&mut screen, &btn);
        assert_eq!("173", screen);
        button_action(&mut screen, &btn);
        assert_eq!("255", screen);
    }

    #[test]
    fn btn_backspace() {
        let mut screen = &mut "26".to_string();
        let action = "[bksp]";
        let btn = action.try_into().unwrap();
        button_action(&mut screen, &btn);
        assert_eq!("2", screen);
        button_action(&mut screen, &btn);
        assert_eq!("0", screen);
        button_action(&mut screen, &btn);
        assert_eq!("0", screen);
    }

    #[test]
    fn idiv() {
        assert_eq!(9i32 / 2i32, 4i32);
    }

    #[test]
    fn btn_append() {
        let instruction = "[1]";
        let button = instruction.try_into().unwrap();
        assert_eq!(button, ButtonPress::Append(1));
        let mut screen = "0".to_string();
        button_action(&mut screen, &button);
        assert_eq!(screen, "1");
    }

    #[test]
    fn btn_multiply_zero() {
        let instruction = "[*11]";
        let button = instruction.try_into().unwrap();
        assert_eq!(button, ButtonPress::Multiply(11));
        let mut screen = "0".to_string();
        button_action(&mut screen, &button);
        assert_eq!(screen, "0");
    }

    #[test]
    fn btn_multiply() {
        let instruction = "[*11]";
        let button = instruction.try_into().unwrap();
        assert_eq!(button, ButtonPress::Multiply(11));
        let mut screen = "123".to_string();
        button_action(&mut screen, &button);
        assert_eq!(screen, "1353"); // 11*123
    }

    #[test]
    fn btn_divide() {
        let instruction = "[/7]";
        let button = instruction.try_into().unwrap();
        assert_eq!(button, ButtonPress::Divide(7));
        let mut screen = "118".to_string();
        button_action(&mut screen, &button);
        assert_eq!(screen, "16");
        button_action(&mut screen, &button);
        assert_eq!(screen, "2");
    }

    #[test]
    fn btn_div() {
        let buttons = vec![ButtonPress::Append(9), ButtonPress::Divide(2)];
        let mut screen = "0".to_string();
        button_action(&mut screen, &buttons[0]);
        assert_eq!("9", screen);
        button_action(&mut screen, &buttons[1]);
        assert_eq!("4", screen);
    }

    #[test]
    fn btn_replace() {
        let instruction = "[1->8]";
        let button = instruction.try_into().unwrap();
        assert_eq!(button, ButtonPress::Replace('1', '8'));
        let mut screen = "101".to_string();
        button_action(&mut screen, &button);
        assert_eq!(screen, "808");
    }

    #[test]
    fn btn_octal() {
        let instruction = "[oct]";
        let button = instruction.try_into().unwrap();
        assert_eq!(button, ButtonPress::ToOctal);
        let mut screen = "123".to_string();
        button_action(&mut screen, &button);
        assert_eq!(screen, "173");
        button_action(&mut screen, &button);
        assert_eq!(screen, "255");
    }

    #[test]
    fn btn_backspace() {
        let instruction = "[bksp]";
        let button = instruction.try_into().unwrap();
        assert_eq!(button, ButtonPress::Backspace);
        let mut screen = "26".to_string();
        button_action(&mut screen, &button);
        assert_eq!(screen, "2");
        button_action(&mut screen, &button);
        assert_eq!(screen, "0");
        button_action(&mut screen, &button);
        assert_eq!(screen, "0");
    }

    #[test]
    fn test_find_all_variants() {
        let mut checklist = EXAMPLE_PERMUTATIONS
            .iter()
            .map(|(_, btns)| btns)
            .collect::<Vec<_>>();
        let buttons = INPUT
            .split_whitespace()
            .map(|f| f.try_into().unwrap())
            .collect::<Vec<ButtonPress>>();
        let btn_variants = find_all_variants(&buttons, 1);
        for i in btn_variants {
            let str = i
                .iter()
                .map(|&btn| -> String { btn.clone().try_into().unwrap() })
                .collect::<Vec<String>>()
                .join(" ");
        }
        assert!(checklist.is_empty());
    }

    fn find_all_var_carthesian() {
        let input = vec!["a", "b", "c", "d"];
        let variants =
            itertools::Itertools::multi_cartesian_product(itertools::repeat_n(input.iter(), 3))
                .collect::<Vec<_>>();
        println!("variants {variants:?}");
    }
}
