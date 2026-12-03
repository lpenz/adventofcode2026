// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

pub const EXAMPLE: &str = "0\n1\n";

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

    #[test]
    fn test() -> Result<()> {
        let input = parse(crate::EXAMPLE)?;
        assert_eq!(input.len(), 2);
        Ok(())
    }
}
