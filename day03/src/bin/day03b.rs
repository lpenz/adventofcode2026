// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day03::*;

fn squares(g: &Grid, tl: &Pos) -> usize {
    assert_eq!(g[tl], Cell::Tree);
    (1..=Pos::XMAX)
        .flat_map(|size| {
            (1..=size).filter(move |straight| {
                let xincr = straight;
                let yincr = size - straight;
                let Ok(tr) = Pos::new(tl.x() + xincr, tl.y() + yincr) else {
                    return false;
                };
                if yincr > tr.x() {
                    return false;
                }
                let Ok(br) = Pos::new(tr.x() - yincr, tr.y() + xincr) else {
                    return false;
                };
                if yincr > tl.x() {
                    return false;
                }
                let Ok(bl) = Pos::new(tl.x() - yincr, tl.y() + xincr) else {
                    return false;
                };
                g[tr] == Cell::Tree && g[bl] == Cell::Tree && g[br] == Cell::Tree
            })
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
    let example = ".#...
....#
.....
#....
...#.
";
    assert_eq!(process(example)?, 1);
    let example = "..#..
.....
#...#
.....
..#..
";
    assert_eq!(process(example)?, 1);
    let example = "#######
#######
#######
#######
#######
#######
#######
";
    assert_eq!(process(example)?, 196);
    assert_eq!(process(EXAMPLE1)?, 5);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
