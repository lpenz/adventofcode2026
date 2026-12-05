// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day05::*;

use std::collections::HashSet;

fn apply(mw0: &Microwave, buttons: &[Button], depth: usize, numbers: &mut HashSet<T>) {
    if depth == 0 {
        return;
    }
    for b in buttons {
        let mut mw = *mw0;
        if mw.press(b).is_err() {
            continue;
        }
        numbers.insert(mw.v);
        apply(&mw, buttons, depth - 1, numbers);
    }
}

fn process(input: &str) -> Result<T> {
    let buttons = parser::parse(input)?;
    let mw = Microwave::default();
    let mut numbers = HashSet::<T>::default();
    apply(&mw, &buttons, 3, &mut numbers);
    Ok(numbers.into_iter().sum())
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE)?, 4268);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
