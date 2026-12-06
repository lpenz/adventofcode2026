// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day06::*;

use std::collections::HashMap;

use std::cmp::Reverse;

use sqrid::PosT;

pub type Sqrid = sqrid::sqrid_create!(80, 80, false);
pub type Pos = sqrid::pos_create!(Sqrid);
pub type Grid = sqrid::grid_create!(Sqrid, N);
pub use sqrid::Dir;

pub fn edges_get(conns: &mut HashMap<N, Vec<N>>) -> HashMap<N, Vec<N>> {
    let edges = conns
        .extract_if(|_, right| right.len() < 4)
        .collect::<HashMap<_, _>>();
    for right in conns.values_mut() {
        right
            .extract_if(.., |n| edges.contains_key(n))
            .for_each(drop);
    }
    edges
}

fn purge(conns: &mut HashMap<N, Vec<N>>, id: N) {
    conns.iter_mut().for_each(|(_, v)| {
        v.retain(|&i| i != id);
    });
}

fn find(g: &Grid, id: N) -> Pos {
    Pos::iter().find(|p| g[p] == id).unwrap()
}

struct S {
    pub xmax: u16,
    pub ymax: u16,
    pub p1: (u16, u16),
    pub p2: (u16, u16),
    pub p3: (u16, u16),
    pub target: N,
}

impl S {
    fn check_fixed(&self, g: &Grid) -> bool {
        let test = [find(g, 1), find(g, 2), find(g, 3)];
        let fixed = [self.p1, self.p2, self.p3];
        for i in 0..test.len() {
            for j in i..test.len() {
                let txi = test[i].x() as i32;
                let fxi = fixed[i].x() as i32;
                let txj = test[j].x() as i32;
                let fxj = fixed[j].x() as i32;
                if txi - txj != fxi - fxj {
                    return false;
                }
                let tyi = test[i].y() as i32;
                let fyi = fixed[i].y() as i32;
                let tyj = test[j].y() as i32;
                let fyj = fixed[j].y() as i32;
                if tyi - tyj != fyi - fyj {
                    return false;
                }
            }
        }
        true
    }

    fn process(&self, input: &str) -> Result<String> {
        let input = parser::parse(input)?;
        let mut conns = connections_from(input);
        let mut g = Grid::default();
        let tl = conns.iter().find(|(_, r)| r.len() == 2).unwrap();
        g[Pos::TOP_LEFT] = *tl.0;
        // First line:
        for x in 0..=self.xmax {
            let pos = Pos::new_unwrap(x, 0);
            let id = g[pos];
            let mut neighs = conns.remove(&id).unwrap();
            purge(&mut conns, id);
            neighs.sort_by_key(|n| Reverse(conns[n].len()));
            assert!(neighs.len() <= 2);
            if let Ok(p_right) = Pos::new(x + 1, 0)
                && x < self.xmax
            {
                g[p_right] = neighs.pop().unwrap();
                purge(&mut conns, g[p_right]);
            }
            if let Ok(p_down) = Pos::new(x, 1)
                && let Some(v) = neighs.pop()
            {
                g[p_down] = v;
            }
            assert!(neighs.is_empty());
        }
        for x in 0..=self.xmax {
            let pos = Pos::new_unwrap(x, 1);
            purge(&mut conns, g[pos]);
        }
        for y in 1..=self.ymax - 1 {
            for x in 0..=self.xmax {
                let pos = Pos::new_unwrap(x, y);
                let id = g[pos];
                let mut neighs = conns.remove(&id).unwrap();
                purge(&mut conns, id);
                neighs.sort_by_key(|n| Reverse(conns[n].len()));
                let p_down = Pos::new_unwrap(x, y + 1);
                g[p_down] = neighs.pop().unwrap();
                purge(&mut conns, g[p_down]);
                assert!(neighs.is_empty());
            }
        }
        // Place fixed ids:
        'searching: while !self.check_fixed(&g) {
            for _ in 0..4 {
                g.rotate_cw();
                if self.check_fixed(&g) {
                    break 'searching;
                }
            }
            g.flip_h();
            for _ in 0..4 {
                g.rotate_cw();
                if self.check_fixed(&g) {
                    break 'searching;
                }
            }
            g.flip_h();
            g.flip_v();
            for _ in 0..4 {
                g.rotate_cw();
                if self.check_fixed(&g) {
                    break 'searching;
                }
            }
        }
        assert!(self.check_fixed(&g));
        let p1 = find(&g, 1);
        let ptarget = find(&g, self.target);
        let p1x = p1.x() as i32;
        let p1y = p1.y() as i32;
        let ptargetx = ptarget.x() as i32;
        let ptargety = ptarget.y() as i32;
        let x = self.p1.0 as i32 + ptargetx - p1x;
        let y = self.p1.1 as i32 + ptargety - p1y;
        Ok(format!("{:?}", (x, y)))
    }
}

#[test]
fn test() -> Result<()> {
    let s = S {
        xmax: 2,
        ymax: 2,
        p1: (11, 20),
        p2: (10, 22),
        p3: (12, 20),
        target: 7,
    };
    let result = s.process(EXAMPLE)?;
    assert_eq!(result, "(12, 22)");
    Ok(())
}

fn main() -> Result<()> {
    let s = S {
        xmax: 40,
        ymax: 40,
        p1: (47, 30),
        p2: (29, 59),
        p3: (56, 35),
        target: 2026,
    };
    do_main(|input| s.process(input))
}
