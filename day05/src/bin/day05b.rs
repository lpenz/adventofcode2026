// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day05::*;

use std::collections::HashSet;

type K = (Microwave, Button);

fn process(input: &str) -> Result<T> {
    let buttons = parser::parse(input)?;
    let mut front = buttons
        .iter()
        .map(|b| (Microwave::default(), *b))
        .collect::<Vec<_>>();
    let mut numbers = HashSet::<u64>::default();
    let mut visited = HashSet::<K>::default();
    while let Some((mut mw, button)) = front.pop() {
        if visited.contains(&(mw, button)) {
            continue;
        }
        visited.insert((mw, button));
        if mw.press(&button).is_ok() {
            numbers.insert(mw.v);
            for b in &buttons {
                front.push((mw, *b));
            }
        }
    }
    Ok(numbers.into_iter().sum())
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE)?, 35332647);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
