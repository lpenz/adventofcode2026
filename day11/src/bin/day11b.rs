// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use day11::*;

use range_set_blaze::RangeSetBlaze;

type R = RangeSetBlaze<i64>;

fn op_eval_inv(op: &Op, ranges: &R) -> R {
    let mut result = R::new();
    for r in ranges.ranges() {
        let start = *r.start();
        let end = *r.end();
        match op {
            Op::Add(n) => {
                result |= R::from(start.saturating_sub(*n)..=end.saturating_sub(*n));
            }
            Op::Subfrom(n) => {
                result |= R::from(n.saturating_sub(end)..=n.saturating_sub(start));
            }
        }
    }
    result
}

fn expr_eval(expr: &Expr, mut ranges: R) -> R {
    let mut inv = op_eval_inv(&expr.op, &ranges);
    // we keep the part of inv that passes the cond
    // and we keep the part of ranges that doesn't
    let mut result = R::new();
    match expr.cond {
        Cond::None => inv,
        Cond::Lt(n) => {
            let _gte = inv.split_off(n);
            result |= inv;
            let gte = ranges.split_off(n);
            result |= gte;
            result
        }
        Cond::Gt(n) => {
            let gt = inv.split_off(n + 1);
            result |= gt;
            let _gt = ranges.split_off(n + 1);
            result |= ranges;
            result
        }
    }
}

fn process(input: &str) -> Result<u128> {
    let mut input = parser::parse(input)?;
    input.reverse();
    let mut ranges = R::from(2026..=2026);
    for expr in input {
        ranges = expr_eval(&expr, ranges);
    }
    Ok(ranges.len())
}

#[test]
fn test() -> Result<()> {
    assert_eq!(process(EXAMPLE)?, 40);
    Ok(())
}

fn main() -> Result<()> {
    do_main(process)
}
