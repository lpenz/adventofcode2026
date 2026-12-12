// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day12::*;

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;

use itertools::Itertools;

type RoomMap = HashMap<RoomId, Room>;

type RoomCost = HashMap<RoomId, HashMap<(Dir, Dir), u64>>;

fn room_dict(input: &str) -> Result<RoomMap> {
    Ok(parser::parse(input)?
        .into_iter()
        .map(|r| (r.id, r))
        .collect::<HashMap<_, _>>())
}

fn dir2pos(size: u16, dir: Dir) -> Pos {
    match dir {
        Dir::N => Pos::new_unwrap(size / 2, 0),
        Dir::E => Pos::new_unwrap(size - 1, size / 2),
        Dir::S => Pos::new_unwrap(size / 2, size - 1),
        Dir::W => Pos::new_unwrap(0, size / 2),
        _ => unreachable!(),
    }
}

fn mund_go(size: u16, room: &Room) -> impl Fn(Pos, Dir) -> Option<Pos> {
    move |pos, dir| {
        (pos + dir).ok().and_then(|p| {
            (p.x() < size && p.y() < size && room.gridmun[p] == Cell::Empty).then_some(p)
        })
    }
}

fn room_mund_cost_calc(size: u16, rooms: &RoomMap) -> RoomCost {
    rooms
        .iter()
        .filter_map(|(roomid, room)| {
            let roomcost = Dir::ALL4
                .into_iter()
                .permutations(2)
                .filter_map(|v| {
                    let dsrc = v[0];
                    let ddst = v[1];
                    let psrc = dir2pos(size, dsrc);
                    let pdst = dir2pos(size, ddst);
                    if let Ok(path) = Sqrid::astar_path(mund_go(size, room), &psrc, &pdst) {
                        Some(((-dsrc, ddst), 1 + path.len() as u64))
                    } else {
                        None
                    }
                })
                .collect::<HashMap<(Dir, Dir), u64>>();
            if !roomcost.is_empty() {
                Some((*roomid, roomcost))
            } else {
                None
            }
        })
        .collect()
}

fn room_rec_cost_calc(
    size: u16,
    rooms: &RoomMap,
    roomcosts: &RoomCost,
    roomid: RoomId,
    dsrc0: Dir,
    ddst0: Dir,
) -> Option<u64> {
    let room = rooms.get(&roomid)?;
    let psrc0 = dir2pos(size, dsrc0);
    let pdst0 = dir2pos(size, ddst0);
    let mut costs = HashMap::<(Pos, Dir), u64>::new();
    let initial = (psrc0, -dsrc0);
    costs.insert(initial, 0);
    let mut frontier = BinaryHeap::default();
    frontier.push((Reverse(0), initial, 0));
    while let Some((Reverse(_), (pos, dsrc), cost)) = frontier.pop() {
        if cost != *costs.get(&(pos, dsrc)).unwrap() {
            continue;
        }
        let curr_roomid = room.gridrec[pos];
        let Some(curr_roomcosts) = roomcosts.get(&curr_roomid) else {
            continue;
        };
        for ddst in Dir::ALL4 {
            let Some(incrcost) = curr_roomcosts.get(&(dsrc, ddst)) else {
                continue;
            };
            if pos == pdst0 && ddst == ddst0 {
                return Some(cost + incrcost);
            }
            let Ok(new_pos) = pos + ddst else {
                continue;
            };
            if new_pos.x() >= size || new_pos.y() >= size {
                continue;
            }
            let newcost = cost + incrcost;
            if newcost < *costs.get(&(new_pos, ddst)).unwrap_or(&u64::MAX) {
                let node = (new_pos, ddst);
                costs.insert(node, newcost);
                let priority = newcost + (size as u64 - new_pos.x() as u64 - 1);
                frontier.push((Reverse(priority), node, newcost));
            }
        }
    }
    None
}

fn room_rec_cost_calc_all(size: u16, rooms: &RoomMap, roomcosts: &RoomCost) -> RoomCost {
    rooms
        .keys()
        .map(|roomid| {
            let new_roomcost: HashMap<(Dir, Dir), u64> = Dir::ALL4
                .into_iter()
                .permutations(2)
                .filter_map(|v| {
                    let dsrc0 = v[0];
                    let ddst0 = v[1];
                    let cost = room_rec_cost_calc(size, rooms, roomcosts, *roomid, dsrc0, ddst0);
                    cost.map(|cost| ((-dsrc0, ddst0), cost))
                })
                .collect::<HashMap<(Dir, Dir), u64>>();
            (*roomid, new_roomcost)
        })
        .collect()
}

fn process(rec: usize, size: u16, input: &str) -> Result<u64> {
    let rooms = room_dict(input)?;
    let rooms_mund_cost = room_mund_cost_calc(size, &rooms);
    let mut rooms_rec_cost = room_rec_cost_calc_all(size, &rooms, &rooms_mund_cost);
    for _ in 0..(rec - 1) {
        rooms_rec_cost = room_rec_cost_calc_all(size, &rooms, &rooms_rec_cost);
    }
    Ok(*rooms_rec_cost
        .get(&'T')
        .unwrap()
        .get(&(Dir::E, Dir::E))
        .unwrap()
        - 1)
}

fn main() -> Result<()> {
    do_main(|input| process(9, 19, input))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_rec_calc_tcap() -> Result<()> {
        let rooms = room_dict(EXAMPLE)?;
        let rooms_mund_cost = room_mund_cost_calc(5, &rooms);
        let costopt = room_rec_cost_calc(5, &rooms, &rooms_mund_cost, 'T', Dir::W, Dir::E);
        assert_eq!(costopt, Some(41));
        Ok(())
    }

    #[test]
    fn test_rec_calc_2() -> Result<()> {
        let rooms = room_dict(EXAMPLE)?;
        let rooms_mund_cost = room_mund_cost_calc(5, &rooms);
        let costopt = room_rec_cost_calc(5, &rooms, &rooms_mund_cost, '2', Dir::W, Dir::N);
        assert_eq!(costopt, Some(25));
        Ok(())
    }

    #[test]
    fn test1() -> Result<()> {
        assert_eq!(process(1, 5, EXAMPLE)?, 40);
        Ok(())
    }

    #[test]
    fn test2() -> Result<()> {
        assert_eq!(process(9, 5, EXAMPLE)?, 19472200);
        Ok(())
    }
}
