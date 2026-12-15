// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day07::*;

use std::collections::HashMap;

type Data = HashMap<Node, Loc>;

fn solve(data: &Data, target: &Node) -> Coord {
    let loc = data.get(target).unwrap();
    match loc {
        Loc::Abs(_, c) => *c,
        Loc::Rel(_, s, n) => {
            let l = solve(data, n);
            (l.0 + s.0, l.1 + s.1)
        }
        Loc::Between(n1, _, n2) => {
            let c1 = solve(data, n1);
            let c2 = solve(data, n2);
            ((c1.0 + c2.0) / 2, (c1.1 + c2.1) / 2)
        }
    }
}

fn process(input: &str) -> Result<String> {
    let input = parser::parse(input)?;
    let data = input.into_iter().collect::<Data>();
    let shovel = Node::from("SHOVEL").unwrap();
    let coord = solve(&data, &shovel);
    Ok(format!("{},{}", coord.0, coord.1))
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE)?, "10185,13797");
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
