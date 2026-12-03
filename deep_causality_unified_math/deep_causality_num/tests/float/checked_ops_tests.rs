/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2023 - 2026. The DeepCausality Authors and Contributors. All Rights Reserved.
 */

use deep_causality_num::{BFloat16, Float, Float106};

fn check<T: Float + core::fmt::Debug>() {
    let one = T::one();
    assert_eq!(one.checked_add(one), Some(one + one));
    assert_eq!(T::max_value().checked_add(T::max_value()), None);
    assert_eq!(T::min_value().checked_add(T::min_value()), None);
    assert_eq!(T::infinity().checked_add(one), None);
    assert_eq!(one.checked_add(T::nan()), None);

    let two = one + one;
    let zero = T::zero();
    let max = T::max_value();

    assert_eq!(two.checked_sub(one), Some(one));
    assert_eq!(T::min_value().checked_sub(max), None);

    assert_eq!(two.checked_mul(two), Some(two + two));
    assert_eq!(max.checked_mul(two), None);

    assert_eq!(two.checked_div(two), Some(one));
    assert_eq!(one.checked_div(zero), None);
    assert_eq!(zero.checked_div(zero), None);
    assert_eq!(one.checked_div(T::infinity()), Some(zero));

    assert_eq!((two + one).checked_rem(two), Some(one));
    assert_eq!(one.checked_rem(zero), None);
}

#[test]
fn checked_ops_f32() {
    check::<f32>();
    assert_eq!(1.0_f32.checked_rem(f32::INFINITY), Some(1.0));
}

#[test]
fn checked_ops_f64() {
    check::<f64>();
    assert_eq!(1.0_f64.checked_rem(f64::INFINITY), Some(1.0));
}

#[test]
fn checked_ops_float_106() {
    check::<Float106>();
    // `Float106` computes `a - b * n`, and `inf * 0` is NaN.
    let one = Float106::from(1.0);
    assert_eq!(Float::checked_rem(one, Float::infinity()), None);
}

#[test]
fn checked_ops_bfloat16() {
    check::<BFloat16>();
    let one = BFloat16::from(1.0_f32);
    assert_eq!(Float::checked_rem(one, Float::infinity()), Some(one));
}
