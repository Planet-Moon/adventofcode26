use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    f64::consts::PI,
};

#[derive(Debug)]
pub(crate) struct LightNode {
    id: u32,
    edges: BTreeSet<u32>,
}

impl From<&str> for LightNode {
    fn from(value: &str) -> Self {
        let a = value.split('-').collect::<Vec<_>>();
        let mut con_set = BTreeSet::new();
        a[1].split(',').for_each(|c| {
            let _ = con_set.insert(c.parse().unwrap());
        });
        Self {
            id: a[0].parse().unwrap(),
            edges: con_set,
        }
    }
}

#[derive(Debug)]
struct Grid {
    data: BTreeMap<u32, BTreeSet<u32>>,
}

impl Grid {
    pub(crate) fn new() -> Self {
        Self {
            data: BTreeMap::new(),
        }
    }

    pub(crate) fn add_led(&mut self, input: &LightNode) {
        if let Some(existing_edges) = self.data.get_mut(&input.id) {
            for new_edges in input.edges.iter() {
                existing_edges.insert(*new_edges);
            }
        } else {
            self.data.insert(input.id, input.edges.clone());
        }
        for edge in input.edges.iter() {
            if !self.data.contains_key(edge) {
                self.data.insert(*edge, BTreeSet::new());
            }
            let v = self.data.get_mut(edge).unwrap();
            v.insert(input.id);
        }
    }

    pub(crate) fn grow_grid(&self) -> Vec<Vec<&u32>> {
        let square_width = self.data.len().isqrt();
        let mut result: Vec<Vec<Option<&u32>>> = vec![vec![None; square_width]; square_width];
        let first_corner = self
            .data
            .iter()
            .find(|(_, edges)| edges.len() == 2)
            .unwrap();

        *result.first_mut().unwrap().first_mut().unwrap() = Some(first_corner.0);

        let mut border_pieces = self
            .data
            .iter()
            .filter(|(id, edges)| edges.len() <= 3 && *id != first_corner.0)
            .collect::<VecDeque<_>>();
        // go from first corner through edges until another corner is met
        let mut index = 1;
        let first_row = result.first_mut().unwrap();
        while let Some((piece_id, piece_connections)) = border_pieces.pop_front() {
            if piece_connections.contains(first_row[index - 1].unwrap()) {
                first_row[index] = Some(piece_id);
                index += 1;
                if index >= square_width {
                    break;
                }
            } else {
                border_pieces.push_back((piece_id, piece_connections)); // place was not found yet
            }
        }

        let mut index = 1;
        let mut first_column = result.iter_mut().map(|col| &mut col[0]).collect::<Vec<_>>();
        while let Some((piece_id, piece_connections)) = border_pieces.pop_front() {
            if piece_connections.contains(first_column[index - 1].unwrap()) {
                *first_column[index] = Some(piece_id);
                index += 1;
                if index >= square_width {
                    break;
                }
            } else {
                border_pieces.push_back((piece_id, piece_connections)); // place was not found yet
            }
        }

        let mut middle_pieces = self
            .data
            .iter()
            .filter(|(_, edges)| edges.len() > 3)
            .collect::<VecDeque<_>>();
        middle_pieces.append(&mut border_pieces);

        // println!("result before loop: {result:?} | {square_width}");
        for row in 1..square_width {
            for column in 1..square_width {
                while let Some((piece_id, piece_connections)) = middle_pieces.pop_front() {
                    if try_place(&mut result, piece_id, piece_connections, (row, column)) {
                        // println!("Added {piece_id} at pos ({row}, {column}):\n\t{result:?}");
                        break;
                    } else {
                        middle_pieces.push_back((piece_id, piece_connections));
                    }
                }
            }
        }

        // All options should have values now so let's unwrap all into a Vec<Vec<&u32>>
        result
            .into_iter()
            .map(|r| r.into_iter().map(|e| e.unwrap()).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    }
}
//
fn try_place<'a>(
    result: &mut Vec<Vec<Option<&'a u32>>>,
    piece_id: &'a u32,
    connections: &BTreeSet<u32>,
    position: (usize, usize),
) -> bool {
    let row = position.0;
    let col = position.1;
    let position = result
        .get_mut(position.0)
        .unwrap()
        .get_mut(position.1)
        .unwrap();
    if position.is_some() {
        panic!("Position ({row}, {col}) already owned by {position:?}");
    }
    let row_known = result[row - 1][col].unwrap();
    let col_known = result[row][col - 1].unwrap();
    if connections.contains(row_known) && connections.contains(col_known) {
        result[row][col] = Some(piece_id);
        true
    } else {
        false
    }
}

pub(crate) fn find_center_number(lines: &[LightNode]) -> u32 {
    let mut grid = Grid::new();
    for line in lines.iter() {
        grid.add_led(line);
    }

    // println!("Grid: {:?}", grid);
    let grid = grid.grow_grid();
    // println!("grid: {:?}", grid);
    let middle_idx = grid.len() / 2;
    let middle_number = grid[middle_idx][middle_idx];
    *middle_number
}

