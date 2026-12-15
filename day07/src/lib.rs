// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

pub use arrayvec::ArrayString;

pub const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

pub type U = i64;

pub type Node = ArrayString<6>;

pub type Coord = (U, U);
pub type Steps = (U, U);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Loc {
    Abs(Node, Coord),
    Rel(Node, Steps, Node),
    Between(Node, Node, Node),
}

impl Loc {
    pub fn rel_steps(&self, node1: &Node, node2: &Node) -> Option<Steps> {
        match self {
            Loc::Rel(n1, steps, n2) => (n1 == node1 && n2 == node2).then_some(*steps),
            _ => None,
        }
    }
}

pub mod parser {
    use aoc::parser_winnow::*;

    use super::*;

    fn eat_zero_sign(input: &mut &str) -> ModalResult<()> {
        if input.starts_with("+0") {
            '+'.parse_next(input)?;
        } else if input.starts_with("-0") {
            '-'.parse_next(input)?;
        }
        Ok(())
    }

    fn steps(input: &mut &str) -> ModalResult<Steps> {
        eat_zero_sign(input)?;
        let x = dec_int.parse_next(input)?;
        ','.parse_next(input)?;
        eat_zero_sign(input)?;
        let y = dec_int.parse_next(input)?;
        Ok((x, y))
    }

    fn coord(input: &mut &str) -> ModalResult<Coord> {
        let x = dec_int.parse_next(input)?;
        ','.parse_next(input)?;
        let y = dec_int.parse_next(input)?;
        Ok((x, y))
    }

    fn node(input: &mut &str) -> ModalResult<Node> {
        let nodestr = alphanumeric1.parse_next(input)?;
        Ok(Node::from(nodestr).unwrap())
    }

    fn loc_abs(n0: Node) -> impl Fn(&mut &str) -> ModalResult<Loc> {
        move |input| {
            "at ".parse_next(input)?;
            let c = coord.parse_next(input)?;
            Ok(Loc::Abs(n0, c))
        }
    }

    fn loc_rel(n0: Node) -> impl Fn(&mut &str) -> ModalResult<Loc> {
        move |input| {
            let c1 = steps.parse_next(input)?;
            " from ".parse_next(input)?;
            let n1 = node.parse_next(input)?;
            Ok(Loc::Rel(n0, c1, n1))
        }
    }

    fn loc_between(n0: Node) -> impl Fn(&mut &str) -> ModalResult<Loc> {
        move |input| {
            "between ".parse_next(input)?;
            let n1 = node.parse_next(input)?;
            " and ".parse_next(input)?;
            let n2 = node.parse_next(input)?;
            Ok(Loc::Between(n1, n0, n2))
        }
    }

    fn loc(n: Node) -> impl Fn(&mut &str) -> ModalResult<Loc> {
        move |input| alt((loc_abs(n), loc_rel(n), loc_between(n))).parse_next(input)
    }

    fn line(input: &mut &str) -> ModalResult<(Node, Loc)> {
        let node = node.parse_next(input)?;
        " is ".parse_next(input)?;
        let loc = loc(node).parse_next(input)?;
        "\n".parse_next(input)?;
        Ok((node, loc))
    }

    pub fn all(input: &mut &str) -> ModalResult<Vec<(Node, Loc)>> {
        let mut lines = vec![line.parse_next(&mut *input)?];
        while !input.is_empty() {
            lines.push(line.parse_next(&mut *input)?);
        }
        Ok(lines)
    }

    pub fn parse(input: &str) -> Result<Vec<(Node, Loc)>> {
        aoc::parser_winnow::parse(input, all)
    }

    #[test]
    fn test() -> Result<()> {
        let input = parse(crate::EXAMPLE)?;
        assert_eq!(input.len(), 8);
        Ok(())
    }
}
