//! Scalar codecs and field adapters for validated spans, ordinals and decimal
//! strings.
use ::core::{fmt, marker::PhantomData};
use ::serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, IgnoredAny, MapAccess, SeqAccess, Visitor},
    ser::SerializeStruct,
};

use crate::{
    CoreSpan, CoreSpanOf, Frame, Int, Position, Quantity, Rate, Scalar, Unit,
    core::scalar::{Tag, identity},
    value::{self, IntPosition, ScalarValue, Value},
};

// Select the actual primitive codec, including the format's pointer and float
// policies.
struct Number<T>(T);

macro_rules! codecs {
    ($($variant:ident => $primitive:ty),*) => {
        impl<T: Scalar> Serialize for Number<T> {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                match T::TAG {
                    $(Tag::$variant => identity::<T, $primitive>(self.0).serialize(s),)*
                }
            }
        }
        impl<'de,T: Scalar> Deserialize<'de> for Number<T> {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                Ok(Self(match T::TAG {
                    $(Tag::$variant => identity(<$primitive>::deserialize(d)?),)*
                }))
            }
        }
    };
}

codecs!(
    U8 => u8, U16 => u16, U32 => u32, U64 => u64, U128 => u128, Usize => usize,
    I8 => i8, I16 => i16, I32 => i32, I64 => i64, I128 => i128, Isize => isize,
    F32 => f32, F64 => f64
);

macro_rules! scalar_codec {
    ($core:ty; $($params:tt)*) => {
        impl<T: Scalar, $($params)*> Serialize for $core {
            fn serialize<S: Serializer>(&self,s:S) -> Result<S::Ok,S::Error> {
                Number(self.raw()).serialize(s)
            }
        }
        impl<'de,T: Scalar, $($params)*> Deserialize<'de> for $core {
            fn deserialize<D: Deserializer<'de>>(d:D) -> Result<Self,D::Error> {
                Number::deserialize(d).map(|n| Self::new(n.0))
            }
        }
    };
}

scalar_codec!(Quantity<U,T>; U:Unit);
scalar_codec!(Position<F,U,T>; F:Frame,U:Unit<Base=F::Base>);
scalar_codec!(Rate<A,B,T>; A:Unit,B:Unit);

enum Field {
    Start,
    End,
    Len,
    Other,
}

impl<'de> Deserialize<'de> for Field {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Identifier;

        impl Visitor<'_> for Identifier {
            type Value = Field;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a span field")
            }

            fn visit_str<E: de::Error>(self, s: &str) -> Result<Field, E> {
                self.visit_bytes(s.as_bytes())
            }

            fn visit_bytes<E: de::Error>(self, s: &[u8]) -> Result<Field, E> {
                Ok(match s {
                    b"start" => Field::Start,
                    b"end" => Field::End,
                    b"len" => Field::Len,
                    _ => Field::Other,
                })
            }
        }

        d.deserialize_identifier(Identifier)
    }
}

struct Fields<A, B> {
    start: A,
    second: B,
}

enum Schema {
    Endpoints,
    StartLen,
}

struct SpanVisitor<A, B> {
    schema: Schema,
    fields: PhantomData<fn() -> Fields<A, B>>,
}

impl Schema {
    fn decode<'de, A: Deserialize<'de>, B: Deserialize<'de>, D: Deserializer<'de>>(
        self,
        d: D,
    ) -> Result<Fields<A, B>, D::Error> {
        let visitor = SpanVisitor {
            schema: self,
            fields: PhantomData,
        };

        match visitor.schema {
            Self::Endpoints => d.deserialize_struct("Span", &["start", "end"], visitor),
            Self::StartLen => d.deserialize_struct("StartLen", &["start", "len"], visitor),
        }
    }
}

impl<'de, A: Deserialize<'de>, B: Deserialize<'de>> Visitor<'de> for SpanVisitor<A, B> {
    type Value = Fields<A, B>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("two span fields")
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Self::Value, S::Error> {
        let start = seq
            .next_element()?
            .ok_or_else(|| de::Error::invalid_length(0, &self))?;

        let second = seq
            .next_element()?
            .ok_or_else(|| de::Error::invalid_length(1, &self))?;

        if seq.next_element::<IgnoredAny>()?.is_some() {
            return Err(de::Error::invalid_length(3, &self));
        }

        Ok(Fields { start, second })
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
        let mut start = None;
        let mut second = None;

        let label = match self.schema {
            Schema::Endpoints => "end",
            Schema::StartLen => "len",
        };

        while let Some(field) = map.next_key()? {
            match (&self.schema, field) {
                (_, Field::Start) => {
                    if start.is_some() {
                        return Err(de::Error::duplicate_field("start"));
                    }

                    start = Some(map.next_value()?);
                }
                (Schema::Endpoints, Field::End) | (Schema::StartLen, Field::Len) => {
                    if second.is_some() {
                        return Err(de::Error::duplicate_field(label));
                    }

                    second = Some(map.next_value()?);
                }
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }

        Ok(Fields {
            start: start.ok_or_else(|| de::Error::missing_field("start"))?,
            second: second.ok_or_else(|| de::Error::missing_field(label))?,
        })
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Serialize for CoreSpan<F, U, T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Endpoints::<Position<F, U, T>>::serialize(self, s)
    }
}

impl<'de, F: Frame, U: Unit<Base = F::Base>, T: Int> Deserialize<'de> for CoreSpan<F, U, T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Endpoints::<Position<F, U, T>>::deserialize(d)
    }
}

impl<P: value::IntPosition> Serialize for crate::Span<P> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.into_core().serialize(s)
    }
}

