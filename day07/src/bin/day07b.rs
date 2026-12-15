// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day07::*;

use std::collections::HashSet;

use std::ops::Add;

use z3::Solver;

fn get_nodes(data: &[(Node, Loc)], target: &Node) -> HashSet<Node> {
    let mut changed = true;
    let mut nodes = HashSet::<Node>::default();
    nodes.insert(*target);
    while changed {
        let old = nodes.len();
        for (_, loc) in data {
            match loc {
                Loc::Abs(_, _) => {}
                Loc::Rel(n0, _, n1) => {
                    if [n0, n1].into_iter().any(|n| nodes.contains(n)) {
                        for n in [n0, n1] {
                            nodes.insert(*n);
                        }
                    }
                }
                Loc::Between(n0, n1, n2) => {
                    if [n0, n1, n2].into_iter().any(|n| nodes.contains(n)) {
                        for n in [n0, n1, n2] {
                            nodes.insert(*n);
                        }
                    }
                }
            }
        }
        changed = old != nodes.len();
    }
    nodes
}

fn process(target: &str, input: &str) -> Result<String> {
    let target = Node::from(target).unwrap();
    let data = parser::parse(input)?;
    let nodes = get_nodes(&data, &target);
    let solver = Solver::new();
    for (_, loc) in data {
        match loc {
            Loc::Abs(n0, c) => {
                if !nodes.contains(&n0) {
                    continue;
                }
                let n0x = &z3::ast::Real::new_const(format!("{}.x", n0.as_str()));
                let n0y = &z3::ast::Real::new_const(format!("{}.y", n0.as_str()));
                let x = &z3::ast::Real::from_rational(c.0, 1);
                let y = &z3::ast::Real::from_rational(c.1, 1);
                solver.assert(n0x.eq(x));
                solver.assert(n0y.eq(y));
            }
            Loc::Rel(n0, step, n1) => {
                if !nodes.contains(&n0) && !nodes.contains(&n1) {
                    continue;
                }
                let n0x = &z3::ast::Real::new_const(format!("{}.x", n0.as_str()));
                let n0y = &z3::ast::Real::new_const(format!("{}.y", n0.as_str()));
                let n1x = &z3::ast::Real::new_const(format!("{}.x", n1.as_str()));
                let n1y = &z3::ast::Real::new_const(format!("{}.y", n1.as_str()));
                let stepx = &z3::ast::Real::from_rational(step.0, 1);
                let stepy = &z3::ast::Real::from_rational(step.1, 1);
                solver.assert(n0x.eq(n1x.add(stepx)));
                solver.assert(n0y.eq(n1y.add(stepy)));
            }
            Loc::Between(n0, n1, n2) => {
                if !nodes.contains(&n0) && !nodes.contains(&n1) && !nodes.contains(&n2) {
                    continue;
                }
                let n0x = &z3::ast::Real::new_const(format!("{}.x", n0.as_str()));
                let n0y = &z3::ast::Real::new_const(format!("{}.y", n0.as_str()));
                let n1x = &z3::ast::Real::new_const(format!("{}.x", n1.as_str()));
                let n1y = &z3::ast::Real::new_const(format!("{}.y", n1.as_str()));
                let n2x = &z3::ast::Real::new_const(format!("{}.x", n2.as_str()));
                let n2y = &z3::ast::Real::new_const(format!("{}.y", n2.as_str()));
                solver.assert(n1x.add(n1x).eq(n0x.add(n2x)));
                solver.assert(n1y.add(n1y).eq(n0y.add(n2y)));
            }
        }
    }
    assert_eq!(solver.check(), z3::SatResult::Sat, "not solvable!");
    let model = solver.get_model().unwrap();
    let tx = &z3::ast::Real::new_const(format!("{}.x", target));
    let ty = &z3::ast::Real::new_const(format!("{}.y", target));
    let x = model.eval(tx, true).unwrap();
    let y = model.eval(ty, true).unwrap();
    solver.assert(tx.ne(&x));
    solver.assert(ty.ne(&y));
    assert_ne!(
        solver.check(),
        z3::SatResult::Sat,
        "solution is not unique!"
    );
    let x = x.as_rational().unwrap();
    let y = y.as_rational().unwrap();
    assert_eq!(x.1, 1);
    assert_eq!(y.1, 1);
    Ok(format!("{:?},{:?}", x.0, y.0))
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process("SHOVEL", EXAMPLE)?, "10185,13797");
    Ok(())
}

#[test]
fn test2() -> Result<()> {
    let another = "X is between A and B
Y is between C and D
A is +10,+10 from C
B is -10,-10 from D
Y is at 100,100
";
    assert_eq!(process("X", another)?, "100,100");
    Ok(())
}

#[test]
fn test3() -> Result<()> {
    let another = "A is at 0,0
D is at 2,0
A is between B and C
D is between B and E
C is between D and E
";
    assert_eq!(process("C", another)?, "6,0");
    assert_eq!(process("D", another)?, "2,0");
    assert_eq!(process("E", another)?, "10,0");
    Ok(())
}

#[test]
fn test4() -> Result<()> {
    let another = "A is at 0,0
A is between B and F
C is +1,+1 from B
D is between C and E
E is +1,+1 from F
";
    assert_eq!(process("D", another)?, "1,1");
    Ok(())
}

fn main() -> Result<()> {
    do_main(|i| process("X", i))
}
