// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

pub const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

#[derive(enumchar::EnumChar, Debug, PartialEq, Eq, Clone, Copy, Default, Hash)]
pub enum Cell {
    #[default]
    #[char('#')]
    Crystal,
    #[char('.')]
    Empty,
    #[char('@')]
    Robot,
    #[char('S')]
    Shelter,
}

pub type Sqrid = sqrid::sqrid_create!(96, 48, false);
// pub type Sqrid = sqrid::sqrid_create!(24, 8, false);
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

    fn grid(input: &mut &str) -> ModalResult<Grid> {
        let vecvec = aoc::parser_winnow::grid(cell)(input)?;
        let mut g = Grid::default();
        g.extend_from_vecvec(vecvec)
            .map_err(|e| ErrMode::Backtrack(ContextError::from_external_error(&input, e)))?;
        Ok(g)
    }

    fn all(input: &mut &str) -> ModalResult<Vec<Grid>> {
        let mut grids = vec![grid.parse_next(&mut *input)?];
        while !input.is_empty() {
            let _ = newline.parse_next(input)?;
            grids.push(grid.parse_next(&mut *input)?);
        }
        Ok(grids)
    }

    pub fn parse(input: &str) -> Result<Vec<Grid>> {
        aoc::parser_winnow::parse(input, all)
    }

    #[test]
    fn test() -> Result<()> {
        let input = parse(crate::EXAMPLE)?;
        assert_eq!(input.len(), 3);
        Ok(())
    }
}
