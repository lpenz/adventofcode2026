// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day04::*;

fn process(input: &str) -> Result<usize> {
    let input = parser::parse(input)?;
    Ok(input.into_iter().map(process_barcode).sum())
}

// #[test]
// fn test() -> Result<()> {
//     assert_eq!(process(EXAMPLE)?, 16);
//     Ok(())
// }

fn main() -> Result<()> {
    do_main(process)
}
