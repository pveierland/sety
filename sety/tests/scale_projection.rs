use sety::{Error, Quantity, Rate, Rounding, Unit, convert, unit::*};

#[test]
fn casts_do_not_require_symbolic_division() {
    const fn widen<U: Unit>(x: Quantity<U, u16>) -> Quantity<U, usize> {
        x.cast()
    }

    const N: usize = widen(Quantity::<Byte, u16>::new(300)).raw();
    assert_eq!(N, 300);

    assert_eq!(
        Rate::<Byte, Second, i32>::new(-1).try_cast::<u64>(),
        Err(Error::Overflow)
    );
}

#[test]
fn rescale_combines_amount_and_reciprocal_basis_before_projection() {
    type Huge = Power<Factor<2>, 128>;
    type A = Product<Huge, Byte>;
    type B = Product<Huge, Second>;
    const X: Rate<Byte, Second, i8> = sety::unwrap(Rate::<A, B, i64>::new(-7).try_rescale());
    assert_eq!(X.raw(), -7);
    let neg_zero = Rate::<A, B, f64>::new(-0.0);
    let projected: Rate<Byte, Second, f64> = convert::approx(neg_zero);
    assert_eq!(projected.raw().to_bits(), (-0f64).to_bits());
    let one = Rate::<Bit, Second, i32>::new(1);
    assert_eq!(one.try_rescale::<Byte, Minute, u64>(), Err(Error::Inexact));

    assert_eq!(
        one.try_round_rescale::<Byte, Minute, u64>(Rounding::NearestEven)
            .unwrap()
            .raw(),
        8
    );

    assert_eq!(
        Rate::<Byte, Second, u8>::ONE
            .try_rescale::<Bit, Minute, u16>()
            .unwrap()
            .raw(),
        480
    );
}

#[test]
fn interval_projection_checks_exactness_and_pair_availability() {
    use sety::{CoreSpan, Frame, Position};
    struct File;

    impl Frame for File {
        type Base = Bit;
    }

    type H = CoreSpan<File, Bit, i64>;
    let s = sety::unwrap(H::try_new(Position::new(-8)..Position::new(1)));
    assert_eq!(s.try_to::<Byte, u8>(), Err(Error::Inexact));
    type Huge = Product<Byte, Power<Factor<2>, 128>>;
    assert_eq!(s.try_outer_to::<Huge, u8>(), Err(Error::ScaleTooWide));
    assert_eq!(s.try_inner_to::<Huge, u8>(), Err(Error::ScaleTooWide));
    let z = H::default();
    assert_eq!(z.try_inner_to::<Huge, u8>().unwrap().start().raw(), 0);
}

#[test]
fn duration_uses_one_outbound_proof_in_both_directions() {
    use core::time::Duration;

    fn roundtrip<U: SameDimension<Nano<Second>>>(q: Quantity<U, i64>) -> Quantity<U, i64> {
        let duration: Duration = q.try_into().unwrap();
        duration.try_into().unwrap()
    }

    assert_eq!(roundtrip(Quantity::<Minute, _>::new(7)).raw(), 7);
}

#[test]
fn unsigned_shrinking_scales_have_one_rounding_step() {
    use Rounding::*;

    const LAST: Quantity<One, u128> =
        Quantity::<Factor<2, 3>, u128>::MAX.total_round_to(NearestEven);

    assert_eq!(LAST.raw(), (u128::MAX / 3) * 2);

    // Both terms nearly fill a limb. The odd divisor makes all nearest
    // modes agree. The fractional part plus even the largest bias fits.
    type Near = sety::factor!(18446744073709551614, 18446744073709551615);

    let d = u64::MAX as u128;
    let n = d - 1;

    for x in [
        0,
        1,
        2,
        d / 2,
        d / 2 + 1,
        d - 1,
        d,
        d + 1,
        u128::MAX - 1,
        u128::MAX,
    ] {
        let q = Quantity::<Near, u128>::new(x);
        let whole = (x / d) * n;
        let part = (x % d) * n;

        for mode in [
            Floor,
            Ceil,
            TowardZero,
            AwayFromZero,
            NearestFloor,
            NearestCeil,
            NearestEven,
            NearestOdd,
            NearestTowardZero,
            NearestAwayFromZero,
        ] {
            let rounded = match mode {
                Ceil | AwayFromZero => part.div_ceil(d),
                TowardZero | Floor => part / d,
                _ => part / d + u128::from(part % d > d / 2),
            };

            let expected = Quantity::<One, u128>::new(whole + rounded);
            assert_eq!(q.try_round_to(mode), Ok(expected));
            assert_eq!(q.total_round_to(mode), expected);
        }
    }
}
