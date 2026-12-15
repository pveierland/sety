use core::marker::PhantomData as Marker;
use sety::unit::*;

#[sety::unit(element = M)]
struct Row<M: 'static>(Marker<fn(M) -> M>);

#[sety::unit]
struct SessionCounterWithALongNameAndDefaultRecursionLimit;

#[sety::unit(of = Second, factor(0x10u64, 0b10))]
struct Window;

fn tick(_: Product<Window, SessionCounterWithALongNameAndDefaultRecursionLimit>) {}

// reject: invariant PhantomData
#[sety::unit]
struct Bad<M: 'static>(Marker<M>);

// reject: generic unit
#[sety::unit(symbol = "x")]
struct Bad<M: 'static>(Marker<fn(M) -> M>);

// reject: element = M
#[sety::unit(element=u8)]
struct Bad<M: 'static>(Marker<fn(M) -> M>);

// reject: without a default
#[sety::unit]
struct Bad<M: 'static = u8>(Marker<fn(M) -> M>);

// reject: missing frame.of
#[sety::frame]
struct Bad;

// reject: multiple sety declarations
#[sety::unit]
#[sety::frame(of = Byte)]
struct Bad;

// reject: duplicate unit.factor | first occurrence here
#[sety::unit(of = Second, factor(2), factor(3))]
struct Bad;

// reject: crate_path
#[sety::frame(of = Second, crate_path = ::sety::)]
struct Bad;

// reject: factor terms must be positive
#[sety::prefix(symbol = "k", factor(1, 0))]
struct Bad;

// reject: unit ordering collision | namespaces
fn collision(_: Product<Row<u8>, Row<u16>>) {}

// reject: unit ordering collision
fn collision(_: Product<sety::Element<u8>, sety::Element<u16>>) {}

// reject: unit ordering collision | a:: | b:: | namespaces
mod a {
    #[sety::unit(namespace = "dup")]
    pub struct Tick;
}

mod b {
    #[sety::unit(namespace = "dup")]
    pub struct Tick;
}

fn bad(_: Product<a::Tick, b::Tick>) {}

// reject: unit ordering collision
type A = Row<u8>;

type B = Row<u16>;
fn bad(_: sety::unit_expr!(Power<Product<A, B>, 0>)) {}

// reject: E0080
const _: sety::Quantity<Byte, u16> = sety::Quantity::<Kibi<Byte>, u8>::ZERO.to();
