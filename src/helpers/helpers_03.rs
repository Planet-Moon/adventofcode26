use anyhow::Result;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Tree {
    pub x: usize,
    pub y: usize,
}

pub(crate) type TreeList = Vec<Tree>;

fn find_tree_at_pos_xy(input: &TreeList, x: usize, y: usize) -> Option<&Tree> {
    input.iter().find(|t| t.x == x && t.y == y)
}

use find_all::FindAll;
fn find_all_with_feature<T, P>(input: &[T], mut predicate: P) -> Vec<&T>
where
    P: FnMut(&T) -> bool,
{
    let t = input.iter().find_all(|x| predicate(x));
    let mut result = Vec::new();
    if let Some(a) = t {
        for idx in a {
            result.push(&input[idx]);
        }
    }
    result
}

// fn find_trees_at_pos_x(input: &TreeList, x: usize) -> Vec<&Tree> {
//     find_all_with_feature(input, |t| t.x == x)
// }

// fn find_trees_at_pos_y(input: &TreeList, y: usize) -> Vec<&Tree> {
//     find_all_with_feature(input, |t| t.y == y)
// }

pub fn count_squares(input: &TreeList) -> Result<usize> {
    let (x_max, x_min) = {
        let it = input.iter().map(|t| t.x);
        (
            it.clone().max().expect("Cound not find max"),
            it.min().expect("Could not find min"),
        )
    };
    let (y_max, y_min) = {
        let it = input.iter().map(|t| t.y);
        (
            it.clone().max().expect("Cound not find max"),
            it.min().expect("Could not find min"),
        )
    };

    let mut squares: Vec<(&Tree, &Tree, &Tree, &Tree)> = Vec::new();
    for y in y_min..y_max {
        for x in x_min..x_max {
            let tree = find_tree_at_pos_xy(input, x, y);
            if tree.is_none() {
                continue;
            }
            let tree = tree.unwrap();

            // do raycasting here to find other trees
            for ray_x in (x + 1)..=x_max {
                if let Some(ray_tree) = find_tree_at_pos_xy(input, ray_x, y) {
                    let distance = ray_x - x;
                    if let Some(other_tree) = find_tree_at_pos_xy(input, x, y + distance)
                        && let Some(diagonally_tree) =
                            find_tree_at_pos_xy(input, ray_x, y + distance)
                    {
                        // all four trees needed found
                        squares.push((tree, ray_tree, other_tree, diagonally_tree));
                    }
                }
            }
        }
    }
    Ok(squares.len())
}

use itertools::Itertools;
/// Return true if duplicate is found
fn check_for_duplicate_square(
    squares: &[(&Tree, &Tree, &Tree, &Tree)],
    new_square: &(&Tree, &Tree, &Tree, &Tree),
) -> bool {
    let permutations = vec![
        new_square.0.clone(),
        new_square.1.clone(),
        new_square.2.clone(),
        new_square.3.clone(),
    ]
    .into_iter()
    .permutations(4)
    .unique();
    for v in permutations {
        let set = (&v[0], &v[1], &v[2], &v[3]);
        if squares.contains(&set) {
            return true;
        }
    }
    false
}

