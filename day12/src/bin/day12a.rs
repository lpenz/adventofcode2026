// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day12::*;

use std::collections::HashMap;

pub fn get(
    rooms: &HashMap<RoomId, Room>,
    wh: &(u64, u64),
    lvl: u32,
    roomid: RoomId,
    xy: (u64, u64),
) -> Cell {
    if lvl == 0 {
        let p: Pos = ((xy.0 % wh.0) as u16, (xy.1 % wh.1) as u16)
            .try_into()
            .unwrap();
        rooms[&roomid].gridmun[p]
    } else {
        let xybase = (wh.0.pow(lvl), wh.1.pow(lvl));
        let xyroom = ((xy.0 / xybase.0) as u16, (xy.1 / xybase.1) as u16);
        let roomp: Pos = xyroom.try_into().unwrap();
        let nextroom = rooms[&roomid].gridrec[roomp];
        let nextp = (xy.0 % xybase.0, xy.1 % xybase.1);
        get(rooms, wh, lvl - 1, nextroom, nextp)
    }
}

fn room_dict(input: &str) -> Result<HashMap<RoomId, Room>> {
    Ok(parser::parse(input)?
        .into_iter()
        .map(|r| (r.id, r))
        .collect::<HashMap<_, _>>())
}

fn process(input: &str) -> Result<usize> {
    let rooms = room_dict(input)?;
    Ok(rooms.len())
}

#[cfg(test)]
mod test {
    // use sqrid::PosT;

    use super::*;

    const WH: (u64, u64) = (5, 5);

    fn gridof<F>(rooms: &HashMap<RoomId, Room>, lvl: u32, f: F) -> GridMun
    where
        F: Fn((u64, u64)) -> (u64, u64),
    {
        let mut g = GridMun::default();
        g.extend((0_u64..WH.0).flat_map(|x| {
            (0_u64..WH.1).map(move |y| (x, y)).map(|(x, y)| {
                let p1: Pos = (x as u16, y as u16).try_into().unwrap();
                let p2 = f((x, y));
                (p1, get(&rooms, &WH, lvl, 'T', p2))
            })
        }));
        g
    }

    #[test]
    fn test_get_0() -> Result<()> {
        let input = parser::parse(EXAMPLE)?;
        let rooms = input
            .into_iter()
            .map(|r| (r.id, r))
            .collect::<HashMap<_, _>>();
        let g = gridof(&rooms, 0, |v| v);
        assert_eq!(g, rooms.get(&'T').unwrap().gridmun);
        Ok(())
    }

    #[test]
    fn test_get_1() -> Result<()> {
        let input = parser::parse(EXAMPLE)?;
        let rooms = input
            .into_iter()
            .map(|r| (r.id, r))
            .collect::<HashMap<_, _>>();
        let g = gridof(&rooms, 1, |v| v);
        assert_eq!(g, rooms.get(&'9').unwrap().gridmun);
        let g = gridof(&rooms, 1, |v| (v.0 + 20, v.1 + 20));
        assert_eq!(g, rooms.get(&'t').unwrap().gridmun);
        Ok(())
    }

    #[test]
    fn test_get_2() -> Result<()> {
        let input = parser::parse(EXAMPLE)?;
        let rooms = input
            .into_iter()
            .map(|r| (r.id, r))
            .collect::<HashMap<_, _>>();
        let g = gridof(&rooms, 2, |v| v);
        assert_eq!(g, rooms.get(&'9').unwrap().gridmun);
        let g = gridof(&rooms, 2, |v| (v.0 + 120, v.1 + 120));
        assert_eq!(g, rooms.get(&'9').unwrap().gridmun);
        Ok(())
    }

    #[test]
    fn test() -> Result<()> {
        assert_eq!(process(EXAMPLE)?, 4);
        Ok(())
    }
}

fn main() -> Result<()> {
    do_main(process)
}
