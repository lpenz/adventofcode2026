// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

use std::collections::HashMap;

pub const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

pub type N = u32;

#[derive(Debug)]
pub struct Conn {
    pub left: N,
    pub right: Vec<N>,
}

pub mod parser {
    use aoc::parser_winnow::*;

    use super::*;

    fn right(input: &mut &str) -> ModalResult<Vec<N>> {
        let mut nums = vec![dec_uint.parse_next(&mut *input)?];
        while input.starts_with(',') {
            ','.parse_next(input)?;
            nums.push(dec_uint.parse_next(&mut *input)?);
        }
        Ok(nums)
    }

    fn line(input: &mut &str) -> ModalResult<Conn> {
        let l = dec_uint.parse_next(input)?;
        '-'.parse_next(input)?;
        let r = right.parse_next(input)?;
        let _ = newline.parse_next(input)?;
        Ok(Conn { left: l, right: r })
    }

    pub fn all(input: &mut &str) -> ModalResult<Vec<Conn>> {
        let mut lines = vec![line.parse_next(&mut *input)?];
        while !input.is_empty() {
            lines.push(line.parse_next(&mut *input)?);
        }
        Ok(lines)
    }

    pub fn parse(input: &str) -> Result<Vec<Conn>> {
        aoc::parser_winnow::parse(input, all)
    }

    #[test]
    fn test() -> Result<()> {
        let input = parse(crate::EXAMPLE)?;
        assert_eq!(input.len(), 7);
        Ok(())
    }
}

pub fn connections_from(input: Vec<Conn>) -> HashMap<N, Vec<N>> {
    let mut conns = HashMap::<N, Vec<N>>::default();
    for mut c in input {
        for r in &c.right {
            let e = conns.entry(*r).or_default();
            e.push(c.left);
        }
        let e = conns.entry(c.left).or_default();
        e.append(&mut c.right);
    }
    conns
}
