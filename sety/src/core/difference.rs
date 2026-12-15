/// Nonempty pieces remaining after subtracting one span from another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[must_use]
pub enum Difference<H> {
    /// No positions remain.
    Empty,

    /// One contiguous span remains.
    One(H),

    /// Two disjoint spans remain, in increasing order.
    Two(H, H),
}

impl<H> IntoIterator for Difference<H> {
    type IntoIter = ::core::iter::Flatten<::core::array::IntoIter<Option<H>, 2>>;
    type Item = H;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        match self {
            Self::Empty => [None, None],
            Self::One(x) => [Some(x), None],
            Self::Two(x, y) => [Some(x), Some(y)],
        }
        .into_iter()
        .flatten()
    }
}
