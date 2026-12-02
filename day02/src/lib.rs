// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

use enumchar::EnumChar;

#[derive(Debug, EnumChar, PartialEq, Eq)]
pub enum Color {
    #[char('r')]
    R,
    #[char('o')]
    O,
    #[char('y')]
    Y,
    #[char('g')]
    G,
    #[char('b')]
    B,
    #[char('v')]
    V,
}

pub const PATTERN: [Color; 6] = [Color::R, Color::O, Color::Y, Color::G, Color::B, Color::V];

pub const EXAMPLE1: &str = "obbvb\n";
pub const EXAMPLE2: &str = "roygbv\n";
pub const EXAMPLE3: &str = "vbgyor\n";
pub const EXAMPLE4: &str = "vvvvvv\n";

pub mod parser {
    use aoc::parser::*;

    use super::*;

    fn color(input: &str) -> PResult<&str, Color> {
        nom::error::context(
            "cannot parse color",
            map_res(nom::character::one_of("roygbv"), Color::try_from),
        )
        .parse(input)
    }

    fn line(input: &str) -> PResult<&str, Vec<Color>> {
        let (input, color) = multi::many1(color).parse(input)?;
        let (input, _) = character::newline(input)?;
        Ok((input, color))
    }

    pub fn parse(input: &str) -> Result<Vec<Color>> {
        aoc::parse_with!(line, input)
    }
}

#[test]
fn test() -> Result<()> {
    let input = parser::parse(EXAMPLE1)?;
    assert_eq!(input.len(), 5);
    let input = parser::parse(EXAMPLE2)?;
    assert_eq!(input.len(), 6);
    let input = parser::parse(EXAMPLE3)?;
    assert_eq!(input.len(), 6);
    let input = parser::parse(EXAMPLE4)?;
    assert_eq!(input.len(), 6);
    Ok(())
}
