use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug)]
struct LightNode {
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

fn parse_input(input: &str) -> Vec<LightNode> {
    input
        .split_whitespace()
        .into_iter()
        .map(|line| LightNode::from(line))
        .collect::<Vec<_>>()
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
            if self.data.get(edge).is_none() {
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

        while let Some((piece_id, piece_connections)) = middle_pieces.pop_front() {
            if !try_place(&mut result, piece_id, piece_connections) {
                middle_pieces.push_back((piece_id, piece_connections));
            }
        }

        result
            .into_iter()
            .map(|r| r.into_iter().map(|e| e.unwrap()).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    }
}

fn try_place<'a, 'b>(
    result: &'b mut Vec<Vec<Option<&'a u32>>>,
    piece_id: &'a u32,
    connections: &BTreeSet<u32>,
) -> bool {
    let flattend_index = result
        .iter()
        .flatten()
        .enumerate()
        .find_map(|(idx, element)| if element.is_none() { Some(idx) } else { None })
        .unwrap();
    let square_width = result.len();
    let row = flattend_index / square_width;
    let col = flattend_index % square_width;
    let row_known = result[row - 1][col].unwrap();
    let col_known = result[row][col - 1].unwrap();
    if connections.contains(row_known) && connections.contains(col_known) {
        result[row][col] = Some(piece_id);
        return true;
    } else {
        return false;
    }
}

#[cfg(test)]
mod day06_test {
    use super::*;

    const INPUT: &'static str = "7-8\n
        6-9,8\n
        1-4,6\n
        5-7,6,2\n
        9-2,4\n
        3-1\n
        8-3";

    fn expected_grid() -> Grid {
        let mut elements: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        {
            let mut edges = BTreeSet::new();
            edges.insert(1);
            edges.insert(9);
            elements.insert(4, edges);
        }
        {
            let mut edges = BTreeSet::new();
            edges.insert(2);
            edges.insert(4);
            edges.insert(6);
            elements.insert(9, edges);
        }
        {
            let mut edges = BTreeSet::new();
            edges.insert(5);
            edges.insert(9);
            elements.insert(2, edges);
        }
        Grid { data: elements }
    }

    #[test]
    fn example_0() {
        let lines = parse_input(INPUT);
        println!("lines: {:?}", lines);
        let mut grid = Grid::new();
        for line in lines.iter() {
            grid.add_led(line);
        }

        println!("Grid: {:?}", grid);
        let grid = grid.grow_grid();
        println!("grid: {:?}", grid);
        let middle_idx = grid.len() / 2;
        println!("middle number: {}", grid[middle_idx][middle_idx]);
        todo!()
    }
}
