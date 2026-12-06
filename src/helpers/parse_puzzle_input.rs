use anyhow::{Result, anyhow};
use std::{fs::File, io::BufRead, io::BufReader, path::Path};

#[derive(Debug)]
pub enum InputType {
    VectorU32(Vec<u32>),
}

#[derive(Debug)]
pub enum ParseMode {
    VectorU32,
}

fn parse_to_vec_u32(path: &Path) -> Result<InputType> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut result = Vec::new();
    for line in reader.lines() {
        let line = line?;
        result.push(line.parse()?);
    }
    Ok(InputType::VectorU32(result))
}

pub fn parse_puzzle_input(file: &str, parse_mode: ParseMode) -> Result<InputType> {
    let file = Path::new(file);
    if !file.exists() {
        Err(anyhow!("File does not exist"))
    } else {
        match parse_mode {
            ParseMode::VectorU32 => parse_to_vec_u32(file),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::helpers::parse_puzzle_input;

    use super::*;

    #[test]
    fn test_parse_to_vec_u32() {
        let path = "inputs/01.txt";
        let r = parse_puzzle_input(path, ParseMode::VectorU32).expect("Could not parse values");
        println!("values: {:?}", r);
    }
}
