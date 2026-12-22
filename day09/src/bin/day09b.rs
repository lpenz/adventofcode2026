// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day09::*;

use std::collections::HashMap;
use std::collections::HashSet;

use sqrid::postrait::PosT;

pub fn next(grid: &Grid, pos: Pos, dir: Dir) -> Option<(Pos, Dir)> {
    let d = match (dir, grid[pos]) {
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
            return None;
        }
    };
    Some(((pos + d).ok()?, d))
}

fn get_required_pos(grid: &Grid, pos: Pos) -> HashSet<Dir> {
    assert_eq!(grid[pos], Cell::Damaged);
    Dir::ALL4
        .into_iter()
        .filter(|&dir| {
            if let Ok(pneigh) = pos + dir {
                if grid[pneigh] == Cell::Damaged {
                    false
                } else {
                    let allowed = grid[pneigh].dirs();
                    allowed.contains(&-dir)
                }
            } else {
                false
            }
        })
        .collect()
}

fn get_forbidden_pos(grid: &Grid, pos: Pos) -> HashSet<Dir> {
    assert_eq!(grid[pos], Cell::Damaged);
    Dir::ALL4
        .into_iter()
        .filter(|&dir| {
            if let Ok(pneigh) = pos + dir {
                if grid[pneigh] == Cell::Damaged {
                    false
                } else {
                    let allowed = grid[pneigh].dirs();
                    !allowed.contains(&-dir)
                }
            } else {
                true
            }
        })
        .collect()
}

fn get_possible_pos(grid: &Grid, pos: Pos) -> HashSet<Cell> {
    if grid[pos] != Cell::Damaged {
        return [grid[pos]].into_iter().collect();
    }
    let required = get_required_pos(grid, pos);
    let forbidden = get_forbidden_pos(grid, pos);
    Cell::ALL
        .into_iter()
        .filter(|cell| {
            let cell_dirs = cell.dirs();
            required.iter().all(|dir| cell_dirs.contains(dir))
                && !forbidden.iter().any(|dir| cell_dirs.contains(dir))
        })
        .collect()
}

fn get_possible_pos_dir(grid: &Grid, pos: Pos, dir0: Dir) -> HashSet<Cell> {
    if grid[pos] != Cell::Damaged {
        return [grid[pos]].into_iter().collect();
    }
    let required = get_required_pos(grid, pos);
    let forbidden = get_forbidden_pos(grid, pos);
    Cell::ALL
        .into_iter()
        .filter(|cell| {
            let cell_dirs = cell.dirs();
            required.iter().all(|dir| cell_dirs.contains(dir))
                && !forbidden.iter().any(|dir| cell_dirs.contains(dir))
                && cell_dirs.contains(&-dir0)
        })
        .collect()
}

fn cycle(grid: &Grid, pos0: Pos) -> Option<usize> {
    let mut dir = match grid[pos0] {
        Cell::UD => Dir::S,
        Cell::LR => Dir::W,
        Cell::DR => Dir::W,
        Cell::DL => Dir::E,
        Cell::UR => Dir::S,
        Cell::UL => Dir::S,
        _ => {
            return None;
        }
    };
    let mut visited = HashSet::new();
    let mut pos = pos0;
    loop {
        visited.insert(pos);
        if let Some((p, d)) = next(grid, pos, dir) {
            pos = p;
            dir = d;
        } else {
            return None;
        }
        if pos == pos0 {
            return Some(visited.len());
        }
    }
}

fn damaged(grid: &Grid) -> usize {
    grid.into_iter()
        .filter(|&cell| cell == &Cell::Damaged)
        .count()
}

pub type Possible = HashMap<Pos, HashSet<Cell>>;

#[derive(PartialEq, Eq, Debug, Clone)]
struct Processor {
    pub grid: Grid,
    pub possible: Possible,
    pub path_len: usize,
}

impl Processor {
    pub fn new(grid: Grid) -> Processor {
        let mut proc = Processor {
            grid,
            possible: Pos::iter()
                .map(|pos| (pos, Cell::ALL.into_iter().collect()))
                .collect(),
            path_len: grid.iter().filter(|c| **c != Cell::Obstruction).count(),
        };
        proc.update_possible();
        proc
    }

