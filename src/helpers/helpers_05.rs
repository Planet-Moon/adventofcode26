use std::{
    collections::{BTreeSet, HashSet},
    fmt::Debug,
    io::SeekFrom::Current,
    result,
    sync::LazyLock,
};

use anyhow::{Result, anyhow};
use regex::Regex;

use crate::helpers::tree::{NodeId, Tree};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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

impl From<&ButtonPress> for String {
    fn from(val: &ButtonPress) -> Self {
        format!(
            "[{}]",
            match val {
                ButtonPress::Append(v) => format!("{v}"),
                ButtonPress::Multiply(v) => format!("*{v}"),
                ButtonPress::Divide(v) => format!("/{v}"),
                ButtonPress::Replace(from, to) => format!("{from}->{to}"),
                ButtonPress::ToOctal => "oct".to_string(),
                ButtonPress::Backspace => "bksp".to_string(),
            }
        )
    }
}

fn find_all_variants<T>(input: &[T], n: usize) -> Vec<Vec<&T>> {
    itertools::Itertools::multi_cartesian_product(itertools::repeat_n(input.iter(), n)).collect()
}

fn button_action(screen: &mut String, button: &ButtonPress) {
    let screen_number = {
        match screen.parse::<i64>() {
            Ok(v) => v,
            Err(e) => panic!("{e}: Cound not parse value from {}", screen),
        }
    };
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
    // println!("button: {button:?}, pre: {screen_number}, post: {screen}");
}

fn execute_button_actions(input: &[ButtonPress]) -> String {
    let mut screen = "0".to_string();
    for button in input {
        button_action(&mut screen, button);
    }
    screen
}

pub fn find_unique_numbers_for_buttons(input: &[ButtonPress]) -> HashSet<i64> {
    let mut result = HashSet::new();
    let variants = (1..=3).map(|n| find_all_variants(input, n)).flatten();
    let values = variants.map(|btn_sequence| {
        let tmp = btn_sequence
            .iter()
            .map(|&btn| btn.clone())
            .collect::<Vec<_>>();
        execute_button_actions(&tmp).parse::<i64>().unwrap()
    });
    values.for_each(|value| {
        let _ = result.insert(value);
    });
    result
}

fn execute_buttons_actions_bound(input: &[ButtonPress], n_digits: usize) -> String {
    let mut screen = "0".to_string();
    for btn in input {
        let old = screen.clone();
        button_action(&mut screen, btn);
        if screen.len() > n_digits {
            screen = old;
        }
    }
    screen
}

pub fn find_unique_numbers_for_buttons_bound(
    input: &[ButtonPress],
    n_digits: usize,
) -> HashSet<i64> {
    let mut result = HashSet::new();
    let variants = (1..=input.len())
        .map(|n| find_all_variants(input, n))
        .flatten();
    println!(
        "n variants: {:?}",
        variants.clone().collect::<Vec<_>>().len()
    );
    let values = variants.map(|btn_sequence| {
        let tmp = btn_sequence
            .iter()
            .map(|&btn| btn.clone())
            .collect::<Vec<_>>();
        execute_buttons_actions_bound(&tmp, n_digits)
            .parse::<i64>()
            .unwrap()
    });
    values.for_each(|value| {
        let _ = result.insert(value);
    });
    result
}

fn walk_tree(
    tree: &mut Tree<String, ButtonPress>,
    current_node: NodeId,
    buttons: &Vec<ButtonPress>,
    results: &mut BTreeSet<i64>,
) {
    for button in buttons {
        let current_node = tree.get_node(current_node).unwrap();
        let screen_prev = current_node.data().to_string();
        let mut screen = screen_prev.clone();

        let edges_from_root = match tree.get_edges_from_root(current_node.id()) {
            Ok(edges) => edges,
            Err(e) => match e {
                super::tree::GetParentNodeError::NodeNotFound => panic!("Node not found"),
                super::tree::GetParentNodeError::IsRoot => vec![],
            },
        };
        // println!(">Edges from root {:?}", edges_from_root.len());
        let mut used_buttons = edges_from_root
            .into_iter()
            .map(|edge| edge.data())
            .collect::<Vec<_>>();
        used_buttons.push(button);
        button_action(&mut screen, &button);
        // println!(" Screen: {} by using buttons: {:?}", screen, used_buttons);
        if screen.len() <= 4 && screen != screen_prev {
            // println!("adding node and inserting to result");
            let node_id = tree
                .add_node(current_node.id(), screen.clone(), button.clone())
                .unwrap();
            // println!("set: {:?}", results);
            let value = screen.parse().unwrap();
            if results.insert(value) {
                println!("Value: {value}");
                // println!("Walking further as value was not in the set");
                // if value is new in set walk further
                walk_tree(&mut *tree, node_id, &buttons, results);
            }
        }
    }
}

fn walk_tree_looping(
    tree: &mut Tree<String, ButtonPress>,
    current_node: NodeId,
    buttons: &Vec<ButtonPress>,
    results: &mut BTreeSet<i64>,
) {
    let mut stack = vec![current_node];

    while let Some(current_node) = stack.pop() {
        for button in buttons {
            let screen_prev = tree.get_node(current_node).unwrap().data();
            let mut screen = screen_prev.clone();
            button_action(&mut screen, button);

            if screen.len() <= 4 && screen != *screen_prev {
                let node_id = tree
                    .add_node(current_node, screen.clone(), button.clone())
                    .unwrap();
                let value = screen.parse().unwrap();
                if results.insert(value) {
                    stack.push(node_id);
                }
            }
        }
    }
}