pub fn count_rotated_squares(input: &TreeList) -> Result<usize> {
    let (x_max, x_min) = {
        let it = input.iter().map(|t| t.x);
        (
            it.clone().max().expect("Cound not find max"),
            it.min().expect("Could not find min"),
        )
    };
    println!("x min {x_min}, max {x_max}");
    let (y_max, y_min) = {
        let it = input.iter().map(|t| t.y);
        (
            it.clone().max().expect("Cound not find max"),
            it.min().expect("Could not find min"),
        )
    };
    println!("y min {y_min}, max {y_max}");

    let mut squares: Vec<(&Tree, &Tree, &Tree, &Tree)> = Vec::new();
    for y in y_min..=y_max {
        for x in x_min..=x_max {
            let tree = find_tree_at_pos_xy(input, x, y);
            if tree.is_none() {
                continue;
            }
            let tree = tree.unwrap();
            println!("T {tree:?}");
            for ray_y in 0..=y_max {
                for ray_x in 0..=x_max {
                    if (ray_x == tree.x) && (ray_y == tree.y) {
                        continue;
                    }
                    if let Some(next) = find_tree_at_pos_xy(input, ray_x, ray_y) {
                        println!(" n {next:?}");
                        let vector = (ray_x as i32 - x as i32, ray_y as i32 - y as i32);
                        let vector_90 = (vector.1, vector.0);
                        let vector_diag = (vector.0 + vector_90.0, vector.1 + vector_90.1);

                        let position_90 =
                            ((tree.x as i32 + vector_90.0), (tree.y as i32 + vector_90.1));
                        let position_diag = (
                            (tree.x as i32 + vector_diag.0),
                            (tree.x as i32 + vector_diag.1),
                        );

                        let is_within_bounds = {
                            let x_max = x_max as i32;
                            let y_max = y_max as i32;
                            move |to_check: &(i32, i32)| {
                                (to_check.0 >= 0 && to_check.0 <= x_max)
                                    && (to_check.1 >= 0 && to_check.1 <= y_max)
                            }
                        };

                        if !is_within_bounds(&position_90) || !is_within_bounds(&position_diag) {
                            println!("Out of bounds");
                            continue;
                        }

                        if let Some(rot) = find_tree_at_pos_xy(
                            input,
                            position_90.0 as usize,
                            position_90.1 as usize,
                        ) {
                            println!("  r {rot:?}");
                            if let Some(diag) = find_tree_at_pos_xy(
                                input,
                                position_diag.0 as usize,
                                position_diag.1 as usize,
                            ) {
                                println!("   d {diag:?}");
                                let new_square = (tree, next, rot, diag);
                                println!("Propose: {new_square:?}");
                                if !check_for_duplicate_square(&squares, &new_square) {
                                    println!("  Added");
                                    squares.push(new_square);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(squares.len())
}

#[cfg(test)]
mod helpers_03_test {
    use crate::helpers::parse_puzzle_input::{Parser, parse_mode};

    use super::*;

    const TEST_INPUTS_1: [(&'static str, usize); 10] = [
        ("#...#\r\n.....\r\n.....\r\n.....\r\n#...#\r\n", 1),
        (".#..#\n\r.....\n\r.....\n\r.#..#\n\r.....\n\r", 1),
        (".....\n.....\n.##..\n.##..\n.....\n", 1),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1),
        ("#..#\n.##.\n.##.\n#..#\n", 2),
        ("#...#\n.....\n..#.#\n.....\n#.#.#\n", 2),
        (
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
            2,
        ),
        (".##..\n.##.#\n.....\n#.##.\n..##.\n", 2),
        ("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", 5),
        ("#####\n#####\n#####\n#####\n#####\n", 30),
    ];

    #[test]
    fn example_1() {
        let test_inputs = TEST_INPUTS_1;
        // let test_inputs = vec![TEST_INPUTS[3]];
        for (idx, (input, expected_squared)) in test_inputs.iter().enumerate() {
            let tree_list = parse_mode::TreeList::parse_str(input).expect("Could not parse input");
            println!("Running input {idx}:");
            assert_eq!(
                count_squares(&tree_list).expect("Could not count squares"),
                *expected_squared,
            );
            println!("  Ok");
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
        // let test_inputs = vec![TEST_INPUTS_2[1]];
        let test_inputs = &TEST_INPUTS_2[1..];
        for (idx, (input, expected_squared)) in test_inputs.iter().enumerate() {
            let tree_list = parse_mode::TreeList::parse_str(input).expect("Could not parse input");
            println!("Running input {idx}:");
            assert_eq!(
                count_rotated_squares(&tree_list).expect("Could not count squares"),
                *expected_squared,
            );
            println!("  Ok");
        }
    }
}
