use anyhow::{Result, anyhow};
use std::{
    fs::File,
    io::{BufReader, Read},
    path::Path,
};

use crate::helpers::helpers_03::Tree;

pub(crate) trait Parser {
    type Output;

    fn parse(path: &Path) -> Result<Self::Output>;
    fn parse_str(input: &str) -> Result<Self::Output>;
}

pub(crate) mod parse_mode {
    pub struct VectorU32;
    #[cfg(feature = "day02")]
    pub struct String;
    #[cfg(feature = "day03")]
    pub struct TreeList;
}

impl Parser for parse_mode::VectorU32 {
    type Output = Vec<u32>;

    fn parse(path: &Path) -> Result<Self::Output> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        let mut buf = String::new();
        let _ = reader.read_to_string(&mut buf)?;
        Self::parse_str(&buf)
    }

    fn parse_str(input: &str) -> Result<Self::Output> {
        parse_to_vec_u32(input)
    }
}

impl Parser for parse_mode::String {
    type Output = String;

    fn parse(path: &Path) -> Result<Self::Output> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        let mut buf = String::new();
        let _ = reader.read_to_string(&mut buf)?;
        Ok(buf)
    }

    fn parse_str(input: &str) -> Result<Self::Output> {
        Ok(input.to_string())
    }
}

impl Parser for parse_mode::TreeList {
    type Output = crate::helpers::helpers_03::TreeList;

    fn parse(path: &Path) -> Result<Self::Output> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        let mut buf = String::new();
        let _ = reader.read_to_string(&mut buf)?;
        Self::parse_str(&buf)
    }

    fn parse_str(input: &str) -> Result<Self::Output> {
        let mut result = Vec::new();
        let lines = input.split_whitespace().collect::<Vec<&str>>();
        for (idx, line) in lines.into_iter().enumerate() {
            line.chars()
                .enumerate()
                .filter_map(|(i, c)| if c == '#' { Some(i) } else { None })
                .for_each(|e| result.push(Tree { x: e, y: idx }));
        }
        Ok(result)
    }
}

pub fn parse_puzzle_input<M: Parser>(path: &str, _: M) -> Result<M::Output> {
    let file_path = Path::new(path);
    if !file_path.exists() {
        return Err(anyhow!("File not found"));
    }
    M::parse(file_path)
}

fn parse_to_vec_u32(input: &str) -> Result<Vec<u32>> {
    let mut result = Vec::new();
    let lines = input.split_whitespace().collect::<Vec<&str>>();
    for line in lines {
        result.push(line.parse()?);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_to_vec_u32() {
        let path = "inputs/01.txt";
        let r = parse_puzzle_input(path, parse_mode::VectorU32).expect("Could not parse values");
        println!("values: {:?}", r);
    }

    #[test]
    fn test_parse_to_string() {
        let path = "inputs/02.txt";
        let r = parse_puzzle_input(path, parse_mode::String).expect("Could not parse values");
        println!("values: {:?}", r);
    }

    #[test]
    fn test_parse_to_treelist() {
        let path = "inputs/03.txt";
        let r = parse_puzzle_input(path, parse_mode::TreeList).expect("Could not parse values");
        println!("values: {:?}", r);
    }
}
