// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

use std::collections::HashMap;

pub const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

pub mod parser {
    use aoc::parser_nom::*;

    // use super::*;

    fn num(input: &str) -> PResult<&str, u32> {
        nom::error::context("cannot parse u32", map_res(character::u32, u32::try_from)).parse(input)
    }

    fn line(input: &str) -> PResult<&str, u32> {
        let (input, num) = context("num err", num).parse(input)?;
        let (input, _) = character::newline(input)?;
        Ok((input, num))
    }

    pub fn parse(input: &str) -> Result<Vec<u32>> {
        aoc::parse_with!(multi::many1(line), input)
    }
}

#[test]
fn test() -> Result<()> {
    let input = parser::parse(EXAMPLE)?;
    assert_eq!(input.len(), 21);
    Ok(())
}

pub fn count_frequencies(input: Vec<u32>) -> Vec<(u32, usize)> {
    input
        .into_iter()
        .fold(HashMap::new(), |mut counter, n| {
            *counter.entry(n).or_insert(0) += 1;
            counter
        })
        .into_iter()
        .collect::<Vec<_>>()
}
