#[sety::quantity(unit = Byte, repr = unsigned_int)]
pub struct Size<T = usize>(T);

#[sety::frame(of = Byte)]
pub struct Origin;

#[sety::position(frame = Origin, delta = Size<T>, repr = unsigned_int)]
pub struct Address<T = usize>(T);

#[sety::span(repr = unsigned_int)]
pub struct Region<T = usize>(sety::Span<Address<T>>);

#[sety::quantity(unit = Self)]
pub struct Slots(u32);

#[sety::rate(amount = Size<T>, per = Slots, repr = unsigned_int)]
pub struct Stride<T>(T);

#[sety::quantity(unit = Byte, repr = int)]
pub struct Change<T>(T);

#[sety::position(frame = Origin, delta = Change<T>, repr = int)]
pub struct Cursor<T>(T);

#[sety::quantity(unit = Byte)]
pub struct Fixed(u64);

#[sety::position(frame = Origin, delta = Fixed)]
pub struct Guest(u64);

impl Guest {
    pub fn advance(self, n: Fixed) -> Option<Self> {
        self.checked_add(n)
    }
}

pub fn end(p: Address<u32>, size: Size<u32>) -> Option<Address<u32>> {
    p.checked_add(size)
}
