// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day03::*;

fn squares(g: &Grid, tl: &Pos) -> usize {
    let limit = std::cmp::min(Pos::YMAX - tl.y(), Pos::XMAX - tl.x());
    (1..=limit)
        .filter(|i| {
            let tr = Pos::new_unwrap(tl.x() + i, tl.y());
            let bl = Pos::new_unwrap(tl.x(), tl.y() + i);
            let br = Pos::new_unwrap(tl.x() + i, tl.y() + i);
            g[tr] == Cell::Tree && g[bl] == Cell::Tree && g[br] == Cell::Tree
        })
        .count()
}

fn process(input: &str) -> Result<usize> {
    let input = parser::parse(input)?;
    Ok(input
        .iter_pos()
        .filter(|&(_, c)| c == &Cell::Tree)
        .map(|(p, _)| squares(&input, &p))
        .sum())
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE0)?, 1);
    assert_eq!(process(EXAMPLE1)?, 1);
    assert_eq!(process(EXAMPLE2)?, 2);
    assert_eq!(process(EXAMPLE3)?, 30);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