pub(crate) fn find_position_of_light(
    light_id: u32,
    orientation: &BTreeMap<u32, Position>,
    lines: &[LightNode],
) -> Position {
    let mut grid = Grid::new();
    for line in lines.iter() {
        grid.add_led(line);
    }

    // println!("Grid: {:?}", grid);
    let mut grid = grid.grow_grid();
    let offset = align_grid_to_orientation(&mut grid, orientation);
    let position = find_in_2d_matrix(&grid, &light_id).unwrap();

    Position {
        x: (position.x as isize + offset.dx) as usize,
        y: (position.y as isize + offset.dy) as usize,
    }
}

#[derive(Debug)]
struct CoordinateSystem {
    base_1: Vector,
    base_2: Vector,
}

impl CoordinateSystem {
    fn determinant(&self) -> isize {
        self.base_1.determinant(&self.base_2)
    }
}

#[derive(Debug, Clone, Copy)]
struct Vector {
    dx: isize,
    dy: isize,
}

impl Vector {
    pub(crate) fn new(from: &Position, to: &Position) -> Self {
        Self {
            dy: to.y as isize - from.y as isize,
            dx: to.x as isize - from.x as isize,
        }
    }

    pub(crate) fn length(&self) -> f64 {
        ((self.dx.pow(2) + self.dy.pow(2)) as f64).sqrt()
    }

    pub(crate) fn angle(&self, other: &Self) -> f64 {
        let dot = (self.dx * other.dx + self.dy * other.dy) as f64;
        let self_len = self.length();
        let other_len = other.length();
        let quot = dot / (self_len * other_len);
        quot.acos()
    }

    pub(crate) fn angle_deg(&self, other: &Self) -> f64 {
        let angle_rad = self.angle(other);
        180.0 * angle_rad / PI
    }

    pub(crate) fn determinant(&self, other: &Self) -> isize {
        self.dx * other.dy - self.dy * other.dx
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Position {
    pub(crate) x: usize,
    pub(crate) y: usize,
}

impl Position {
    pub(crate) fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Default)]
struct GridAngleOffset {
    flipped: bool,
    angle1: f64,
    angle2: f64,
}

fn compare_grid_angles(
    expected: &BTreeMap<u32, Position>,
    found: &BTreeMap<&u32, Position>,
) -> GridAngleOffset {
    // println!("expected {expected:?}");

    let expected_coord = {
        let origin = expected.get(&1).unwrap();
        // create two basis vectors
        let base_1 = Vector::new(origin, expected.get(&2).unwrap());
        let base_2 = Vector::new(origin, expected.get(&3).unwrap());
        CoordinateSystem { base_1, base_2 }
    };
    let found_coord = {
        let origin = found.get(&1).unwrap();
        // create two basis vectors
        let base_1 = Vector::new(origin, found.get(&2).unwrap());
        let base_2 = Vector::new(origin, found.get(&3).unwrap());
        CoordinateSystem { base_1, base_2 }
    };

    GridAngleOffset {
        flipped: match (
            expected_coord.determinant().signum(),
            found_coord.determinant().signum(),
        ) {
            (1, 1) | (-1, -1) => {
                // println!("Rotated");
                false
            }
            (-1, 1) | (1, -1) => {
                // println!("Flipped");
                true
            }
            (_, _) => unreachable!("This should not be the case. base vectors are collinear"),
        },
        angle1: expected_coord.base_1.angle_deg(&found_coord.base_1),
        angle2: expected_coord.base_2.angle_deg(&found_coord.base_2),
    }
}

fn find_in_2d_matrix<T>(matrix: &[Vec<T>], input: T) -> Option<Position>
where
    T: PartialEq,
{
    matrix.iter().enumerate().find_map(|(row_idx, row)| {
        row.iter()
            .enumerate()
            .find_map(|(col_idx, element)| {
                if *element == input {
                    Some(col_idx)
                } else {
                    None
                }
            })
            .map(|col_idx| Position {
                y: row_idx,
                x: col_idx,
            })
    })
}

fn find_orientation_in_2d_matrix<'b>(
    matrix: &Vec<Vec<&u32>>,
    orientation: &'b BTreeMap<u32, Position>,
) -> BTreeMap<&'b u32, Position> {
    let mut map = BTreeMap::new();
    orientation
        .keys()
        .map(|light_id| (light_id, find_in_2d_matrix(matrix, light_id).unwrap()))
        .for_each(|(id, position)| {
            let _ = map.insert(id, position);
        });
    map
}

fn flip_2d_matrix_vertically<T>(matrix: &[Vec<T>]) -> Vec<Vec<T>>
where
    T: Clone,
{
    matrix.iter().rev().cloned().collect::<Vec<_>>()
}

#[cfg(test)]
fn flip_2d_matrix_horizontally<T>(matrix: &[Vec<T>]) -> Vec<Vec<T>>
where
    T: Clone,
{
    matrix
        .iter()
        .map(|row| row.iter().rev().cloned().collect::<Vec<_>>())
        .collect::<Vec<_>>()
}