impl<'de, P: value::IntPosition> Deserialize<'de> for crate::Span<P> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        CoreSpanOf::<P>::deserialize(d).map(Self::from_core)
    }
}

/// Encode endpoints through the chosen position type's own codec.
pub struct Endpoints<P>(PhantomData<fn(P) -> P>);

impl<P: IntPosition> Endpoints<P> {
    /// Serializes both boundaries through the selected position codec.
    pub fn serialize<H: Value<Core = CoreSpanOf<P>>, S: Serializer>(
        h: &H,
        s: S,
    ) -> Result<S::Ok, S::Error>
    where
        P: Serialize,
    {
        let h = h.into_core();
        let mut w = s.serialize_struct("Span", 2)?;
        w.serialize_field("start", &P::from_core(h.start()))?;
        w.serialize_field("end", &P::from_core(h.end()))?;
        w.end()
    }

    /// Decodes both positions and checks their order before constructing the
    /// span.
    pub fn deserialize<'de, H: Value<Core = CoreSpanOf<P>>, D: Deserializer<'de>>(
        d: D,
    ) -> Result<H, D::Error>
    where
        P: Deserialize<'de>,
    {
        let Fields {
            start: a,
            second: b,
        } = Schema::Endpoints.decode::<P, P, _>(d)?;

        CoreSpan::try_new(a.into_core()..b.into_core())
            .map(H::from_core)
            .map_err(de::Error::custom)
    }
}

/// Use the declared span’s position codec for both endpoints.
pub mod endpoints {
    use super::*;

    /// Serializes both boundaries through the span’s position codec.
    pub fn serialize<H: value::Span, S: Serializer>(h: &H, s: S) -> Result<S::Ok, S::Error>
    where
        H::Position: Serialize,
    {
        Endpoints::<H::Position>::serialize(h, s)
    }

    /// Decodes both boundaries and validates their order.
    pub fn deserialize<'de, H: value::Span, D: Deserializer<'de>>(d: D) -> Result<H, D::Error>
    where
        H::Position: Deserialize<'de>,
    {
        Endpoints::<H::Position>::deserialize(d)
    }
}

/// Encode the start coordinate and the unsigned extent.
pub mod start_len {
    use super::*;

    /// Serializes the start coordinate and unsigned length.
    pub fn serialize<H: value::Span, S: Serializer>(h: &H, s: S) -> Result<S::Ok, S::Error> {
        let h = h.into_core();
        let mut w = s.serialize_struct("StartLen", 2)?;
        w.serialize_field("start", &Number(h.start().raw()))?;
        w.serialize_field("len", &Number(h.len().raw()))?;
        w.end()
    }

    /// Checks the exclusive endpoint while decoding the start and length.
    pub fn deserialize<'de, H: value::Span, D: Deserializer<'de>>(d: D) -> Result<H, D::Error> {
        let fields = Schema::StartLen.decode::<Number<_>, Number<_>, _>(d)?;

        CoreSpan::try_from_start_len(
            Position::new(fields.start.0),
            Quantity::new(fields.second.0),
        )
        .map(H::from_core)
        .map_err(de::Error::custom)
    }
}

/// Encode zero-based positions as one-based integers.
pub mod ordinal {
    use super::*;

    /// Converts a nonnegative position to its one-based ordinal, checking
    /// overflow.
    pub fn serialize<P: IntPosition, S: Serializer>(p: &P, s: S) -> Result<S::Ok, S::Error> {
        Number(
            p.into_core()
                .try_ordinal()
                .map_err(::serde::ser::Error::custom)?,
        )
        .serialize(s)
    }

    /// Converts a positive ordinal to a zero-based position.
    pub fn deserialize<'de, P: IntPosition, D: Deserializer<'de>>(d: D) -> Result<P, D::Error> {
        Position::try_from_ordinal(Number::deserialize(d)?.0)
            .map(P::from_core)
            .map_err(de::Error::custom)
    }
}

/// Encode an integer as a canonical decimal string.
pub mod string {
    use super::*;

    /// Writes the exact decimal representation of the raw integer.
    pub fn serialize<V: ScalarValue<Scalar: Int>, S: Serializer>(
        v: &V,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        s.collect_str(&v.raw())
    }

    /// Accepts only canonical decimal strings within the destination range.
    pub fn deserialize<'de, V: ScalarValue<Scalar: Int>, D: Deserializer<'de>>(
        d: D,
    ) -> Result<V, D::Error> {
        d.deserialize_str(Decimal(PhantomData))
    }

    struct Decimal<V>(PhantomData<fn() -> V>);

    impl<V: ScalarValue<Scalar: Int>> Visitor<'_> for Decimal<V> {
        type Value = V;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a canonical decimal integer string")
        }

        fn visit_str<E: de::Error>(self, s: &str) -> Result<V, E> {
            if s == "0" {
                return Ok(V::new(V::Scalar::ZERO));
            }

            let digits = s.strip_prefix('-').unwrap_or(s);

            if !matches!(digits.as_bytes().first(), Some(b'1'..=b'9'))
                || !digits.bytes().all(|b| b.is_ascii_digit())
            {
                return Err(E::invalid_value(de::Unexpected::Str(s), &self));
            }

            let n = if s.starts_with('-') {
                crate::core::scalar::cast(s.parse::<i128>().map_err(E::custom)?)
            } else {
                crate::core::scalar::cast(s.parse::<u128>().map_err(E::custom)?)
            };

            n.map(V::new).map_err(E::custom)
        }
    }
}
