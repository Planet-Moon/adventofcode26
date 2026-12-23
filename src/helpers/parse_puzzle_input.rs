use anyhow::{Result, anyhow};
use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

pub(crate) trait Parser {
    type Output;

    fn parse(path: &Path) -> Result<Self::Output>;
    #[cfg(test)]
    fn parse_str(input: &str) -> Result<Self::Output>;
}

pub(crate) mod parse_mode {
    #[cfg(feature = "day01")]
    pub struct VectorU32;
    #[cfg(feature = "day02")]
    pub struct String;
    #[cfg(feature = "day03")]
    pub struct TreeList;
    #[cfg(feature = "day04")]
    pub struct ShippingBarCode;
    #[cfg(feature = "day04")]
    pub struct MultiLineBarCode;
    #[cfg(feature = "day05")]
    pub struct ButtonCode;
    #[cfg(feature = "day06")]
    pub struct LightNode;
    #[cfg(feature = "day07")]
    pub struct LocationDescription;
}

fn path_to_string(path: &Path) -> Result<String> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut buf = String::new();
    use std::io::Read;
    let _ = reader.read_to_string(&mut buf)?;
    Ok(buf)
}

#[cfg(feature = "day04")]
fn path_to_string_vec(path: &Path) -> Result<Vec<String>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    reader
        .lines()
        .map(|line| match line {
            Ok(line) => Ok(line),
            Err(e) => Err(anyhow!("{e}")),
        })
        .collect::<Result<Vec<String>>>()
}

#[cfg(feature = "day01")]
impl Parser for parse_mode::VectorU32 {
    type Output = Vec<u32>;

    fn parse(path: &Path) -> Result<Self::Output> {
        let buf = path_to_string(path)?;
        Self::parse_str(&buf)
    }

    fn parse_str(input: &str) -> Result<Self::Output> {
        parse_to_vec_u32(input)
    }
}

#[cfg(feature = "day02")]
impl Parser for parse_mode::String {
    type Output = String;

    fn parse(path: &Path) -> Result<Self::Output> {
        path_to_string(path)
    }

    fn parse_str(input: &str) -> Result<Self::Output> {
        Ok(input.to_string())
    }
}

#[cfg(feature = "day03")]
mod day03 {
    use super::*;
    use crate::helpers::helpers_03::Tree;

    impl Parser for parse_mode::TreeList {
        type Output = crate::helpers::helpers_03::TreeList;

        fn parse(path: &Path) -> Result<Self::Output> {
            let buf = path_to_string(path)?;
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
}

#[cfg(feature = "day04")]
mod day04 {
    use itertools::Itertools;

    use super::*;
    use crate::helpers::helpers_04::{ShippingBarCode, ShippingBarCodeColor};

    fn convert_to_shipping_barcode(input: &[&str]) -> Result<Vec<ShippingBarCode>> {
        input
            .iter()
            .map(|&line| convert_str_to_shipping_barcode(line))
            .collect::<Result<Vec<Vec<_>>>>()
    }

    fn convert_str_to_shipping_barcode(input: &str) -> Result<ShippingBarCode> {
        input
            .chars()
            .map(|c| ShippingBarCodeColor::try_from(&c))
            .collect::<Result<Vec<_>>>()
    }

    impl Parser for parse_mode::ShippingBarCode {
        type Output = Vec<crate::helpers::helpers_04::ShippingBarCode>;

        fn parse(path: &Path) -> Result<Self::Output> {
            let lines = path_to_string_vec(path)?;
            let strs = lines.iter().map(|f| f.as_str()).collect::<Vec<_>>();
            convert_to_shipping_barcode(&strs)
        }

        #[cfg(test)]
        fn parse_str(input: &str) -> Result<Self::Output> {
            let lines = input.split_whitespace().collect::<Vec<&str>>();
            convert_to_shipping_barcode(&lines)
        }
    }

    impl Parser for parse_mode::MultiLineBarCode {
        type Output = crate::helpers::helpers_04::ShippingBarCode;

