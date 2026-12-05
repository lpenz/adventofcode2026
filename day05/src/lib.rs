// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

pub const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

pub type T = u64;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Button {
    Num(T),
    Mul(T),
    Div(T),
    Replace(T, T),
    Oct,
    Bksp,
}

pub mod parser {
    use aoc::parser_winnow::*;

    use super::*;

    fn button_num(input: &mut &str) -> ModalResult<Button> {
        '['.parse_next(input)?;
        let n = dec_uint.parse_next(input)?;
        ']'.parse_next(input)?;
        Ok(Button::Num(n))
    }

    fn button_mul(input: &mut &str) -> ModalResult<Button> {
        '['.parse_next(input)?;
        '*'.parse_next(input)?;
        let n = dec_uint.parse_next(input)?;
        ']'.parse_next(input)?;
        Ok(Button::Mul(n))
    }

    fn button_div(input: &mut &str) -> ModalResult<Button> {
        '['.parse_next(input)?;
        '/'.parse_next(input)?;
        let n = dec_uint.parse_next(input)?;
        ']'.parse_next(input)?;
        Ok(Button::Div(n))
    }

    fn button_replace(input: &mut &str) -> ModalResult<Button> {
        '['.parse_next(input)?;
        let a = dec_uint.parse_next(input)?;
        "->".parse_next(input)?;
        let b = dec_uint.parse_next(input)?;
        ']'.parse_next(input)?;
        Ok(Button::Replace(a, b))
    }

    fn button_oct(input: &mut &str) -> ModalResult<Button> {
        "[oct]".parse_next(input)?;
        Ok(Button::Oct)
    }

    fn button_bksp(input: &mut &str) -> ModalResult<Button> {
        "[bksp]".parse_next(input)?;
        Ok(Button::Bksp)
    }

    fn button(input: &mut &str) -> ModalResult<Button> {
        alt((
            button_num,
            button_mul,
            button_div,
            button_replace,
            button_oct,
            button_bksp,
        ))
        .parse_next(input)
    }

    pub fn all(input: &mut &str) -> ModalResult<Vec<Button>> {
        let mut buttons = vec![button.parse_next(&mut *input)?];
        while !input.is_empty() && !input.starts_with('\n') {
            ' '.context(StrContext::Label("space")).parse_next(input)?;
            buttons.push(button.parse_next(&mut *input)?);
        }
        newline.parse_next(input)?;
        Ok(buttons)
    }

    pub fn parse(input: &str) -> Result<Vec<Button>> {
        aoc::parser_winnow::parse(input, all)
    }

    #[test]
    fn test() -> Result<()> {
        let input = parse(crate::EXAMPLE)?;
        assert_eq!(input.len(), 6);
        Ok(())
    }
}

#[derive(Debug, Default, Clone, Copy, Hash, PartialEq, Eq)]
pub struct Microwave {
    pub v: T,
}

impl Microwave {
    pub fn press(&mut self, button: &Button) -> Result<()> {
        match *button {
            Button::Num(n) => {
                if self.v == 0 {
                    self.v = n;
                } else {
                    self.v = format!("{}{}", self.v, n).parse::<T>().unwrap();
                }
            }
            Button::Mul(n) => {
                self.v *= n;
            }
            Button::Div(n) => {
                self.v /= n;
            }
            Button::Replace(a, b) => {
                let sv = self.v.to_string();
                let sa = a.to_string();
                let sb = b.to_string();
                self.v = sv.replace(&sa, &sb).parse::<T>().unwrap();
            }
            Button::Oct => {
                let s = format!("{:o}", self.v);
                self.v = s.parse::<T>().unwrap();
            }
            Button::Bksp => {
                let sv = self.v.to_string();
                let sv = &sv[0..sv.len() - 1];
                if sv.is_empty() {
                    return Err(eyre!("bksp on one digit {}", self.v));
                }
                self.v = sv.parse::<T>().unwrap();
            }
        }
        if self.v.to_string().len() > 4 {
            return Err(eyre!("number too big {}", self.v));
        }
        Ok(())
    }
}