    pub fn check_pos(&self, pos: Pos) -> bool {
        if self.grid[pos] != Cell::Damaged {
            self.cycle(pos).is_none_or(|pl| pl == self.path_len)
        } else {
            !self.possible[&pos].is_empty()
        }
    }

    pub fn check(&self) -> bool {
        Pos::iter().all(|pos| self.check_pos(pos))
    }

    fn cycle(&self, pos: Pos) -> Option<usize> {
        cycle(&self.grid, pos)
    }

    fn update_possible_pos(&mut self, pos: Pos) {
        if self.grid[pos] != Cell::Damaged {
            self.possible.remove(&pos);
            return;
        }
        let possible = get_possible_pos(&self.grid, pos);
        let possible_pos = self
            .possible
            .entry(pos)
            .or_insert(Cell::ALL.into_iter().collect());
        possible_pos.retain(|cell| possible.contains(cell));
    }

    fn update_possible(&mut self) {
        for pos in Pos::iter() {
            self.update_possible_pos(pos);
        }
    }

    pub fn eval_forced_pos(&mut self, pos: Pos) -> bool {
        self.update_possible_pos(pos);
        if let Some(possible) = self.possible.get(&pos)
            && possible.len() == 1
        {
            self.grid[pos] = *possible.iter().next().unwrap();
            self.update_possible_pos(pos);
            true
        } else {
            false
        }
    }

    pub fn eval_forced(&mut self) -> bool {
        let mut changed = false;
        for pos in Pos::iter() {
            changed |= self.eval_forced_pos(pos);
        }
        changed
    }

    pub fn neighs(&self, pos: Pos) -> Vec<Pos> {
        Dir::ALL4
            .into_iter()
            .filter_map(move |dir| (pos + dir).ok())
            .collect()
    }

    pub fn try_place(&mut self, pos: Pos, cell: Cell) -> bool {
        self.grid[pos] = cell;
        self.update_possible_pos(pos);
        for neigh in self.neighs(pos) {
            self.update_possible_pos(neigh);
        }
        while self.eval_forced() {}
        self.check()
    }
}

fn dfs(grid: &mut Grid, mut pos: Pos, mut dir: Dir, final_path_len: usize) -> Option<Grid> {
    if damaged(grid) == 0 {
        return Some(*grid);
    }
    while grid[pos] != Cell::Damaged {
        if let Some((p, d)) = next(grid, pos, dir) {
            pos = p;
            dir = d;
        } else {
            return None;
        }
    }
    let possible = get_possible_pos_dir(grid, pos, dir);
    for &cell in &possible {
        grid[pos] = cell;
        if let Some(pl) = cycle(grid, pos) {
            if pl == final_path_len {
                return Some(*grid);
            } else {
                grid[pos] = Cell::Damaged;
                continue;
            }
        }
        let result = dfs(grid, pos, dir, final_path_len);
        if result.is_some() {
            return result;
        }
        grid[pos] = Cell::Damaged;
    }
    None
}

fn process(input: &str) -> Result<u64> {
    let grid0 = parser::parse(input)?;
    let mut processor = Processor::new(grid0);
    // Evaluate forced moves:
    while processor.eval_forced() {}
    // Heuristics loop, which is what makes this exercise feasible.
    // Going straight to DFS takes too long, because there are too
    // many damaged tiles, and the input always guaratees that this
    // heuristic works well.
    let mut changed = true;
    while changed {
        changed = false;
        for pos in Pos::iter() {
            let Some(possible) = processor.possible.get(&pos) else {
                continue;
            };
            let mut ok = HashMap::<Cell, Processor>::default();
            for &cell in possible {
                let mut proc = processor.clone();
                if proc.try_place(pos, cell) {
                    ok.insert(cell, proc);
                }
            }
            if ok.len() == 1
                && let Some((_, proc)) = ok.iter().next()
            {
                processor = proc.clone();
                changed = true;
                continue;
            }
        }
    }
    // We should have a few damaged cells that we can now DFS without
    // issues:
    let grid = dfs(
        &mut processor.grid.clone(),
        Pos::new_static::<0, 0>(),
        Dir::N,
        processor.path_len,
    )
    .unwrap();
    assert_eq!(damaged(&grid), 0);
    Ok(Pos::iter().map(|pos| grid[pos].cost(&pos)).sum())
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
