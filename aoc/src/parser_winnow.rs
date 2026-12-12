// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use std::io::BufRead;

pub use color_eyre::Report;
pub use color_eyre::Result;
pub use color_eyre::eyre::eyre;
pub use winnow::ModalResult;
pub use winnow::Parser;
pub use winnow::ascii;
pub use winnow::ascii::alpha1;
pub use winnow::ascii::alphanumeric1;
pub use winnow::ascii::dec_int;
pub use winnow::ascii::dec_uint;
pub use winnow::ascii::newline;
pub use winnow::combinator;
pub use winnow::combinator::alt;
pub use winnow::combinator::eof;
pub use winnow::combinator::repeat;
pub use winnow::error::ContextError;
pub use winnow::error::ErrMode;
pub use winnow::error::FromExternalError;
pub use winnow::error::StrContext;
pub use winnow::token;
pub use winnow::token::any;
pub use winnow::token::literal;
pub use winnow::token::none_of;
pub use winnow::token::one_of;

/// Wrap an `enumchar` `TryFrom<char>` error so winnow's `ContextError` can
/// carry it: it is shown as the cause of the parse error.
pub fn char_err(msg: String) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, msg)
}

/// Run a parser over the whole input, converting parse errors to a report.
pub fn parse<'i, O, P>(input: &'i str, mut parser: P) -> Result<O>
where
    P: Parser<&'i str, O, ErrMode<ContextError>>,
{
    (
        parser.by_ref(),
        eof.context(StrContext::Label("end of input")),
    )
        .parse(input)
        .map(|(output, _)| output)
        .map_err(|e| eyre!("error reading input:\n{}", e))
}

pub fn space<'i>(input: &mut &'i str) -> ModalResult<&'i str> {
    literal(" ").parse_next(input)
}

pub fn many0_spaces<'i>(input: &mut &'i str) -> ModalResult<Vec<&'i str>> {
    repeat(0.., space).parse_next(input)
}

pub fn digit1_one_of<'i>(valid: &'i str) -> impl FnMut(&mut &str) -> ModalResult<u8> + use<'i> {
    move |input| {
        one_of(|c: char| valid.contains(c))
            .map(|c: char| c.to_digit(10).unwrap() as u8)
            .parse_next(input)
    }
}

pub fn digit1(input: &mut &str) -> ModalResult<u8> {
    digit1_one_of("0123456789").parse_next(input)
}

pub fn lowercase_char(input: &mut &str) -> ModalResult<char> {
    one_of(|c: char| c.is_ascii_lowercase()).parse_next(input)
}

pub fn lowercase_str(input: &mut &str) -> ModalResult<String> {
    repeat(1.., lowercase_char)
        .map(|cs: Vec<char>| cs.into_iter().collect())
        .parse_next(input)
}

pub fn grid_line<'i, O, P>(mut f: P) -> impl FnMut(&mut &'i str) -> ModalResult<Vec<O>>
where
    P: Parser<&'i str, O, ErrMode<ContextError>>,
{
    move |input| {
        // Loop instead of `repeat` so a bad cell reports its own error and
        // position instead of a generic "end of line" from `repeat`.
        let mut cells = vec![f.parse_next(&mut *input)?];
        while !input.starts_with('\n') && !input.is_empty() {
            cells.push(f.parse_next(&mut *input)?);
        }
        let _ = newline
            .context(StrContext::Label("end of line"))
            .parse_next(input)?;
        Ok(cells)
    }
}

pub fn grid<'i, O, P>(f: P) -> impl FnMut(&mut &'i str) -> ModalResult<Vec<Vec<O>>>
where
    P: Parser<&'i str, O, ErrMode<ContextError>>,
{
    let mut line = grid_line(f);
    move |input| {
        // Loop instead of `repeat` so a bad line reports its own error and
        // position instead of a generic "unexpected input" from `eof`.
        let mut grid = vec![line.parse_next(&mut *input)?];
        while !input.starts_with('\n') && !input.is_empty() {
            grid.push(line.parse_next(&mut *input)?);
        }
        Ok(grid)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn digits(input: &mut &str) -> ModalResult<Vec<u8>> {
        repeat(1.., digit1).parse_next(input)
    }

    #[test]
    fn test_helpers() -> Result<()> {
        assert_eq!(parse("123", digits)?, vec![1, 2, 3]);
        assert_eq!(parse("   ", many0_spaces)?, vec![" "; 3]);
        assert_eq!(parse("abc", lowercase_str)?, String::from("abc"));
        assert!(parse("aBc", lowercase_str).is_err());
        assert!(parse("12x", digits).is_err());
        Ok(())
    }

    fn cell(input: &mut &str) -> ModalResult<char> {
        one_of(['.', '#']).parse_next(input)
    }

    #[test]
    fn test_grid() -> Result<()> {
        let parsed = parse(".#\n#.\n", grid(cell))?;
        assert_eq!(parsed, vec![vec!['.', '#'], vec!['#', '.']]);
        assert!(parse(".#\n#", grid(cell)).is_err());
        assert!(parse(".#", grid_line(cell)).is_err());
        assert_eq!(parse(".#\n", grid_line(cell))?, vec!['.', '#']);
        Ok(())
    }
}
