// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

use std::collections::HashSet;

pub const EXAMPLE1: &str = "...#..
......
F...F.
L..7..
......
...#..
";

pub const EXAMPLE2: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

#[derive(enumchar::EnumChar, Debug, PartialEq, Eq, Clone, Copy, Default, Hash)]
pub enum Cell {
    #[default]
    #[char('#')]
    Obstruction,
    #[char('.')]
    Damaged,
    #[char('|')]
    UD,
    #[char('-')]
    LR,
    #[char('F')]
    DR,
    #[char('7')]
    DL,
    #[char('L')]
    UR,
    #[char('J')]
    UL,
}

impl Cell {
    pub const ALL: [Cell; 6] = [Cell::UD, Cell::LR, Cell::DR, Cell::DL, Cell::UR, Cell::UL];
    pub const UP: [Cell; 3] = [Cell::UD, Cell::UR, Cell::UL];
    pub const DOWN: [Cell; 3] = [Cell::UD, Cell::DR, Cell::DL];
    pub const LEFT: [Cell; 3] = [Cell::LR, Cell::DL, Cell::UL];
    pub const RIGHT: [Cell; 3] = [Cell::LR, Cell::DR, Cell::UR];

    pub fn from_dirs(dirs: &HashSet<Dir>) -> Cell {
        Cell::ALL
            .into_iter()
            .find(|cell| cell.dirs() == *dirs)
            .unwrap()
    }

    pub fn dirs(&self) -> HashSet<Dir> {
        match self {
            Cell::UD => [Dir::N, Dir::S].into(),
            Cell::LR => [Dir::E, Dir::W].into(),
            Cell::DR => [Dir::E, Dir::S].into(),
            Cell::DL => [Dir::S, Dir::W].into(),
            Cell::UR => [Dir::N, Dir::E].into(),
            Cell::UL => [Dir::N, Dir::W].into(),
            _ => Default::default(),
        }
    }

    pub fn costbase(&self) -> u64 {
        match self {
            Cell::Obstruction => 0,
            Cell::Damaged => 0,
            Cell::UD => 2,
            Cell::LR => 3,
            Cell::DR => 5,
            Cell::DL => 7,
            Cell::UR => 11,
            Cell::UL => 13,
        }
    }

    pub fn cost(&self, pos: &Pos) -> u64 {
        self.costbase() * (1 + 1000 * (pos.x() as u64) + pos.y() as u64)
    }
}

pub type Sqrid = sqrid::sqrid_create!(140, 140, true);
// pub type Sqrid = sqrid::sqrid_create!(10, 10, true);
pub type Pos = sqrid::pos_create!(Sqrid);
pub type Grid = sqrid::grid_create!(Sqrid, Cell);
pub use sqrid::Dir;

pub mod parser {
    use aoc::parser_winnow::*;

    use super::*;

    fn cell(input: &mut &str) -> ModalResult<Cell> {
        none_of(['\n'])
            .try_map(|c: char| Cell::try_from(c).map_err(char_err))
            .parse_next(input)
    }

    pub fn parse(input: &str) -> Result<Grid> {
        let vecvec = aoc::parser_winnow::parse(input, grid(cell))?;
        let mut g = Grid::default();
        g.extend_from_vecvec(vecvec)?;
        Ok(g)
    }

    #[test]
    fn test() -> Result<()> {
        let input = parse(crate::EXAMPLE1)?;
        assert_eq!(
            input.iter().filter(|&cell| cell == &Cell::Damaged).count(),
            30
        );
        let input = parse(crate::EXAMPLE2)?;
        assert_eq!(
            input.iter().filter(|&cell| cell == &Cell::Damaged).count(),
            77
        );
        Ok(())
    }
}