fn rotate_matrix_90<T>(matrix: &mut Vec<Vec<T>>) {
    let mut rest = matrix.as_mut_slice();
    let mut col_idx = 0;

    while let Some((top_row, remaining_rows)) = rest.split_first_mut() {
        top_row[col_idx + 1..]
            .iter_mut()
            .zip(remaining_rows.iter_mut())
            .for_each(|(top_elem, bottom_row)| {
                std::mem::swap(top_elem, &mut bottom_row[col_idx]);
            });

        rest = remaining_rows;
        col_idx += 1;
    }

    matrix.iter_mut().for_each(|row| row.reverse());
}

type InvisibleOffset = Vector;

fn align_grid_to_orientation(
    grid: &mut Vec<Vec<&u32>>,
    orientation: &BTreeMap<u32, Position>,
) -> InvisibleOffset {
    let mut found_pos = find_orientation_in_2d_matrix(grid, orientation);

    let mut grid_angle_offset = compare_grid_angles(orientation, &found_pos);

    if grid_angle_offset.flipped {
        println!("flipping");
        *grid = flip_2d_matrix_vertically(grid);
        found_pos = find_orientation_in_2d_matrix(grid, orientation);
        grid_angle_offset = compare_grid_angles(orientation, &found_pos);
        assert!(!grid_angle_offset.flipped);
        println!("Confirmed");
    }

    assert!((grid_angle_offset.angle1 - grid_angle_offset.angle2).abs() < 1e-6);
    let mut angle = grid_angle_offset.angle1;
    let mut counter = 0;
    while angle >= 90.0 {
        rotate_matrix_90(grid);
        counter += 1;
        println!("-- Grid rotated times: {counter:?}");
        found_pos = find_orientation_in_2d_matrix(grid, orientation);
        grid_angle_offset = compare_grid_angles(orientation, &found_pos);
        angle = grid_angle_offset.angle1;
    }

    println!("||| Should match");

    Vector::new(found_pos.get(&1).unwrap(), orientation.get(&1).unwrap())
}

#[cfg(test)]
mod day06_test {
    use crate::helpers::parse_puzzle_input::{Parser, parse_mode};

    use super::*;

    const INPUT: &'static str = "7-8\n
        6-9,8\n
        1-4,6\n
        5-7,6,2\n
        9-2,4\n
        3-1\n
        8-3";

    #[test]
    fn example_0() {
        let lines = parse_mode::LightNode::parse_str(INPUT).unwrap();
        println!("lines: {:?}", lines);
        let mut grid = Grid::new();
        for line in lines.iter() {
            grid.add_led(line);
        }

        println!("Grid: {:?}", grid);
        let grid = grid.grow_grid();
        println!("grid: {:?}", grid);
        let middle_idx = grid.len() / 2;
        let middle_number = grid[middle_idx][middle_idx];
        println!("middle number: {}", middle_number);
        assert_eq!(*middle_number, 6);
    }

    #[test]
    fn example_1() {
        let lines = parse_mode::LightNode::parse_str(INPUT).unwrap();
        let middle_number = find_center_number(&lines);
        println!("middle number: {middle_number}");
        assert_eq!(middle_number, 6);
    }

    #[test]
    fn example_2() {
        let lines = parse_mode::LightNode::parse_str(INPUT).unwrap();
        let mut grid = Grid::new();
        for line in lines.iter() {
            grid.add_led(line);
        }

        let grid = grid.grow_grid();
        println!("grid: {:?}", grid);

        let orientation: BTreeMap<u32, Position> = {
            let mut map = BTreeMap::new();
            map.insert(1, Position { y: 11, x: 20 });
            map.insert(2, Position { y: 10, x: 22 });
            map.insert(3, Position { y: 12, x: 20 });
            map
        };

        println!(">>> Grid unchanged");
        {
            let mut grid = grid.clone();
            let offset = align_grid_to_orientation(&mut grid, &orientation);
            let position = find_in_2d_matrix(&grid, &&2026).unwrap();

            let x = position.x as isize + offset.dx;
            let y = position.y as isize + offset.dy;
            println!("{x},{y}");
        }

        println!(">>> Flip vertically");

        let grid_flip_vert = flip_2d_matrix_vertically(&grid); // flip vertically
        println!("grid_flip_vert: {grid_flip_vert:?}");

        {
            let mut grid = grid_flip_vert.clone();
            align_grid_to_orientation(&mut grid, &orientation);
        }

        println!(">>> Flip horizontally");

        let grid_flip_hor = flip_2d_matrix_horizontally(&grid); // flip horizontally
        println!("grid_flip_hor: {grid_flip_hor:?}");

        {
            let mut grid = grid_flip_hor.clone();
            align_grid_to_orientation(&mut grid, &orientation);
        }

        println!(">>> Flip horizontally and vertically");

        let grid_flip_hor = flip_2d_matrix_horizontally(&grid); // flip horizontally
        let grid_flip_hor_vert = flip_2d_matrix_vertically(&grid_flip_hor); // flip vertically
        println!("grid_flip_hor_vert: {grid_flip_hor_vert:?}");

        {
            let mut grid = grid_flip_hor_vert.clone();
            align_grid_to_orientation(&mut grid, &orientation);
        }
        todo!()
    }
}
