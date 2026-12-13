// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

pub const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

pub type Num = i64;

#[derive(Debug)]
pub enum Op {
    Add(Num),
    Subfrom(Num),
}

impl Op {
    pub fn eval(&self, value: Num) -> Num {
        match self {
            Op::Add(n) => value + n,
            Op::Subfrom(n) => n - value,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Cond {
    None,
    Lt(Num),
    Gt(Num),
}

impl Cond {
    pub fn eval(&self, value: Num) -> bool {
        match self {
            Cond::Lt(n) => &value < n,
            Cond::Gt(n) => &value > n,
            Cond::None => true,
        }
    }
}

#[derive(Debug)]
pub struct Expr {
    pub op: Op,
    pub cond: Cond,
}

impl Expr {
    pub fn eval(&self, value: Num) -> Num {
        if self.cond.eval(value) {
            self.op.eval(value)
        } else {
            value
        }
    }
}

#[test]
fn test_expr() {
    let input = parser::parse(EXAMPLE).unwrap();
    let mut value = 2026;
    for expr in &input {
        value = expr.eval(value);
    }
    assert_eq!(value, 3545);
}

pub mod parser {
    use aoc::parser_winnow::*;

    use super::*;

    fn cond(input: &mut &str) -> ModalResult<Cond> {
        if !input.starts_with(" if ") {
            return Ok(Cond::None);
        }
        " if acc ".parse_next(input)?;
        let dir = one_of(['<', '>']).parse_next(input)?;
        ' '.parse_next(input)?;
        let num = dec_int.parse_next(input)?;
        Ok(match dir {
            '<' => Cond::Lt(num),
            '>' => Cond::Gt(num),
            _ => panic!("unknown conditional operator"),
        })
    }

    fn expr_add(input: &mut &str) -> ModalResult<Expr> {
        "acc + ".parse_next(input)?;
        let num = dec_int.parse_next(input)?;
        let cond = cond.parse_next(input)?;
        let op = Op::Add(num);
        newline.parse_next(input)?;
        Ok(Expr { op, cond })
    }

    fn expr_subfrom(input: &mut &str) -> ModalResult<Expr> {
        let num = dec_int.parse_next(input)?;
        " - acc".parse_next(input)?;
        let cond = cond.parse_next(input)?;
        let op = Op::Subfrom(num);
        newline.parse_next(input)?;
        Ok(Expr { op, cond })
    }

    fn expr(input: &mut &str) -> ModalResult<Expr> {
        alt((expr_add, expr_subfrom)).parse_next(input)
    }

    fn line(input: &mut &str) -> ModalResult<Expr> {
        "acc = ".parse_next(input)?;
        let line = expr(input)?;
        Ok(line)
    }

    pub fn all(input: &mut &str) -> ModalResult<Vec<Expr>> {
        let mut lines = vec![line.parse_next(&mut *input)?];
        while !input.is_empty() {
            lines.push(line.parse_next(&mut *input)?);
        }
        Ok(lines)
    }

    pub fn parse(input: &str) -> Result<Vec<Expr>> {
        aoc::parser_winnow::parse(input, all)
    }

    #[test]
    fn test() -> Result<()> {
        let input = parse(crate::EXAMPLE)?;
        assert_eq!(input.len(), 12);
        Ok(())
    }
}
