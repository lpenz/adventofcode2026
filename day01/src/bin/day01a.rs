// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day01::*;

use std::cmp::Reverse;

fn process(input: &str) -> Result<u32> {
    let input = parser::parse(input)?;
    let mut counts = count_frequencies(input);
    counts.sort_by_key(|(_, b)| Reverse(*b));
    Ok(counts[0].0 * counts[1].0 * counts[2].0)
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE)?, 186276);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
