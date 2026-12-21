// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day09::*;

use std::collections::HashMap;
use std::collections::HashSet;

use sqrid::postrait::PosT;

pub type Possible = HashMap<Pos, HashSet<Cell>>;

fn check_dir(
    grid: &Grid,
    pos: Pos,
    dir: Dir,
    mine: &[Cell],
    their: &[Cell],
    possible: &mut HashSet<Cell>,
) {
    if grid[pos] == Cell::Damaged
        && let Ok(p) = pos + dir
    {
        if their.contains(&grid[p]) {
            possible.retain(|c| mine.contains(c));
        } else if grid[p] != Cell::Damaged {
            possible.retain(|c| !mine.contains(c));
        }
    } else {
        possible.retain(|c| !mine.contains(c));
    }
}

fn possible_cells(grid: &Grid, pos: Pos) -> HashSet<Cell> {
    if grid[pos] != Cell::Damaged {
        return HashSet::from([grid[pos]]);
    }
    let mut possible = HashSet::from(Cell::ALL);
    check_dir(grid, pos, Dir::N, &Cell::UP, &Cell::DOWN, &mut possible);
    check_dir(grid, pos, Dir::E, &Cell::RIGHT, &Cell::LEFT, &mut possible);
    check_dir(grid, pos, Dir::S, &Cell::DOWN, &Cell::UP, &mut possible);
    check_dir(grid, pos, Dir::W, &Cell::LEFT, &Cell::RIGHT, &mut possible);
    possible
}

fn process(input: &str) -> Result<u64> {
    let grid0 = parser::parse(input)?;
    let mut possible = Pos::iter()
        .map(|pos| (pos, possible_cells(&grid0, pos)))
        .collect::<Possible>();
    let mut g = grid0;
    let mut changed = true;
    while changed {
        let g0 = g;
        for pos in Pos::iter() {
            let pcells = possible_cells(&g, pos);
            possible.insert(pos, pcells);
        }
        for pos in Pos::iter() {
            if g[pos] == Cell::Damaged && possible[&pos].len() == 1 {
                g[pos] = *possible[&pos].iter().next().unwrap();
            }
        }
        changed = g0 != g;
    }
    Ok(Pos::iter().map(|pos| g[pos].cost(&pos)).sum())
}

#[test]
fn test1() -> Result<()> {
    assert_eq!(process(EXAMPLE1)?, 290521);
    Ok(())
}

#[test]
fn test2() -> Result<()> {
    assert_eq!(process(EXAMPLE2)?, 1853455);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
