use core::{cmp::Ordering, time::Duration};

use sety::{
    Error, Frame, Position, Quantity, Rate,
    Rounding::{self, *},
    Span, numerator,
    unit::{Bit, Byte, Kibi, Nano, Second},
    unwrap,
};

type Bytes<T> = Quantity<Byte, T>;
struct Memory;

impl Frame for Memory {
    type Base = Bit;
}

type Address<T> = Position<Memory, Byte, T>;

const MODES: [Rounding; 10] = [
    Floor,
    Ceil,
    TowardZero,
    AwayFromZero,
    NearestEven,
    NearestOdd,
    NearestFloor,
    NearestCeil,
    NearestTowardZero,
    NearestAwayFromZero,
];

// Reference on small inputs, using the distances from the two adjacent grid
// points.
fn round(n: i32, d: i32, mode: Rounding) -> i32 {
    let (n, d) = if d < 0 { (-n, -d) } else { (n, d) };
    let lo = n.div_euclid(d);
    let hi = -(-n).div_euclid(d);

    match mode {
        Floor => lo,
        Ceil => hi,
        TowardZero => n / d,
        AwayFromZero => {
            if n < 0 {
                lo
            } else {
                hi
            }
        }
        _ if n - lo * d < hi * d - n => lo,
        _ if n - lo * d > hi * d - n => hi,
        NearestEven => {
            if lo % 2 == 0 {
                lo
            } else {
                hi
            }
        }
        NearestOdd => {
            if lo % 2 == 0 {
                hi
            } else {
                lo
            }
        }
        NearestFloor => lo,
        NearestCeil => hi,
        NearestTowardZero => n / d,
        NearestAwayFromZero => {
            if n < 0 {
                lo
            } else {
                hi
            }
        }
    }
}

#[test]
fn signed_byte_pairs() {
    for a in i8::MIN..=i8::MAX {
        let x = Bytes::new(a);

        for b in i8::MIN..=i8::MAX {
            let y = Bytes::new(b);
            assert_eq!(x.checked_add(y).map(Bytes::raw), a.checked_add(b));
            assert_eq!(x.checked_sub(y).map(Bytes::raw), a.checked_sub(b));
            assert_eq!(x.checked_mul(b).map(Bytes::raw), a.checked_mul(b));
            assert_eq!(x.checked_signed_diff(y).map(Bytes::raw), a.checked_sub(b));
            let p = Address::new(a);

            assert_eq!(
                p.checked_distance_from(Address::new(b)).map(Bytes::raw),
                u8::try_from(i16::from(a) - i16::from(b)).ok()
            );

            let (a, b) = (i32::from(a), i32::from(b));

            if b != 0 {
                assert_eq!(
                    x.checked_rem_floor(y).unwrap().raw() as i32,
                    a - b * round(a, b, Floor)
                );

                assert_eq!(x.checked_rem_toward_zero(y).unwrap().raw() as i32, a % b);
            }

            for mode in MODES {
                assert_eq!(x.midpoint(y, mode).raw() as i32, round(a + b, 2, mode));

                assert_eq!(
                    x.checked_count(y, mode),
                    if b == 0 {
                        None
                    } else {
                        i8::try_from(round(a, b, mode)).ok()
                    }
                );
            }
        }
    }
}

#[test]
fn mixed_sign_translation() {
    for a in u8::MIN..=u8::MAX {
        let x = Address::new(a);

        for b in i8::MIN..=i8::MAX {
            let y = Bytes::new(b);

            assert_eq!(
                x.checked_add_signed(y).map(Address::raw),
                a.checked_add_signed(b)
            );

            assert_eq!(x.saturating_sub_signed(y).raw(), a.saturating_sub_signed(b));

            assert_eq!(
                y.checked_sub_unsigned(Bytes::new(a)).map(Bytes::raw),
                b.checked_sub_unsigned(a)
            );

            assert_eq!(
                y.saturating_add_unsigned(Bytes::new(a)).raw(),
                b.saturating_add_unsigned(a)
            );

            assert_eq!(
                x.checked_signed_offset_from(Address::new(b as u8))
                    .map(Bytes::raw),
                i8::try_from(i16::from(a) - i16::from(b as u8)).ok()
            );
        }
    }
}

