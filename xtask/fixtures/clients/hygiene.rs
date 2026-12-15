#![no_implicit_prelude]
#![forbid(unsafe_code)]
#![deny(unused_must_use)]
extern crate alloc;
extern crate sety;

use ::core::marker::Sized;
use sety::unit::Byte;

sety::type_set!(pub Word = [u32,u64]);

#[sety::quantity(unit=Byte,repr=Word)]
pub struct Len<S = u32>(S);

#[sety::frame(of=Byte)]
pub struct V;

#[sety::position(frame=V,delta=Len<D>,repr=inherit)]
pub struct At<D>(D);

#[sety::span(repr=inherit)]
pub struct Pages<S>(sety::Span<At<S>>);

#[sety::byte_string]
pub struct Tag<S: ?Sized = alloc::vec::Vec<u8>>(S);

#[sety::text]
pub struct Label(str);

pub fn width(x: Len) -> Len<u64> {
    x.cast()
}

pub fn key(x: &[u8]) -> &Tag<[u8]> {
    Tag::from_bytes(x)
}
