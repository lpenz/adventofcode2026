// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day08::*;

fn tri2numbase(t: N) -> N {
    (t * t - t) / 2
}

fn num2tri(n: N) -> N {
    let num_f = n as f64;
    let tri_f = 0.5 + (0.25 + 2.0 * num_f).sqrt();
    tri_f.floor() as N
}

#[test]
fn numtri_test() {
    let mut v = vec![];
    for i in 1..=9 {
        for _ in 0..i {
            v.push(i);
        }
    }
    for i in 0..44 {
        let tri = num2tri(i);
        assert_eq!(tri, v[i]);
        assert!(tri2numbase(tri) <= i);
    }
}

fn source(seed: &str, n: N) -> N {
    let n = n - seed.len();
    let tri = num2tri(n);
    let tribase = tri2numbase(tri);
    let offset = n - tribase;
    (tri - 1) * 2 - offset
}

fn get_letter(seed: &str, n0: N) -> char {
    let mut n = n0;
    while n >= seed.len() {
        n = source(seed, n);
    }
    seed.chars().nth(n).unwrap()
}

fn process(input: &str) -> Result<String> {
    let (seed, mut start, length) = parser::parse(input)?;
    start += 100000000000000;
    let pass = (start..start + length)
        .map(|i| get_letter(&seed, i - 1))
        .collect::<String>();
    Ok(pass)
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE)?, "edebcaac");
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
