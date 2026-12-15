pub trait Primitive {
    const TAG: super::Tag;

    // An integer switch on an associated constant lets rustc discard unused
    // arms before collecting monomorphizations, even in debug builds.
    const ID: u8 = Self::TAG as u8;
}

/// A primitive integer, including pointer-sized integers.
pub trait Integer: Sized {
    fn range(self, end: Self) -> impl DoubleEndedIterator<Item = Self>;
    fn host(self) -> Option<usize>;
    fn coord(x: usize) -> Option<Self>;
    fn from_valid_index(x: usize) -> Self;
}
