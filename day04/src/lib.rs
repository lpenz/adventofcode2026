// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

use std::collections::HashSet;

pub const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

#[derive(enumchar::EnumChar, Debug, PartialEq, Eq, Clone, Copy, Default, Hash)]
pub enum Color {
    #[default]
    #[char('?')]
    Unknown,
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

pub mod parser {
    use aoc::parser_winnow::*;

    use super::*;

    fn color(input: &mut &str) -> ModalResult<Color> {
        none_of(['\n'])
            .try_map(|c: char| Color::try_from(c).map_err(char_err))
            .parse_next(input)
    }

    pub fn line(input: &mut &str) -> ModalResult<Vec<Color>> {
        let mut colors = vec![color.parse_next(&mut *input)?];
        while !input.starts_with('\n') && !input.is_empty() {
            colors.push(color.parse_next(&mut *input)?);
        }
        let _ = newline.parse_next(input)?;
        Ok(colors)
    }

    pub fn all(input: &mut &str) -> ModalResult<Vec<Vec<Color>>> {
        let mut lines = vec![line.parse_next(&mut *input)?];
        while !input.is_empty() {
            lines.push(line.parse_next(&mut *input)?);
        }
        Ok(lines)
    }

    pub fn parse(input: &str) -> Result<Vec<Vec<Color>>> {
        aoc::parser_winnow::parse(input, all)
    }

    #[test]
    fn test() -> Result<()> {
        let input = parse(crate::EXAMPLE)?;
        assert_eq!(input.len(), 6);
        Ok(())
    }
}

// Algorithm:

pub fn eval(barcode: &[Color]) -> usize {
    let r = (1..barcode.len())
        .find(|i| std::iter::zip(barcode, barcode[0..*i].iter().cycle()).all(|(a, b)| a == b))
        .unwrap_or(barcode.len());
    eprintln!("{:?} => {}", barcode, r);
    r
}

#[test]
fn test_eval() {
    let input = parser::parse(EXAMPLE).unwrap();
    assert_eq!(eval(&input[0]), 3);
}

pub fn rec(candidates: &HashSet<Color>, barcode: &[Color], mut i: usize) -> usize {
    while i < barcode.len() && barcode[i] != Color::Unknown {
        i += 1;
    }
    if i == barcode.len() {
        return eval(barcode);
    }
    let mut bc = Vec::from(barcode);
    candidates
        .iter()
        .map(|c| {
            bc[i] = *c;
            rec(candidates, &bc, i + 1)
        })
        .min()
        .unwrap()
}

pub fn process_barcode(barcode: Vec<Color>) -> usize {
    let candidates = barcode
        .iter()
        .filter(|c| c != &&Color::Unknown)
        .copied()
        .collect::<HashSet<_>>();
    if candidates.is_empty() {
        1
    } else {
        rec(&candidates, &barcode, 0)
    }
}