#[test]
fn exact_wide_products() {
    type Q = Bytes<u128>;
    const MAX: u128 = u128::MAX;
    const WHOLE: Option<Q> = Q::MAX.checked_scale(numerator(MAX).over(MAX), NearestOdd);
    assert_eq!(WHOLE, Some(Q::MAX));

    assert_eq!(
        Q::MAX.checked_scale(numerator(80).over(100), Floor),
        Some(Q::new(MAX / 5 * 4))
    );

    // (M - 1)^2 = M(M - 2) + 1. The ceiling carries into bit 128.
    let ratio = numerator(MAX - 1).over(MAX - 2);

    assert_eq!(Q::new(MAX - 1).checked_scale(ratio, Floor), Some(Q::MAX));
    assert_eq!(Q::new(MAX - 1).checked_scale(ratio, Ceil), None);
    assert_eq!(Q::MAX.midpoint(Q::MAX, Ceil), Q::MAX);
    assert_eq!(Bytes::<i128>::MIN.midpoint(Bytes::MAX, Floor).raw(), -1);

    assert_eq!(
        Bytes::<i128>::MIN.checked_rem_floor(Bytes::new(-1)),
        Some(Bytes::ZERO)
    );

    assert_eq!(Bytes::<i128>::MIN.checked_div(-1, Floor), None);
    assert_eq!(Bytes::<i128>::MIN.unsigned_abs().raw(), 1 << 127);
}

#[test]
fn alignment_and_prefix_overflow() {
    assert_eq!(
        Bytes::new(-6i8).checked_align(Bytes::new(4), NearestEven),
        Some(Bytes::new(-8))
    );

    assert_eq!(
        Bytes::new(6i8).checked_align(Bytes::new(4), NearestOdd),
        Some(Bytes::new(4))
    );

    assert_eq!(Bytes::new(127i8).checked_align(Bytes::new(2), Ceil), None);
    assert!(Bytes::<i8>::ZERO.is_multiple_of(Bytes::ZERO));

    assert_eq!(
        Bytes::<i8>::checked_sum([Bytes::MAX, Bytes::ONE, Bytes::new(-1)]),
        None
    );

    let mut x = Bytes::<u8>::MAX;
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| x += Bytes::ONE)).is_err());
    assert_eq!(x, Bytes::MAX);
}

#[test]
fn rate_inverse_and_mixed_width() {
    type Throughput = Rate<Byte, Second, i128>;

    assert_eq!(
        Throughput::ZERO.checked_apply(Quantity::new(u128::MAX)),
        Some(Bytes::ZERO)
    );

    assert_eq!(
        Throughput::new(-1).saturating_apply(Quantity::new(u128::MAX)),
        Bytes::MIN
    );

    assert_eq!(
        Throughput::new(-4).checked_inverse_split::<i8>(Bytes::new(7)),
        Some((Quantity::new(-2), Bytes::new(-1)))
    );

    assert_eq!(
        Throughput::ZERO.try_inverse_to::<Second, u8>(Bytes::ZERO),
        Err(Error::ZeroDivisor)
    );

    assert_eq!(
        Throughput::new(2).try_inverse_to::<Second, u8>(Bytes::new(-1)),
        Err(Error::Inexact)
    );

    const NANOS: Quantity<Nano<Second>, u32> = unwrap(Throughput::MAX.try_inverse_to(Bytes::MAX));
    assert_eq!(NANOS.raw(), 1_000_000_000);

    assert_eq!(
        Throughput::new(3)
            .try_round_inverse_to::<Nano<Second>, u32>(Bytes::new(2), NearestEven)
            .unwrap()
            .raw(),
        666_666_667
    );

    assert_eq!(
        Throughput::MAX
            .try_round_inverse_to::<sety::unit::Minute, u8>(Bytes::MAX, Ceil)
            .unwrap()
            .raw(),
        1
    );
}

#[sety::unit(of = Second, factor(1,1024))]
struct Tick;

#[test]
fn duration_boundaries() {
    const NS: Duration = unwrap(Quantity::<Tick, i8>::ONE.try_round_to_duration(NearestEven));
    assert_eq!(NS, Duration::from_nanos(976562));

    assert_eq!(
        Quantity::<Tick, i8>::ONE.try_to_duration(),
        Err(Error::Inexact)
    );

    assert_eq!(
        Quantity::<Nano<Second>, u128>::try_from_duration(Duration::MAX)
            .unwrap()
            .try_to_duration(),
        Ok(Duration::MAX)
    );

    assert_eq!(
        Quantity::<Nano<Second>, u128>::new(Duration::MAX.as_nanos() + 1).try_to_duration(),
        Err(Error::Overflow)
    );
}

