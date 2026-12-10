// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day10::*;

use itertools::Itertools;
use rayon::prelude::*;

fn robot_to_shelter(grid: &Grid, robot: Pos, shelter: Pos) -> Option<usize> {
    let mv = |p: Pos, d| {
        (p + d).ok().filter(|n| {
            let c = grid[n];
            c == Cell::Empty || c == Cell::Shelter
        })
    };
    Sqrid::astar_path(mv, &robot, &shelter)
        .ok()
        .map(|path| path.len())
}

fn solve_optimal(grid: Grid) -> usize {
    let robots = grid
        .iter_pos()
        .filter_map(|(p, c)| if c == &Cell::Robot { Some(p) } else { None })
        .collect::<Vec<_>>();
    let shelters = grid
        .iter_pos()
        .filter_map(|(p, c)| if c == &Cell::Shelter { Some(p) } else { None })
        .collect::<Vec<_>>();
    shelters
        .iter()
        .permutations(shelters.len())
        .par_bridge()
        .filter_map(|shelters| {
            let mut sum = 0;
            for (s, r) in shelters.iter().zip(robots.iter()) {
                sum += robot_to_shelter(&grid, *r, **s)?;
            }
            Some(sum)
        })
        .find_any(|s| *s < usize::MAX)
        .unwrap()
}

fn process(input: &str) -> Result<usize> {
    let grids = parser::parse(input)?;
    Ok(grids.into_par_iter().map(solve_optimal).product())
}

#[test]
fn tes1() -> Result<()> {
    let grids = parser::parse(EXAMPLE)?;
    assert_eq!(solve_optimal(grids[0]), 28);
    assert_eq!(solve_optimal(grids[1]), 36);
    assert_eq!(solve_optimal(grids[2]), 48);
    Ok(())
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE)?, 48384);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
