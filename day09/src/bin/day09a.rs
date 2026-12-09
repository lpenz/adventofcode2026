// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day09::*;

use std::collections::HashMap;
use std::collections::HashSet;

use sqrid::postrait::PosT;

pub type Possible = HashMap<Pos, HashSet<Cell>>;

pub fn check_keep(possible: &mut Possible, pos: Pos, dir: Dir, cells: &[Cell]) {
    if let Ok(p) = pos + dir {
        possible.get_mut(&p).unwrap().retain(|c| cells.contains(c));
    }
}

pub fn check_dele(possible: &mut Possible, pos: Pos, dir: Dir, cells: &[Cell]) {
    if let Ok(p) = pos + dir {
        possible.get_mut(&p).unwrap().retain(|c| !cells.contains(c))
    }
}

fn process(input: &str) -> Result<u64> {
    let grid0 = parser::parse(input)?;
    let mut possible = Pos::iter()
        .map(|pos| {
            let cell = grid0[&pos];
            (
                pos,
                if cell == Cell::Damaged {
                    HashSet::from(Cell::ALL)
                } else {
                    HashSet::from([cell])
                },
            )
        })
        .collect::<Possible>();
    for pos in Pos::iter() {
        if pos.x() == 0 {
            for c in Cell::LEFT {
                possible.get_mut(&pos).unwrap().remove(&c);
            }
        }
        if pos.x() == Pos::XMAX {
            for c in Cell::RIGHT {
                possible.get_mut(&pos).unwrap().remove(&c);
            }
        }
        if pos.y() == 0 {
            for c in Cell::UP {
                possible.get_mut(&pos).unwrap().remove(&c);
            }
        }
        if pos.y() == Pos::YMAX {
            for c in Cell::DOWN {
                possible.get_mut(&pos).unwrap().remove(&c);
            }
        }
    }
    let mut g = grid0;
    let mut changed = true;
    let mut done = HashSet::<Pos>::default();
    while changed {
        let g0 = g;
        for pos in Pos::iter() {
            if done.contains(&pos) {
                continue;
            }
            match g[pos] {
                Cell::Obstruction => {
                    check_dele(&mut possible, pos, Dir::N, &Cell::DOWN);
                    check_dele(&mut possible, pos, Dir::S, &Cell::UP);
                    check_dele(&mut possible, pos, Dir::E, &Cell::LEFT);
                    check_dele(&mut possible, pos, Dir::W, &Cell::RIGHT);
                    done.insert(pos);
                }
                Cell::UD => {
                    check_keep(&mut possible, pos, Dir::N, &Cell::DOWN);
                    check_keep(&mut possible, pos, Dir::S, &Cell::UP);
                    check_dele(&mut possible, pos, Dir::E, &Cell::LEFT);
                    check_dele(&mut possible, pos, Dir::W, &Cell::RIGHT);
                    done.insert(pos);
                }
                Cell::LR => {
                    check_dele(&mut possible, pos, Dir::N, &Cell::DOWN);
                    check_dele(&mut possible, pos, Dir::S, &Cell::UP);
                    check_keep(&mut possible, pos, Dir::E, &Cell::LEFT);
                    check_keep(&mut possible, pos, Dir::W, &Cell::RIGHT);
                    done.insert(pos);
                }
                Cell::DR => {
                    check_dele(&mut possible, pos, Dir::N, &Cell::DOWN);
                    check_keep(&mut possible, pos, Dir::S, &Cell::UP);
                    check_keep(&mut possible, pos, Dir::E, &Cell::LEFT);
                    check_dele(&mut possible, pos, Dir::W, &Cell::RIGHT);
                    done.insert(pos);
                }
                Cell::DL => {
                    check_dele(&mut possible, pos, Dir::N, &Cell::DOWN);
                    check_keep(&mut possible, pos, Dir::S, &Cell::UP);
                    check_dele(&mut possible, pos, Dir::E, &Cell::LEFT);
                    check_keep(&mut possible, pos, Dir::W, &Cell::RIGHT);
                    done.insert(pos);
                }
                Cell::UR => {
                    check_keep(&mut possible, pos, Dir::N, &Cell::DOWN);
                    check_dele(&mut possible, pos, Dir::S, &Cell::UP);
                    check_keep(&mut possible, pos, Dir::E, &Cell::LEFT);
                    check_dele(&mut possible, pos, Dir::W, &Cell::RIGHT);
                    done.insert(pos);
                }
                Cell::UL => {
                    check_keep(&mut possible, pos, Dir::N, &Cell::DOWN);
                    check_dele(&mut possible, pos, Dir::S, &Cell::UP);
                    check_dele(&mut possible, pos, Dir::E, &Cell::LEFT);
                    check_keep(&mut possible, pos, Dir::W, &Cell::RIGHT);
                    done.insert(pos);
                }
                Cell::Damaged => {}
            }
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
