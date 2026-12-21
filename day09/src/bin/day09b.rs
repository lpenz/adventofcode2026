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

fn check(g: &Grid) -> bool {
    let mut pos = Pos::FIRST;
    let mut dir = Dir::N;
    let mut visited = HashSet::new();
    loop {
        visited.insert(pos);
        dir = match (dir, g[pos]) {
            (Dir::N, Cell::UD) => Dir::N,
            (Dir::S, Cell::UD) => Dir::S,
            (Dir::E, Cell::LR) => Dir::E,
            (Dir::W, Cell::LR) => Dir::W,
            (Dir::N, Cell::DR) => Dir::E,
            (Dir::W, Cell::DR) => Dir::S,
            (Dir::N, Cell::DL) => Dir::W,
            (Dir::E, Cell::DL) => Dir::S,
            (Dir::S, Cell::UR) => Dir::E,
            (Dir::W, Cell::UR) => Dir::N,
            (Dir::S, Cell::UL) => Dir::W,
            (Dir::E, Cell::UL) => Dir::N,
            _ => {
                return false;
            }
        };
        if let Ok(p) = pos + dir {
            pos = p;
        } else {
            return false;
        }
        if pos == Pos::FIRST {
            return visited.len() == g.iter().filter(|c| **c != Cell::Obstruction).count();
        }
    }
}

fn solve(grid: &Grid, mut pos: Pos) -> Option<Grid> {
    while grid[pos] != Cell::Damaged {
        if let Some(p) = pos.next() {
            pos = p;
        } else {
            return check(grid).then_some(*grid);
        }
    }
    let possible = possible_cells(grid, pos);
    for &cell in &possible {
        let mut g = *grid;
        g[pos] = cell;
        let result = solve(&g, pos);
        if result.is_some() {
            return result;
        }
    }
    None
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
    // Obligatory moves made, solve the rest
    // eprintln!("{}", g);
    let g = solve(&g, Pos::FIRST).unwrap();
    Ok(Pos::iter().map(|pos| g[pos].cost(&pos)).sum())
}

#[test]
fn test1() -> Result<()> {
    assert_eq!(process(EXAMPLE1)?, 662985);
    Ok(())
}

#[test]
fn test2() -> Result<()> {
    assert_eq!(process(EXAMPLE2)?, 2663193);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
