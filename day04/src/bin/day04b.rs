// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day04::*;

fn process(input: &str) -> Result<usize> {
    let input = parser::parse(input)?;
    let barcode = input.into_iter().flatten().collect::<Vec<_>>();
    Ok(process_barcode(barcode))
}

#[test]
fn test() -> Result<()> {
    let example = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";
    assert_eq!(process(example)?, 16);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
