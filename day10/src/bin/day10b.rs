// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day10::*;

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;

use sqrid::PosT;

use rayon::prelude::*;

#[derive(PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Clone)]
struct Node(pub Vec<Pos>);

impl Node {
    pub fn maxdist(&self, other: &Node) -> usize {
        self.0
            .iter()
            .zip(other.0.iter())
            .map(|(r, s)| r.manhattan(s))
            .max()
            .unwrap()
    }

    pub fn go(&self, grid: &Grid, dir: Dir) -> Option<Node> {
        Some(Node(
            self.0
                .iter()
                .map(|n| {
                    (n + dir)
                        .ok()
                        .filter(|robot| grid[robot] != Cell::Crystal)
                        .unwrap_or(*n)
                })
                .collect::<Vec<_>>(),
        ))
    }
}

type Cost = HashMap<Node, usize>;

fn solve_optimal(grid: Grid) -> usize {
    let robots = Node(
        grid.iter_pos()
            .filter_map(|(p, c)| if c == &Cell::Robot { Some(p) } else { None })
            .collect::<Vec<_>>(),
    );
    let shelters = Node(
        grid.iter_pos()
            .filter_map(|(p, c)| if c == &Cell::Shelter { Some(p) } else { None })
            .collect::<Vec<_>>(),
    );
    let mut costs = Cost::new();
    costs.insert(robots.clone(), 0_usize);
    let mut frontier = BinaryHeap::default();
    frontier.push((
        Reverse(robots.maxdist(&shelters)),
        (robots.clone(), Dir::default()),
        0_usize,
    ));
    while let Some((Reverse(_), (robots, _), cost)) = frontier.pop() {
        if robots == shelters {
            break;
        }
        if cost != *costs.get(&robots).unwrap() {
            continue;
        }
        for dir in Dir::ALL4 {
            let newcost = cost + 1;
            if let Some(next_robots) = robots.go(&grid, dir)
                && newcost < *costs.get(&next_robots).unwrap_or(&usize::MAX)
            {
                costs.insert(next_robots.clone(), newcost);
                let priority = newcost + next_robots.maxdist(&shelters);
                frontier.push((Reverse(priority), (next_robots, -dir), newcost));
            }
        }
    }
    *costs.get(&shelters).unwrap()
}

fn process(input: &str) -> Result<usize> {
    let grids = parser::parse(input)?;
    Ok(grids.into_par_iter().map(solve_optimal).product())
}

#[test]
fn test1() -> Result<()> {
    let grids = parser::parse(EXAMPLE)?;
    assert_eq!(solve_optimal(grids[0]), 21);
    assert_eq!(solve_optimal(grids[1]), 16);
    assert_eq!(solve_optimal(grids[2]), 34);
    Ok(())
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE)?, 21 * 16 * 34);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
