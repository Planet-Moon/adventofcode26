use std::{array, collections::HashMap};

pub type ID = u32;
static INPUT01: [ID; 21] = [
    57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
];

fn increment(value: &mut usize) {
    *value = *value + 1;
}

fn create_histogram(values: &[ID]) -> HashMap<ID, usize> {
    let mut counter: HashMap<ID, usize> = HashMap::new();
    for id in values {
        match counter.get_mut(id) {
            Some(count) => increment(count),
            None => {
                let _ = counter.insert(*id, 1);
            }
        };
    }
    counter
}

#[derive(Debug)]
pub enum SortOrder {
    Ascending,
    Descending,
}

fn sort_histogram(histogram: HashMap<ID, usize>, sort_order: SortOrder) -> Vec<(ID, usize)> {
    let mut a = histogram
        .into_iter()
        .map(|f| f)
        .collect::<Vec<(ID, usize)>>();
    match sort_order {
        SortOrder::Ascending => a.sort_by(|(_, value1), (_, value2)| value1.cmp(value2)), // ascending,
        SortOrder::Descending => a.sort_by(|(_, value1), (_, value2)| value2.cmp(value1)), // descending,
    }
    a
}

pub fn find_3_most_common(values: &[ID]) -> [ID; 3] {
    let a = sort_histogram(create_histogram(values), SortOrder::Descending);
    array::from_fn(|i| a.get(i).unwrap().0)
}

pub fn find_3_least_common(values: &[ID]) -> [ID; 3] {
    let a = sort_histogram(create_histogram(values), SortOrder::Ascending);
    array::from_fn(|i| a.get(i).unwrap().0)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn find_3_most_common_test() {
        let common = find_3_most_common(&INPUT01);
        println!("Common: {:?}", common);
    }
}
