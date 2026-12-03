// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

pub const EXAMPLE0: &str = ".#..#
.....
.....
.#..#
.....
";

pub const EXAMPLE1: &str = "#.###
.##.#
##.##
.#.#.
.##.#
";

pub const EXAMPLE2: &str = ".##..
.##.#
.....
#.##.
..##.
";

pub const EXAMPLE3: &str = "#####
#####
#####
#####
#####
";

#[derive(enumchar::EnumChar, Debug, PartialEq, Eq, Clone, Copy, Default)]
pub enum Cell {
    #[default]
    #[char('.')]
    Empty,
    #[char('#')]
    Tree,
}

pub type Sqrid = sqrid::sqrid_create!(140, 140, true);
// pub type Sqrid = sqrid::sqrid_create!(5, 5, true);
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
        assert_eq!(input.iter().filter(|&cell| cell == &Cell::Tree).count(), 16);
        Ok(())
    }
}
