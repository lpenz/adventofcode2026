// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day02::*;

use std::collections::HashMap;

fn process(input: &str) -> Result<usize> {
    let input = parser::parse(input)?;
    let mut colors = input.into_iter().fold(HashMap::new(), |mut colors, c| {
        *colors.entry(c).or_insert_with(|| 0) += 1;
        colors
    });
    let mut dist = 0_usize;
    let mut current = Color::R;
    while !colors.is_empty() {
        let mut target = current;
        let mut d = 6;
        loop {
            if colors.contains_key(&target) {
                *colors.get_mut(&target).unwrap() -= 1;
                if colors[&target] == 0 {
                    colors.remove(&target);
                }
                current = target;
                break;
            }
            target = target.prev();
            d -= 1;
        }
        dist += d;
    }
    Ok(dist)
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process("rybryb\n")?, 32);
    assert_eq!(process("vrvbvg\n")?, 33);
    assert_eq!(process("groovyyoyo\n")?, 55);
    assert_eq!(process("roygbvroygbvroygbv\n")?, 103);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
