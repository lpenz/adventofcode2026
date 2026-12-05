// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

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

fn eval(barcode: &[Color], period: usize) -> bool {
    std::iter::zip(barcode, barcode[0..period].iter().cycle()).all(|(a, b)| a == b)
}

fn try_periods(barcode: &[Color]) -> usize {
    (1..barcode.len())
        .into_iter()
        .find(|&period| {
            let mut bc = Vec::from(barcode);
            for i in 0..barcode.len() {
                if bc[i] == Color::Unknown {
                    if i >= period {
                        // Copy from behind i as they are never unknown:
                        bc[i] = bc[i - period];
                    } else {
                        // Look forward at multples of period:
                        for m in 1..barcode.len() {
                            let j = (i + m * period) % barcode.len();
                            if bc[j] != Color::Unknown {
                                bc[i] = bc[j];
                                break;
                            }
                        }
                    }
                } else if i > period && bc[i] != Color::Unknown && bc[i] != bc[i - period] {
                    // Short-circuit, we already know this one isn't going to make it:
                    return false;
                }
            }
            // We still need to check the result, because the code above doesn't cover all cases:
            eval(&bc, period)
        })
        .unwrap_or(barcode.len())
}

pub fn process_barcode(mut barcode: Vec<Color>) -> usize {
    // Move all unknowns at the start to the end:
    if let Some(r) = barcode
        .iter()
        .enumerate()
        .find(|&(_, &c)| c != Color::Unknown)
    {
        let mut prefix = barcode.split_off(r.0);
        prefix.append(&mut barcode);
        barcode = prefix;
    }
    try_periods(&barcode)
}

#[test]
fn test1() -> Result<()> {
    let input = parser::parse("v?b????y\n")?.remove(0);
    assert_eq!(process_barcode(input), 3);
    let input = parser::parse("b???gg?g\n")?.remove(0);
    assert_eq!(process_barcode(input), 3);
    let input = parser::parse("o?ybyr?r\n")?.remove(0);
    assert_eq!(process_barcode(input), 6);
    let input = parser::parse("yvy?bg??\n")?.remove(0);
    assert_eq!(process_barcode(input), 6);
    Ok(())
}
