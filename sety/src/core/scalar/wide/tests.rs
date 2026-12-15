use super::{Sign, Wide, inverse, quantize, scaled};
use crate::{Error, Rounding::*};

// Process one bit at a time as an independent oracle for digit division.
// Before each step r < d, so the next remainder is at most 2d - 1.
fn check_division(n: Wide, d: u128) {
    let mut q = [0u128; 2];
    let mut r = 0u128;

    for i in (0..2).rev() {
        for bit in (0..128).rev() {
            let carry = r >> 127;
            r = (r << 1) | ((n.0[i] >> bit) & 1);

            if carry != 0 || r >= d {
                r = r.wrapping_sub(d);
                q[i] |= 1 << bit;
            }
        }
    }

    let result = n.div(Wide::new(d));
    assert_eq!(result.quotient.0, q, "dividend {:?}, divisor {d}", n.0);
    assert_eq!(result.remainder.0, Wide::new(r).0);
}

#[test]
fn quotient_digits_and_normalization() {
    let base = 1u128 << 64;

    for d in [
        1,
        2,
        3,
        base - 1,
        base,
        base + 1,
        2 * base - 1,
        (1 << 127) - 1,
        1 << 127,
        (1 << 127) + base - 1,
        u128::MAX,
    ] {
        for n in [
            Wide([0, 1]),
            Wide([u128::MAX; 2]),
            Wide([u128::MAX, d - 1]),
            Wide([0, d]),
        ] {
            check_division(n, d);
        }
    }

    // Exercise every normalization shift with varying high and low digits.
    let mut state = 0x7557_d139_4ca7_f00d_2838_617a_56ae_91b5u128;

    let mut word = || {
        state ^= state << 23;
        state ^= state >> 17;
        state ^= state << 26;
        state
    };

    for shift in 0..128 {
        for _ in 0..16 {
            check_division(Wide([word(), word()]), (word() | 1 << 127) >> shift);
        }
    }
}

#[test]
fn full_product_and_carry() {
    let max = u128::MAX;
    let square = Wide::product(max, max);
    assert_eq!(square.0, [1, max - 1]);
    let exact = square.div(Wide::new(max));
    assert_eq!(exact.quotient.0, [max, 0]);
    assert_eq!(exact.remainder.0, [0, 0]);
    let next = Wide::new(max).add(Wide::ONE);
    assert_eq!(next.0, [0, 1]);
    assert_eq!(next.sub(Wide::ONE).0, [max, 0]);
    assert_eq!(next.shr(128).0, Wide::ONE.0);
    check_division(square, max - 4);
    check_division(square, 1 << 93);
    check_division(square, (1 << 63) - 1);
}

#[test]
fn fractional_carry_and_error_precedence() {
    let m = u128::MAX;
    let d = Wide::new(m - 2);
    let n = Wide::product(m - 1, m - 1);
    let q = n.div(d).round(d, Sign::Positive, Some(Ceil)).unwrap();
    assert_eq!(q.0, Wide::ONE.shl(128).0);

    assert_eq!(
        scaled::<_, u8>(m - 1, m - 1, m - 2, None).value,
        Err(Error::Inexact)
    );

    let start = scaled::<_, u8>(-(i128::MAX), m, 7, Some(Ceil));
    assert_eq!(start.value, Err(Error::Overflow));

    assert_eq!(
        start.remainder,
        (7 - ((i128::MAX as u128 % 7) * (m % 7)) % 7) % 7
    );

    assert_eq!(inverse::<_, u8>(m, 0, m, m, None), Err(Error::ZeroDivisor));
    assert_eq!(inverse::<_, u8>(m, 2, m, m, None), Err(Error::Inexact));

    assert_eq!(
        inverse::<_, u128>(m, 2, m, m, Some(NearestEven)),
        Ok(1 << 127)
    );

    assert_eq!(
        inverse::<_, u128>(m, 2, m, m, Some(NearestOdd)),
        Ok((1 << 127) - 1)
    );
}

#[test]
fn quantization_boundaries() {
    let half = 0.5f64;
    assert_eq!(quantize::<i8>(half.next_down(), NearestOdd), Ok(0));
    assert_eq!(quantize::<i8>(half.next_up(), NearestEven), Ok(1));
    assert_eq!(quantize::<i8>(-half, NearestFloor), Ok(-1));
    assert_eq!(quantize::<i8>(-half, NearestCeil), Ok(0));
    let integer = 1u64 << 52;

    assert_eq!(
        quantize::<u64>((integer as f64).next_down(), NearestEven),
        Ok(integer)
    );

    assert_eq!(
        quantize::<u64>((integer as f64).next_down(), NearestOdd),
        Ok(integer - 1)
    );

    assert_eq!(
        quantize::<u128>(u128::MAX as f64, Floor),
        Err(Error::Overflow)
    );

    assert_eq!(quantize::<i128>(i128::MIN as f64, Floor), Ok(i128::MIN));
}

