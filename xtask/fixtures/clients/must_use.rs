#![deny(unused_must_use)]
#[sety::quantity(unit=sety::unit::Byte,repr=[u8,u32])]
pub struct Count<T>(T);

// reject: unused return value
fn bad(x: Count<u32>) {
    x.raw();
}

// reject: unused
fn bad(x: Count<u32>) {
    x.checked_add(x);
}

// reject: unused
fn bad(x: Count<u8>) {
    x.cast::<u32>();
}
