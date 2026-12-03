/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2023 - 2026. The DeepCausality Authors and Contributors. All Rights Reserved.
 */

use deep_causality_num_rational::Rational;

type Narrow = Rational<i8>;
type Wide = Rational<i64>;

/// Components at and around the edges of `i8`, plus small values.
const PARTS: [i8; 17] = [
    -128, -127, -126, -65, -64, -12, -3, -2, -1, 1, 2, 3, 12, 64, 65, 126, 127,
];

fn values() -> Vec<Narrow> {
    let mut out = vec![Narrow::new(0, 1)];
    for n in PARTS {
        for d in PARTS {
            out.extend(Narrow::try_new(n, d));
        }
    }
    out
}

fn widen(r: Narrow) -> Wide {
    Wide::new(i64::from(*r.numer()), i64::from(*r.denom()))
}

/// Every `Some` must equal the exact result computed in a type too wide to overflow.
fn assert_exact(
    narrow: fn(Narrow, Narrow) -> Option<Narrow>,
    exact: fn(Wide, Wide) -> Wide,
    skip_zero_rhs: bool,
) {
    for a in values() {
        for b in values() {
            if skip_zero_rhs && *b.numer() == 0 {
                assert_eq!(narrow(a, b), None);
                continue;
            }
            if let Some(r) = narrow(a, b) {
                assert_eq!(widen(r), exact(widen(a), widen(b)), "{a:?}, {b:?}");
            }
        }
    }
}

#[test]
fn checked_add_is_exact_or_none() {
    assert_exact(Narrow::checked_add, |a, b| a + b, false);
}

#[test]
fn checked_sub_is_exact_or_none() {
    assert_exact(Narrow::checked_sub, |a, b| a - b, false);
}

#[test]
fn checked_mul_is_exact_or_none() {
    assert_exact(Narrow::checked_mul, |a, b| a * b, false);
}

#[test]
fn checked_div_is_exact_or_none() {
    assert_exact(Narrow::checked_div, |a, b| a / b, true);
}

#[test]
fn checked_mul_and_div_are_none_only_when_unrepresentable() {
    let fits = |r: Wide| {
        let n = i8::try_from(*r.numer()).ok()?;
        let d = i8::try_from(*r.denom()).ok()?;
        Narrow::try_new(n, d)
    };
    for a in values() {
        for b in values() {
            assert_eq!(a.checked_mul(b), fits(widen(a) * widen(b)));
            if *b.numer() != 0 {
                assert_eq!(a.checked_div(b), fits(widen(a) / widen(b)));
            }
        }
    }
}

#[test]
fn checked_add_and_sub_reach_the_edges() {
    let max = Narrow::from_integer(127);
    let one = Narrow::from_integer(1);
    let half_max = Narrow::new(127, 2);

    assert_eq!(half_max.checked_add(half_max), Some(max));
    assert_eq!(max.checked_add(one), None);
    assert_eq!((-max).checked_sub(one), None);
    assert_eq!(max.checked_sub(max), Some(Narrow::from_integer(0)));
}
