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
    use aoc::parser_winnow::*;

    // use super::*;

    fn line(input: &mut &str) -> ModalResult<u32> {
        let line = dec_uint.parse_next(input)?;
        let _ = newline.parse_next(input)?;
        Ok(line)
    }

    pub fn all(input: &mut &str) -> ModalResult<Vec<u32>> {
        let mut lines = vec![line.parse_next(&mut *input)?];
        while !input.is_empty() {
            lines.push(line.parse_next(&mut *input)?);
        }
        Ok(lines)
    }

    pub fn parse(input: &str) -> Result<Vec<u32>> {
        aoc::parser_winnow::parse(input, all)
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
