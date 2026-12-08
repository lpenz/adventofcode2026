// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

pub use arrayvec::ArrayString;

pub const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8
";

pub type Seed = ArrayString<8>;
pub type N = usize;

pub mod parser {
    use aoc::parser_winnow::*;

    use super::*;

    pub fn all(input: &mut &str) -> ModalResult<(Seed, N, N)> {
        "Seed: ".parse_next(input)?;
        let seed = alphanumeric1.parse_next(input)?;
        let _ = newline.parse_next(input)?;
        "Password start: ".parse_next(input)?;
        let start = dec_uint.parse_next(input)?;
        let _ = newline.parse_next(input)?;
        "Password length: ".parse_next(input)?;
        let length = dec_uint.parse_next(input)?;
        let _ = newline.parse_next(input)?;
        Ok((Seed::from(seed).unwrap(), start, length))
    }

    pub fn parse(input: &str) -> Result<(Seed, N, N)> {
        aoc::parser_winnow::parse(input, all)
    }

    #[test]
    fn test() -> Result<()> {
        let input = parse(crate::EXAMPLE)?;
        assert_eq!(input.0.as_str(), "abcde");
        assert_eq!(input.1, 60);
        assert_eq!(input.2, 8);
        Ok(())
    }
}
