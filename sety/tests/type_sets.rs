use sety::{Float, Int, ReprFor, Scalar, SignedInt, SignedScalar, UnsignedInt};

sety::type_set!(pub Wire = [u64, u32]);
sety::type_set!(pub Swapped = [u32, u64]);
sety::type_set!(pub Readings = [f32, u64, u32]);
sety::type_set!(pub Delta = [i32, i64]);
sety::type_set!(pub Paired = [u64, u32, i32, i64]);
sety::type_set!(pub Unsigned = [usize, u64, u32, u16, u128, u8]);
sety::type_set!(pub Signed = [i128, i64, i32, i16, isize, i8]);
sety::type_set!(pub Ints = [usize, u64, u32, u16, u128, u8, i128, i64, i32, i16, isize, i8]);
sety::type_set!(pub Floats = [f64, f32]);
sety::type_set!(pub SignedNumbers = [i128, i64, i32, i16, isize, i8, f32, f64]);
sety::type_set!(pub All = [usize, u64, u32, u16, u128, u8, i128, i64, i32, i16, isize, i8, f32, f64]);

#[test]
fn order_does_not_affect_identity_and_membership_is_monotone() {
    fn same(x: Wire) -> Swapped {
        x
    }

    fn readings<T: ReprFor<Readings>>(x: T) -> T {
        x
    }

    fn paired<T: ReprFor<Paired>>(x: T) -> T {
        x
    }

    fn wire<T: ReprFor<Wire>>(x: T) -> T {
        readings(paired(x))
    }

    fn signed<T: ReprFor<Delta>>(x: T) -> T {
        paired(x)
    }

    fn project<T: ReprFor<Wire> + Int>() {
        let _ = signed(T::Signed::ZERO);
        let _ = wire(T::Unsigned::ZERO);
    }

    fn both<T: ReprFor<Paired> + Int>() {
        let _ = paired(T::Signed::ZERO);
        let _ = paired(T::Unsigned::ZERO);
    }

    let _ = same;
    project::<u64>();
    both::<i32>();
    assert_eq!(wire(12u32), 12);
    assert_eq!(readings(-0.5f32), -0.5);
}

#[test]
fn scalar_capabilities_discharge_complete_selections() {
    fn all<T: ReprFor<All>>() {}
    fn ints<T: ReprFor<Ints>>() {}
    fn unsigned<T: ReprFor<Unsigned>>() {}
    fn signed<T: ReprFor<Signed>>() {}
    fn signed_numbers<T: ReprFor<SignedNumbers>>() {}
    fn floats<T: ReprFor<Floats>>() {}

    fn a<T: Scalar>() {
        all::<T>();
    }

    fn b<T: Int>() {
        ints::<T>();
    }

    fn c<T: UnsignedInt>() {
        unsigned::<T>();
    }

    fn d<T: SignedInt>() {
        signed::<T>();
    }

    fn e<T: SignedScalar>() {
        signed_numbers::<T>();
    }

    fn f<T: Float>() {
        floats::<T>();
    }

    a::<f32>();
    b::<isize>();
    c::<u64>();
    d::<i128>();
    e::<i16>();
    f::<f64>();
}
