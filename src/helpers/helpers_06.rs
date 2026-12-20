use std::collections::{BTreeMap, BTreeSet};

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
        println!(">add_led: {input:?}");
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
                println!("implicitly created: {edge}");
            }
            let v = self.data.get_mut(edge).unwrap();
            v.insert(input.id);
            println!("data: {:?}", self.data);
        }
    }

    pub(crate) fn grow_grid(&self) -> Vec<Vec<&u32>> {
        let square_width = self.data.len().isqrt();
        let mut result: Vec<Vec<Option<&u32>>> = vec![vec![None; square_width]; square_width];
        let corners = self
            .data
            .iter()
            .filter(|(_, edges)| edges.len() == 2)
            .collect::<Vec<_>>();
        println!("Corners: {:?}", corners);
        assert_eq!(corners.len(), 4);
        *result.first_mut().unwrap().first_mut().unwrap() = Some(corners[0].0);
        *result.first_mut().unwrap().last_mut().unwrap() = Some(corners[1].0);
        *result.last_mut().unwrap().first_mut().unwrap() = Some(corners[2].0);
        *result.last_mut().unwrap().last_mut().unwrap() = Some(corners[3].0);
        println!("result: {:?}", result);
        let mut edges = self
            .data
            .iter()
            .filter(|(_, edges)| edges.len() == 3)
            .collect::<Vec<_>>();
        while let Some(edge) = edges.pop() {
            edges.push(edge); // place was not found yet
        }
        let mut middle_pieces = self
            .data
            .iter()
            .filter(|(_, edges)| edges.len() > 3)
            .collect::<Vec<_>>();
        todo!()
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
    }
}
