//! The trait bridge is valid in every case. Only the inherent methods vary.
#![allow(dead_code)]

use sety::{
    Quantity, const_convert,
    unit::{Bit, Byte},
    value::Value,
};

type Bytes = Quantity<Byte, u16>;
type Bits = Quantity<Bit, u16>;

#[derive(Clone, Copy)]
struct Count(Bytes);

impl Value for Count {
    type Core = Bytes;

    fn into_core(self) -> Bytes {
        self.0
    }

    fn from_core(value: Bytes) -> Self {
        Self(value)
    }
}

impl Count {
    #[cfg(not(wrong_source))]
    const fn into_core(self) -> Bytes {
        self.0
    }

    #[cfg(wrong_source)]
    const fn into_core(self) -> Bits {
        Bits::new(self.0.raw())
    }

    // The macro must infer the conversion target independently of this input.
    #[cfg(not(any(wrong_input, wrong_output)))]
    fn from_core(value: impl Into<Bytes>) -> Self {
        Self(value.into())
    }

    #[cfg(wrong_input)]
    const fn from_core(value: Bits) -> Self {
        Self(Bytes::new(value.raw()))
    }

    #[cfg(wrong_output)]
    const fn from_core(value: Bytes) -> Bytes {
        value
    }
}

// Leave the result unconstrained so only the macro can enforce its type.
fn convert(value: Count) {
    let _ = const_convert!(value => Count, try_exact);
    let _ = const_convert!(value => Count, total);

    #[cfg(legacy)]
    let _ = const_convert!(@try value => Count, require_exact, try_to());

    #[cfg(missing)]
    let _ = const_convert!(value => Count);

    #[cfg(wrong_mode)]
    let _ = const_convert!(value => Count, try_round(0));

    #[cfg(unknown)]
    let _ = const_convert!(value => Count, exact);
}

#[cfg(private_width_table)]
sety::width_pairs!();
