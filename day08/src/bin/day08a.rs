// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day08::*;

fn process(input: &str) -> Result<String> {
    let (seed, start, length) = parser::parse(input)?;
    let mut pass = seed.to_string();
    let mut step = 1;
    while pass.len() < start + length {
        let suffix = pass[step - 1..2 * step - 1]
            .chars()
            .rev()
            .collect::<String>();
        pass.push_str(&suffix);
        step += 1;
    }
    Ok(pass[start - 1..start + length - 1].to_owned())
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE)?, "dceacbed");
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