pub fn walk_button_combinations(
    buttons: Vec<ButtonPress>,
) -> (Tree<String, ButtonPress>, BTreeSet<i64>) {
    let mut result = BTreeSet::new();
    let mut tree = Tree::new(format!("0")); // tree nodes are screen, edges are buttons
    let root_id = tree.get_root().id();
    walk_tree_looping(&mut tree, root_id, &buttons, &mut result);
    (tree, result)
}

#[cfg(test)]
mod helpers_05_test {

    use std::collections::{HashMap, HashSet};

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
        let input = permutations
            .into_iter()
            .map(|a| a.iter().map(|&b| b.clone()).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let number = execute_button_actions(&input[0]);
        println!("Number: {:?}", number);
    }

    #[test]
    fn btn_replace_0() {
        let instruction = "[1->8]";
        let button = instruction.try_into().unwrap();
        assert_eq!(button, ButtonPress::Replace('1', '8'));
        let mut screen = "101".to_string();
        button_action(&mut screen, &button);
        assert_eq!(screen, "808");
    }

    #[test]
    fn btn_replace_1() {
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
    fn test_find_all_variants() {
        let mut hashmap = HashMap::new();
        for (number, btn_string) in EXAMPLE_PERMUTATIONS {
            hashmap.insert(btn_string, number);
        }

        let buttons = INPUT
            .split_whitespace()
            .map(|f| f.try_into().unwrap())
            .collect::<Vec<ButtonPress>>();
        let btn_variants = vec![
            find_all_variants(&buttons, 1),
            find_all_variants(&buttons, 2),
            find_all_variants(&buttons, 3),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        println!("Btn variants: {btn_variants:?}");
        let mut distinct_numbers = HashSet::new();
        for btn_sequence in btn_variants.into_iter() {
            let btn_sequence = btn_sequence
                .into_iter()
                .map(|button| button.clone())
                .collect::<Vec<_>>();
            let btn_seq_string = btn_sequence
                .iter()
                .map(|btn| btn.into())
                .collect::<Vec<String>>()
                .join(" ");
            println!("{btn_seq_string}");
            if let Some(_) = hashmap.remove(btn_seq_string.as_str()) {
                println!("Found");
            }
            let screen = execute_button_actions(&btn_sequence);
            println!("{screen}");
            let number = screen.parse::<i64>().unwrap();
            distinct_numbers.insert(number);
        }
        assert!(hashmap.is_empty());
        println!("Remaining: {:?}", hashmap);
        println!("Distinct numbers: {distinct_numbers:?}");
        let sum: i64 = distinct_numbers.iter().sum();
        println!("Expected 4268, got {sum}");
        assert_eq!(4268, sum);
    }

    #[test]
    fn test_find_all_variants_2() {
        let buttons = INPUT
            .split_whitespace()
            .map(|f| f.try_into().unwrap())
            .collect::<Vec<ButtonPress>>();
        let a = find_unique_numbers_for_buttons(&buttons);
        assert_eq!(a.iter().sum::<i64>(), 4268);
    }

    #[test]
    fn test_bounded_0() {
        let btns = [
            ButtonPress::Append(4),
            ButtonPress::Append(0),
            ButtonPress::Append(9),
            ButtonPress::Append(6),
            ButtonPress::Multiply(2),
            ButtonPress::Multiply(2),
        ];
        assert_eq!(execute_buttons_actions_bound(&btns[0..=3], 4), "4096");
        assert_eq!(execute_buttons_actions_bound(&btns[0..=4], 4), "8192");
        assert_eq!(execute_buttons_actions_bound(&btns[0..=5], 4), "8192");
    }

    #[test]
    fn test_bounded_1() {
        let buttons = INPUT
            .split_whitespace()
            .map(|f| f.try_into().unwrap())
            .collect::<Vec<ButtonPress>>();
        let a = find_unique_numbers_for_buttons_bound(&buttons, 4);
        println!("a: {a:?}");
        assert_eq!(a.iter().sum::<i64>(), 35332647);
    }

    #[test]
    fn find_all_var_carthesian() {
        let input = vec!["a", "b", "c", "d"];
        let variants =
            itertools::Itertools::multi_cartesian_product(itertools::repeat_n(input.iter(), 3))
                .collect::<Vec<_>>();
        println!("variants {variants:?}");
    }
}

#[cfg(test)]
mod helpers_05_2_test {
    use super::*;

    #[test]
    fn test_walk_button_combinations() {
        // [oct] [1->9] [*9] [*5] [/3] [6] [bksp] [9] [0->2]
        let buttons = vec![
            ButtonPress::ToOctal,
            ButtonPress::Replace('1', '9'),
            ButtonPress::Multiply(9),
            ButtonPress::Multiply(5),
            ButtonPress::Divide(3),
            ButtonPress::Append(6),
            ButtonPress::Backspace,
            ButtonPress::Append(9),
            ButtonPress::Replace('0', '2'),
        ];
        let (tree, numbers) = walk_button_combinations(buttons);
        println!("numbers: {:?}", numbers);
        println!("sum: {}", numbers.iter().sum::<i64>());
        // println!("tree: {tree}");
        assert!(false);
    }
}
