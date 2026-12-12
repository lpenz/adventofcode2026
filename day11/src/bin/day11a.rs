// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day11::*;

fn process(input: &str) -> Result<i64> {
    let input = parser::parse(input)?;
    let mut value = 2026;
    for expr in &input {
        value = expr.eval(value);
    }
    Ok(value)
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE)?, 3545);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