#[test]
fn ceil_and_floor_remainder_share_the_exact_division() {
    for n in -256i16..=256 {
        for divisor in [1i32, 2, 3, 5, 16, 255, 259] {
            let product = i32::from(n) * 13;
            let result = scaled::<_, i8>(n, 13, divisor as u128, Some(Ceil));
            assert_eq!(result.remainder, product.rem_euclid(divisor) as u128);
            let ceil = -(-product).div_euclid(divisor);

            assert_eq!(
                result.value,
                i8::try_from(ceil).map_err(|_| Error::Overflow)
            );
        }
    }
}

#[test]
fn inverse_splits_preserve_minimum_and_remainder_sign() {
    assert_eq!(
        super::inverse_split::<i128, u128>(i128::MIN, -1),
        Some((1 << 127, 0))
    );

    for amount in i8::MIN..=i8::MAX {
        for rate in i8::MIN..=i8::MAX {
            let result = super::inverse_split::<i8, i16>(amount, rate);

            if rate == 0 {
                assert!(result.is_none());
                continue;
            }

            let (q, r) = result.unwrap();
            assert_eq!(i16::from(amount), q * i16::from(rate) + i16::from(r));
            assert!(r == 0 || r.signum() == rate.signum());
            assert!(r.unsigned_abs() < rate.unsigned_abs());
        }
    }
}

// Independent bitwise reference for two-limb divisors. Before each
// subtraction the partial dividend is at most twice the divisor minus one.
#[test]
fn wide_divisors_and_residual_correction() {
    let mut state = 0xa53f_cbf4_0112_a189_087d_6143_c0a7_a6d1u128;

    let mut word = || {
        state ^= state << 23;
        state ^= state >> 17;
        state ^= state << 26;
        state
    };

    for shift in 0..128 {
        for _ in 0..48 {
            let n = Wide([word(), word()]);
            let d = Wide([word(), (word() | 1 << 127) >> shift]);
            let mut expected = Wide::ZERO;
            let mut rem = Wide::ZERO;

            for bit in (0..256).rev() {
                rem = rem.shl(1);
                rem.0[0] |= n.0[bit / 128] >> (bit % 128) & 1;

                if rem.cmp(d) != core::cmp::Ordering::Less {
                    rem = rem.sub(d);
                    expected.0[bit / 128] |= 1 << (bit % 128);
                }
            }

            let result = n.div(d);
            assert_eq!(result.quotient.0, expected.0);
            assert_eq!(result.remainder.0, rem.0);
        }
    }
}

#[test]
fn full_width_small_ratios() {
    // Compute a 256-bit product first. This stays independent of the
    // divide-first decomposition used by the single-count fast path.
    for x in [
        0,
        1,
        2,
        u128::MAX / 2,
        u128::MAX / 2 + 1,
        u128::MAX - 1,
        u128::MAX,
    ] {
        for (m, l) in [
            (2, 3),
            (3, 2),
            (7, 11),
            (11, 7),
            (3, 10),
            (u64::MAX as u128 - 1, u64::MAX as u128),
            (u64::MAX as u128, 1 << 63),
            (1 << 64, 1 << 64),
        ] {
            let product = Wide::product(x, m);
            let divisor = Wide::new(l);

            for mode in [
                None,
                Some(Floor),
                Some(Ceil),
                Some(TowardZero),
                Some(AwayFromZero),
                Some(NearestEven),
                Some(NearestOdd),
                Some(NearestFloor),
                Some(NearestCeil),
                Some(NearestTowardZero),
                Some(NearestAwayFromZero),
            ] {
                for sign in [Sign::Negative, Sign::Positive] {
                    let expected = super::wide_ratio::<u128>(product, divisor, sign, mode);

                    let result = if matches!(sign, Sign::Negative) {
                        // Reach a negative product with the full unsigned
                        // input.
                        super::scaled_product(x, -1i8, m, l, mode)
                    } else if let (Ok(m), Ok(l)) = (u64::try_from(m), u64::try_from(l)) {
                        super::small_ratio(x, m, l, mode).value
                    } else {
                        scaled::<_, u128>(x, m, l, mode).value
                    };

                    assert_eq!(result, expected, "{x} x {m} / {l} {mode:?}");
                }
            }
        }
    }
}
