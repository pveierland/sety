use super::Scalar;

/// Copy between two spellings of the same primitive.
///
/// Force inlining so debug arithmetic avoids a call for each operand
/// and another for the result after the tag check folds away.
#[inline(always)]
#[allow(unsafe_code)]
pub(crate) const fn identity<T: Scalar, S: Scalar>(x: T) -> S {
    union Same<A: Copy, B: Copy> {
        source: A,
        target: B,
    }

    // The comparison is a constant, but the failure must remain inside the
    // selected arm: other arms mention unrelated primitives before pruning.
    if const { T::TAG as u8 != S::TAG as u8 } {
        panic!("mismatched primitive tags");
    }

    // SAFETY: The sealed Primitive table assigns a unique tag to each type.
    // Equal tags prove that both fields have exactly the same Copy type.
    unsafe { Same { source: x }.target }
}
