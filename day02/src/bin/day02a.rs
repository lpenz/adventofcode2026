// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day02::*;

fn process(input: &str) -> Result<usize> {
    let input = parser::parse(input)?;
    Ok(input
        .into_iter()
        .fold(
            (0_usize, PATTERN.iter().cycle().peekable()),
            |(counter, mut it), color| {
                it.next();
                let mut c = 1;
                while let Some(current) = it.peek() {
                    if current == &&color {
                        return (counter + c, it);
                    }
                    c += 1;
                    it.next();
                }
                panic!("color {} not found", color);
            },
        )
        .0)
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE1)?, 16);
    assert_eq!(process(EXAMPLE2)?, 11);
    assert_eq!(process(EXAMPLE3)?, 30);
    assert_eq!(process(EXAMPLE4)?, 35);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
