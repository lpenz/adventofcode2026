// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

use enumchar::EnumChar;

#[derive(Debug, EnumChar, PartialEq, Eq, Clone, Copy, Hash)]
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

impl Color {
    pub fn dist(a: &Color, b: &Color) -> usize {
        let i = *a as usize;
        let j = *b as usize;
        if j >= i { j - i } else { j + 6 - i }
    }

    pub fn next(&self) -> Color {
        match self {
            Color::R => Color::O,
            Color::O => Color::Y,
            Color::Y => Color::G,
            Color::G => Color::B,
            Color::B => Color::V,
            Color::V => Color::R,
        }
    }

    pub fn prev(&self) -> Color {
        match self {
            Color::R => Color::V,
            Color::O => Color::R,
            Color::Y => Color::O,
            Color::G => Color::Y,
            Color::B => Color::G,
            Color::V => Color::B,
        }
    }
}

pub const PATTERN: [Color; 6] = [Color::R, Color::O, Color::Y, Color::G, Color::B, Color::V];

pub const EXAMPLE1: &str = "obbvb\n";
pub const EXAMPLE2: &str = "roygbv\n";
pub const EXAMPLE3: &str = "vbgyor\n";
pub const EXAMPLE4: &str = "vvvvvv\n";

pub mod parser {
    use aoc::parser_winnow::*;

    use super::*;

    fn color(input: &mut &str) -> ModalResult<Color> {
        // `TryFrom` is the single source of truth for valid chars; its error
        // message is carried by winnow as the error "cause".
        none_of(['\n'])
            .try_map(|c: char| Color::try_from(c).map_err(char_err))
            .parse_next(input)
    }

    pub fn all(input: &mut &str) -> ModalResult<Vec<Color>> {
        let mut colors = vec![color.parse_next(&mut *input)?];
        while !input.starts_with('\n') && !input.is_empty() {
            colors.push(color.parse_next(&mut *input)?);
        }
        let _ = newline.parse_next(input)?;
        Ok(colors)
    }

    pub fn parse(input: &str) -> Result<Vec<Color>> {
        aoc::parser_winnow::parse(input, all)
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

#[test]
fn test_dist() {
    for c in &PATTERN {
        assert_eq!(Color::dist(c, c), 0);
    }
    assert_eq!(Color::dist(&Color::R, &Color::O), 1);
    assert_eq!(Color::dist(&Color::O, &Color::R), 5);
}
