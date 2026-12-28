use super::Scalar;

/// Copy between two spellings of the same primitive.
///
/// Force inlining so debug arithmetic avoids a call for each operand
/// and another for the result after the tag check folds away.
#[inline(always)]
pub(crate) const fn identity<T: Scalar, S: Scalar>(x: T) -> S {
    #[repr(C)]
    union Same<A: Copy, B: Copy> {
        source: A,
        target: B,
    }

    // The comparison is a constant, but the failure must remain inside the
    // selected arm: other arms mention unrelated primitives before pruning.
    if const { T::TAG as u8 != S::TAG as u8 } {
        panic!("mismatched primitive tags");
    }

    #[expect(
        unsafe_code,
        reason = "Read the same primitive through its other type parameter"
    )]
    // SAFETY: The sealed Primitive table assigns a unique tag to each type.
    // Equal tags prove that both fields have exactly the same Copy type.
    // repr(C) places both fields at offset zero.
    unsafe {
        Same { source: x }.target
    }
}

#[test]
fn identity_tags_are_unique_even_for_equal_widths() {
    use super::seal::Primitive;

    macro_rules! tags {
        ($($ty:ty),*) => { [$(<$ty as Primitive>::TAG as u8),*] };
    }

    let mut tags = tags!(
        u8, i8, u16, i16, u32, i32, u64, i64, u128, i128, usize, isize, f32, f64
    );

    tags.sort_unstable();
    assert!(tags.windows(2).all(|pair| pair[0] != pair[1]));
}
