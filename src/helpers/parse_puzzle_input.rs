use anyhow::{Result, anyhow};
use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
    path::Path,
};

use crate::helpers::parse_puzzle_input::parse_mode::VectorU32;

pub trait Parser {
    type Output;

    fn parse(path: &Path) -> Result<Self::Output>;
}

pub mod parse_mode {
    pub struct VectorU32;
    #[cfg(feature = "day02")]
    pub struct String;
}

impl Parser for parse_mode::VectorU32 {
    type Output = Vec<u32>;

    fn parse(path: &Path) -> Result<Self::Output> {
        parse_to_vec_u32(path)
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
}

pub fn parse_puzzle_input<M: Parser>(path: &str, _: M) -> Result<M::Output> {
    let file_path = Path::new(path);
    if !file_path.exists() {
        return Err(anyhow!("File not found"));
    }
    M::parse(file_path)
}

fn parse_to_vec_u32(path: &Path) -> Result<Vec<u32>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut result = Vec::new();
    for line in reader.lines() {
        let line = line?;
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
}
