// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day07::*;

use std::collections::HashMap;

pub fn solve(
    input: &Vec<(Node, Loc)>,
    target: &Node,
    stack: &mut Vec<Node>,
    solved: &mut HashMap<Node, Coord>,
) -> Option<Coord> {
    if let Some(c) = solved.get(target) {
        return Some(*c);
    }
    if stack.contains(target) {
        return None;
    }
    stack.push(*target);
    for (n0, l0) in input {
        match l0 {
            Loc::Abs(c0) => {
                if n0 == target {
                    stack.pop();
                    solved.insert(*n0, *c0);
                    return Some(*c0);
                }
            }
            Loc::Rel(n1, s1) => {
                if n0 == target
                    && let Some(c1) = solve(input, n1, stack, solved)
                {
                    let c0 = (c1.0 + s1.0, c1.1 + s1.1);
                    stack.pop();
                    solved.insert(*n0, c0);
                    return Some(c0);
                } else if n1 == target
                    && let Some(c0) = solve(input, n0, stack, solved)
                {
                    let c1 = (c0.0 - s1.0, c0.1 - s1.1);
                    stack.pop();
                    solved.insert(*n1, c1);
                    return Some(c1);
                }
            }
            Loc::Between(n1, n2) => {
                if n0 == target
                    && let Some(c1) = solve(input, n1, stack, solved)
                    && let Some(c2) = solve(input, n2, stack, solved)
                {
                    let c0 = ((c1.0 + c2.0) / 2, (c1.1 + c2.1) / 2);
                    stack.pop();
                    solved.insert(*n0, c0);
                    return Some(c0);
                } else if n2 == target
                    && let Some(c0) = solve(input, n0, stack, solved)
                    && let Some(c1) = solve(input, n1, stack, solved)
                {
                    let c2 = (2 * (c0.0 - c1.0 / 2), 2 * (c0.1 - c1.1 / 2));
                    stack.pop();
                    solved.insert(*n2, c2);
                    return Some(c2);
                } else if target == n1
                    && let Some(c0) = solve(input, n0, stack, solved)
                    && let Some(c2) = solve(input, n2, stack, solved)
                {
                    let c1 = (2 * c0.0 - c2.0, 2 * c0.1 - c2.1);
                    stack.pop();
                    solved.insert(*n1, c1);
                    return Some(c1);
                }
            }
        }
    }
    None
}

fn process(input: &str) -> Result<String> {
    let input = parser::parse(input)?;
    let target = Node::from("X").unwrap();
    let mut stack = vec![];
    let mut solved = HashMap::<Node, Coord>::default();
    let coord = solve(&input, &target, &mut stack, &mut solved).unwrap();
    Ok(format!("{},{}", coord.0, coord.1))
}

fn main() -> Result<()> {
    do_main(process)
}

#[cfg(test)]
mod test {
    use super::*;

    fn do_test(txt: &str, target: &str) -> Coord {
        let input = parser::parse(txt).unwrap();
        let mut stack = vec![];
        let mut solved = HashMap::<Node, Coord>::default();
        let target = Node::from(target).unwrap();
        solve(&input, &target, &mut stack, &mut solved).unwrap()
    }

    #[test]
    fn test1_rel() {
        let txt = "A1 is at 10606,13707
B1 is +17,-161 from A1
";
        assert_eq!(do_test(txt, "B1"), (10623, 13546));
    }

    #[test]
    fn test2_rel() {
        let txt = "B2 is at 10623,13546
B2 is +17,-161 from A2
";
        assert_eq!(do_test(txt, "A2"), (10606, 13707));
    }

    #[test]
    fn test3_between() {
        let txt = "A3 is at 10,10
C3 is at 12,12
B3 is between A3 and C3
";
        assert_eq!(do_test(txt, "B3"), (11, 11));
    }

    #[test]
    fn test4_between() {
        let txt = "B4 is at 11,11
C4 is at 12,12
B4 is between A4 and C4
";
        assert_eq!(do_test(txt, "A4"), (10, 10));
    }

    #[test]
    fn test5_between() {
        let txt = "A5 is at 10,10
B5 is at 11,11
B5 is between A5 and C5
";
        assert_eq!(do_test(txt, "C5"), (12, 12));
    }
}
