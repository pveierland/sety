#[sety::unit]
struct Unit;

// reject: expected a struct
#[sety::unit]
enum Bad {
    A,
}

// reject: expected a struct
#[sety::quantity(unit=Unit)]
union Bad {
    first: u32,
}

// reject: expected a struct
#[sety::text]
enum Bad {
    A(String),
}

// reject: expected a struct
#[sety::prefix(factor(2), symbol = "x")]
enum Bad {
    A,
}

// reject: transparent one-field string view
#[derive(sety::__support::ProjectString)]
#[repr(transparent)]
#[__sety_projection(byte_string, plain)]
struct Bad([u8]);

// reject: transparent one-field string view
#[derive(sety::__support::ProjectString)]
#[repr(transparent)]
#[__sety_projection(byte_string, plain)]
struct Bad([::core::primitive::u16]);

// reject: transparent one-field string view
#[derive(sety::__support::ProjectString)]
#[repr(transparent)]
#[__sety_projection(byte_string, plain)]
struct Bad(::core::primitive::str);

// reject: transparent one-field string view
#[derive(sety::__support::ProjectString)]
#[repr(transparent)]
#[__sety_projection(byte_string, plain)]
struct Bad(pub [::core::primitive::u8]);

// reject: unknown value declaration kind
sety::__support::resume! { 1 "format" () struct Bad(u32); }

// reject: transparent one-field string view
#[derive(sety::__support::ProjectString)]
#[__sety_projection(text, plain)]
struct Bad(::core::primitive::str);

// reject: transparent one-field string view
#[derive(sety::__support::ProjectString)]
#[repr(C)]
#[__sety_projection(text, plain)]
struct Bad(::core::primitive::str);

// reject: transparent one-field string view
#[derive(sety::__support::ProjectString)]
#[repr(transparent)]
#[__sety_projection(text, checked)]
struct Bad<S: ?Sized = String>(::core::marker::PhantomData<S>, ::core::primitive::str);

// reject: transparent one-field string view
#[derive(sety::__support::ProjectString)]
#[repr(transparent)]
#[__sety_projection(byte_string, plain)]
struct Bad<S: ?Sized = Vec<u8>>(Box<S>);
