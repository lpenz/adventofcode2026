// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day06::*;

use std::collections::HashMap;
use std::collections::HashSet;

fn process(input: &str) -> Result<N> {
    let input = parser::parse(input)?;
    let mut conns = HashMap::<N, Vec<N>>::default();
    for mut c in input {
        for r in &c.right {
            let e = conns.entry(*r).or_default();
            e.push(c.left);
        }
        let e = conns.entry(c.left).or_default();
        e.append(&mut c.right);
    }
    while conns.len() > 1 {
        let remove = conns
            .extract_if(|_, right| right.len() < 4)
            .map(|(left, _)| left)
            .collect::<HashSet<_>>();
        for right in conns.values_mut() {
            right.extract_if(.., |n| remove.contains(n)).for_each(drop);
        }
    }
    Ok(*conns.keys().next().unwrap())
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE)?, 6);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
