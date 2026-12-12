// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

pub use aoc::*;

pub const EXAMPLE: &str = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

pub type RoomId = char;

#[derive(enumchar::EnumChar, Debug, PartialEq, Eq, Clone, Copy, Default, Hash)]
pub enum Cell {
    #[default]
    #[char('#')]
    Wall,
    #[char('.')]
    Empty,
}

pub type Sqrid = sqrid::sqrid_create!(96, 48, false);
// pub type Sqrid = sqrid::sqrid_create!(4, 4, false);
pub type Pos = sqrid::pos_create!(Sqrid);
pub type GridRec = sqrid::grid_create!(Sqrid, RoomId);
pub type GridMun = sqrid::grid_create!(Sqrid, Cell);
pub use sqrid::Dir;

pub struct Room {
    pub id: RoomId,
    pub gridrec: GridRec,
    pub gridmun: GridMun,
}

use std::fmt;

impl fmt::Display for Room {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Room \"{}\"", self.id)?;
        writeln!(f, "{}", self.gridmun)
    }
}

pub mod parser {
    use aoc::parser_winnow::*;

    use super::*;

    fn room_id(input: &mut &str) -> ModalResult<RoomId> {
        one_of(|c: char| c.is_ascii_alphanumeric()).parse_next(input)
    }

    fn room_line(input: &mut &str) -> ModalResult<RoomId> {
        "Room \"".parse_next(input)?;
        let id = room_id.parse_next(input)?;
        "\":\n".parse_next(input)?;
        Ok(id)
    }

    fn grid_rec(input: &mut &str) -> ModalResult<GridRec> {
        let vecvec = aoc::parser_winnow::grid(room_id)(input)?;
        let mut g = GridRec::default();
        g.extend_from_vecvec(vecvec)
            .map_err(|e| ErrMode::Backtrack(ContextError::from_external_error(&input, e)))?;
        Ok(g)
    }

    fn cell(input: &mut &str) -> ModalResult<Cell> {
        none_of(['\n'])
            .try_map(|c: char| Cell::try_from(c).map_err(char_err))
            .parse_next(input)
    }

    fn grid_mun(input: &mut &str) -> ModalResult<GridMun> {
        let vecvec = aoc::parser_winnow::grid(cell)(input)?;
        let mut g = GridMun::default();
        g.extend_from_vecvec(vecvec)
            .map_err(|e| ErrMode::Backtrack(ContextError::from_external_error(&input, e)))?;
        Ok(g)
    }

    pub fn room_full(input: &mut &str) -> ModalResult<Room> {
        let id = room_line(input)?;
        newline.parse_next(input)?;
        let gridrec = grid_rec(input)?;
        newline.parse_next(input)?;
        let gridmun = grid_mun(input)?;
        Ok(Room {
            id,
            gridrec,
            gridmun,
        })
    }

    fn all(input: &mut &str) -> ModalResult<Vec<Room>> {
        let mut rooms = vec![room_full.parse_next(&mut *input)?];
        while !input.is_empty() {
            newline.parse_next(input)?;
            newline.parse_next(input)?;
            rooms.push(room_full.parse_next(&mut *input)?);
        }
        Ok(rooms)
    }

    pub fn parse(input: &str) -> Result<Vec<Room>> {
        aoc::parser_winnow::parse(input, all)
    }

    #[test]
    fn test() -> Result<()> {
        let input = parse(crate::EXAMPLE)?;
        assert_eq!(input.len(), 4);
        Ok(())
    }
}