        fn parse(path: &Path) -> Result<Self::Output> {
            let lines = path_to_string(path)?;
            let line = lines.split_whitespace().join("");
            convert_str_to_shipping_barcode(line.as_str())
        }

        #[cfg(test)]
        fn parse_str(input: &str) -> Result<Self::Output> {
            convert_str_to_shipping_barcode(input)
        }
    }
}

#[cfg(feature = "day05")]
mod day05 {

    use super::*;

    fn convert_to_button_press(
        inputs: &[&str],
    ) -> Result<Vec<crate::helpers::helpers_05::ButtonPress>> {
        inputs
            .iter()
            .map(|&input| Ok(input.try_into().expect("Could not parse input")))
            .collect()
    }

    impl Parser for parse_mode::ButtonCode {
        type Output = Vec<crate::helpers::helpers_05::ButtonPress>;

        fn parse(path: &Path) -> Result<Self::Output> {
            let lines = path_to_string(path)?;
            let lines = lines.split_whitespace().collect::<Vec<_>>();
            convert_to_button_press(&lines)
        }

        #[cfg(test)]
        fn parse_str(input: &str) -> Result<Self::Output> {
            let lines = input.split_whitespace().collect::<Vec<&str>>();
            convert_to_button_press(&lines)
        }
    }
}

#[cfg(feature = "day06")]
mod day06 {
    use crate::helpers::helpers_06::LightNode;

    use super::*;

    impl Parser for parse_mode::LightNode {
        type Output = Vec<crate::helpers::helpers_06::LightNode>;

        fn parse(path: &Path) -> Result<Self::Output> {
            let lines = path_to_string(path)?;
            let lines = lines
                .split_whitespace()
                .map(LightNode::from)
                .collect::<Vec<_>>();
            Ok(lines)
        }

        #[cfg(test)]
        fn parse_str(input: &str) -> Result<Self::Output> {
            let lines = input
                .split_whitespace()
                .map(LightNode::from)
                .collect::<Vec<_>>();
            Ok(lines)
        }
    }
}

#[cfg(feature = "day07")]
mod day07 {
    use crate::helpers::helpers_07::LocationDescription;

    use super::*;

    impl Parser for parse_mode::LocationDescription {
        type Output = Vec<crate::helpers::helpers_07::LocationDescription>;

        fn parse(path: &Path) -> Result<Self::Output> {
            let lines = path_to_string(path)?;
            let lines = lines
                .split_whitespace()
                .map(LocationDescription::from)
                .collect::<Vec<_>>();
            Ok(lines)
        }

        #[cfg(test)]
        fn parse_str(input: &str) -> Result<Self::Output> {
            let lines = input
                .split('\n')
                .filter(|line| line.len() > 0)
                .map(LocationDescription::from)
                .collect::<Vec<_>>();
            Ok(lines)
        }
    }
}

pub fn parse_puzzle_input<M: Parser>(path: &str, _: M) -> Result<M::Output> {
    let file_path = Path::new(path);
    if !file_path.exists() {
        return Err(anyhow!("File not found"));
    }
    M::parse(file_path)
}

#[cfg(feature = "day01")]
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

    #[cfg(feature = "day01")]
    #[test]
    fn test_parse_to_vec_u32() {
        let path = "inputs/01.txt";
        let r = parse_puzzle_input(path, parse_mode::VectorU32).expect("Could not parse values");
        println!("values: {:?}", r);
    }

    #[cfg(feature = "day02")]
    #[test]
    fn test_parse_to_string() {
        let path = "inputs/02.txt";
        let r = parse_puzzle_input(path, parse_mode::String).expect("Could not parse values");
        println!("values: {:?}", r);
    }

    #[cfg(feature = "day03")]
    #[test]
    fn test_parse_to_treelist() {
        let path = "inputs/03.txt";
        let r = parse_puzzle_input(path, parse_mode::TreeList).expect("Could not parse values");
        println!("values: {:?}", r);
    }
}