#[test]
fn float_quantization_and_order() {
    const MID: Bytes<f64> = Bytes::new(f64::MAX).float_midpoint(Bytes::new(f64::MAX));
    assert_eq!(MID.raw(), f64::MAX);

    assert_eq!(
        Bytes::new(f64::from_bits(1)).try_round::<u8>(Ceil),
        Ok(Bytes::ONE)
    );

    assert_eq!(
        Bytes::new(f64::NAN).try_round::<i8>(Floor),
        Err(Error::NonFinite)
    );

    assert_eq!(
        Bytes::new(-0.5f32).try_round::<u8>(NearestEven),
        Ok(Bytes::ZERO)
    );

    assert_eq!(
        Bytes::new(-0.5f32).try_round::<u8>(NearestOdd),
        Err(Error::Overflow)
    );

    assert_eq!(
        Bytes::new(u64::MAX as f64).try_round::<u64>(Floor),
        Err(Error::Overflow)
    );

    assert_eq!(
        Bytes::new(i128::MIN as f64).try_round::<i128>(Floor),
        Ok(Bytes::MIN)
    );

    assert_eq!(Bytes::new(-0f32).total_cmp(Bytes::ZERO), Ordering::Less);

    assert_eq!(
        Rate::<Byte, Second, f32>::ONE
            .approx_to::<Kibi<Byte>, Second>()
            .raw(),
        1.0 / 1024.0
    );
}

#[test]
fn decorated_formats() {
    assert_eq!(format!("{:+#010x}", Bytes::new(31u8)), "+0x0001f B");

    assert_eq!(
        format!("{:·^7}", Quantity::<sety::unit::Micro<Second>, u8>::ONE),
        "·1 µs··"
    );

    assert_eq!(
        format!("{:+09.2}", Rate::<Byte, Second, f32>::ONE),
        "+1.00 B/s"
    );

    assert_eq!(
        format!(
            "{:012}",
            Span::try_new(Address::new(1)..Address::new(10)).unwrap()
        ),
        "     [1, 10)"
    );

    assert_eq!(format!("{:.512}", Bytes::new(1f32)).len(), 516);
}

#[sety::unit(of = Second, factor(1, 0xffff_ffff_ffff_ffff))]
struct Short;

#[sety::unit(of = Second, factor(0xffff_ffff_ffff_ffff))]
struct Long;

#[test]
fn extreme_unit_factors() {
    const FACTOR: u128 = (u64::MAX as u128) * (u64::MAX as u128);
    const TIME: Duration = unwrap(Quantity::<Short, u128>::new(FACTOR).try_to_duration());
    assert_eq!(TIME, Duration::from_secs(u64::MAX));

    // The largest projected two-endpoint change rounds to 2^128.
    const RATE: Rate<Second, Long, f64> = Rate::<Long, Second, f64>::ONE.approx_to();

    assert_eq!(RATE.raw(), f64::from_bits((1023 + 128) << 52));
    assert_eq!(RATE.approx_to::<Long, Second>().raw(), 1.0);
    let one = Bytes::new(1u128);
    let tiny = Rate::<Byte, Short, u128>::MAX;
    assert_eq!(tiny.try_inverse_to::<Long, u8>(one), Err(Error::Inexact));

    assert_eq!(
        tiny.try_round_inverse_to::<Long, u8>(one, Ceil),
        Ok(Quantity::ONE)
    );

    let huge = Rate::<Byte, Long, u128>::MAX;

    assert_eq!(
        huge.try_inverse_to::<Short, u128>(Bytes::MAX)
            .unwrap()
            .raw(),
        FACTOR
    );
}

#[test]
fn unsigned_byte_pairs() {
    for a in u8::MIN..=u8::MAX {
        let x = Bytes::new(a);

        for b in u8::MIN..=u8::MAX {
            let y = Bytes::new(b);
            assert_eq!(x.checked_sub(y).map(Bytes::raw), a.checked_sub(b));
            assert_eq!(x.checked_add(y).map(Bytes::raw), a.checked_add(b));
            assert_eq!(x.checked_mul(b).map(Bytes::raw), a.checked_mul(b));
            assert_eq!(x.abs_diff(y).raw(), a.abs_diff(b));
            assert_eq!(x.checked_rem_floor(y).map(Bytes::raw), a.checked_rem(b));

            for mode in MODES {
                let expected = if b == 0 {
                    None
                } else {
                    let index = round(i32::from(a), i32::from(b), mode);
                    u8::try_from(index * i32::from(b)).ok()
                };

                assert_eq!(x.checked_align(y, mode).map(Bytes::raw), expected);
            }
        }
    }
}
