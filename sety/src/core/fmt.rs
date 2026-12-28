use ::core::{
    any::type_name,
    fmt::{self, Alignment, Debug, Display, Formatter, Write},
};

use super::{CoreSpan, Float, Frame, Int, Position, Quantity, Rate, Scalar, Symbol, Unit};

impl<U: Unit, T: Scalar> Debug for Quantity<U, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Quantity<{:?}, {}>(", U::default(), type_name::<T>())?;
        Debug::fmt(&self.0, f)?;
        f.write_char(')')
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Scalar> Debug for Position<F, U, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Position<{}, {:?}, {}>(",
            type_name::<F>(),
            U::default(),
            type_name::<T>()
        )?;

        Debug::fmt(&self.0, f)?;
        f.write_char(')')
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Debug for CoreSpan<F, U, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "CoreSpan<{}, {:?}, {}>(",
            type_name::<F>(),
            U::default(),
            type_name::<T>()
        )?;

        Debug::fmt(&self.start().raw(), f)?;
        f.write_str("..")?;
        Debug::fmt(&self.end().raw(), f)?;
        f.write_char(')')
    }
}

impl<N: Unit, D: Unit, T: Scalar> Debug for Rate<N, D, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Rate<{:?}, {:?}, {}>(",
            N::default(),
            D::default(),
            type_name::<T>()
        )?;

        Debug::fmt(&self.0, f)?;
        f.write_char(')')
    }
}

struct Length(usize);

impl Write for Length {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0 += text.chars().count();
        Ok(())
    }
}

enum Suffix {
    Unit(Symbol),
    Rate(Symbol, Symbol),
}

impl Display for Suffix {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unit(symbol) => write!(f, " {symbol}"),
            Self::Rate(amount, per) => write!(f, " {amount}/{per}"),
        }
    }
}

// Only padded fields need a fresh numeric formatter. Integer radices
// honor alternate prefixes, decimal and exponential formats use precision.
macro_rules! write_number {
    (Int, $out:expr, $x:expr, $flags:expr, $width:expr, $style:literal) => {{
        macro_rules! number {
            ($prefix:literal) => {
                write!(
                    $out,
                    concat!("{:", $prefix, "0width$", $style, "}"),
                    $x,
                    width = $width
                )
            };
        }

        match ($flags.sign_plus(), $flags.alternate()) {
            (false, false) => number!(""),
            (true, false) => number!("+"),
            (false, true) => number!("#"),
            (true, true) => number!("+#"),
        }
    }};
    ($other:ident, $out:expr, $x:expr, $flags:expr, $width:expr, $style:literal) => {{
        macro_rules! number {
            ($prefix:literal) => {
                match $flags.precision() {
                    Some(p) => write!(
                        $out,
                        concat!("{:", $prefix, "0width$.p$", $style, "}"),
                        $x,
                        width = $width,
                        p = p
                    ),
                    None => write!(
                        $out,
                        concat!("{:", $prefix, "0width$", $style, "}"),
                        $x,
                        width = $width
                    ),
                }
            };
        }

        if $flags.sign_plus() {
            number!("+")
        } else {
            number!("")
        }
    }};
}

macro_rules! format_impls {
    ($trait:ident,$bound:ident,$style:literal,$render:ident) => {
        pub(super) fn $render<T: fmt::$trait>(
            x: T,
            suffix: impl Display,
            f: &mut Formatter<'_>,
        ) -> fmt::Result {
            if let Some(width) = f.width() {
                let mut length = Length(0);
                write!(length, "{suffix}")?;

                if f.sign_aware_zero_pad() {
                    let digits = width.saturating_sub(length.0);
                    write_number!($bound, f, x, f, digits, $style)?;
                    return write!(f, "{suffix}");
                }

                write_number!($bound, length, x, f, 0usize, $style)?;

                return pad_field(
                    f,
                    Alignment::Right,
                    || Ok(length.0),
                    |f| {
                        write_number!($bound, f, x, f, 0usize, $style)?;
                        write!(f, "{suffix}")
                    },
                );
            }

            fmt::$trait::fmt(&x, f)?;
            write!(f, "{suffix}")
        }

        impl<U: Unit, T: $bound> fmt::$trait for Quantity<U, T> {
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                match U::SYMBOL {
                    Some(symbol) => $render(self.0, Suffix::Unit(symbol), f),
                    None => fmt::$trait::fmt(&self.0, f),
                }
            }
        }

        impl<N: Unit, D: Unit, T: $bound> fmt::$trait for Rate<N, D, T> {
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                match (N::SYMBOL, D::SYMBOL) {
                    (Some(amount), Some(per)) => $render(self.0, Suffix::Rate(amount, per), f),
                    _ => fmt::$trait::fmt(&self.0, f),
                }
            }
        }

        impl<F: Frame, U: Unit<Base = F::Base>, T: $bound> fmt::$trait for Position<F, U, T> {
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                fmt::$trait::fmt(&self.0, f)
            }
        }
    };
}

format_impls!(Display, Scalar, "", decimal);
format_impls!(LowerHex, Int, "x", lower_hex);
format_impls!(UpperHex, Int, "X", upper_hex);
format_impls!(Binary, Int, "b", binary);
format_impls!(Octal, Int, "o", octal);
format_impls!(LowerExp, Float, "e", lower_exp);
format_impls!(UpperExp, Float, "E", upper_exp);

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Display for CoreSpan<F, U, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let start = self.start().raw();
        let end = self.end().raw();

        if f.width().is_none() {
            f.write_char('[')?;
            Display::fmt(&start, f)?;
            f.write_str(", ")?;
            Display::fmt(&end, f)?;
            return f.write_char(')');
        }

        // Both endpoints are decimal integers. Apply the sign to each
        // number and ordinary alignment to the entire interval.
        let plus = f.sign_plus();

        let render = |writer: &mut dyn Write| {
            if plus {
                write!(writer, "[{start:+}, {end:+})")
            } else {
                write!(writer, "[{start}, {end})")
            }
        };

        let mut length = Length(0);
        render(&mut length)?;
        pad_field(f, Alignment::Right, || Ok(length.0), |f| render(f))
    }
}

// Measure only when padding was requested. Lengths count Unicode scalar values.
pub(super) fn pad_field(
    f: &mut ::core::fmt::Formatter<'_>,
    default: ::core::fmt::Alignment,
    length: impl FnOnce() -> Result<usize, fmt::Error>,
    render: impl FnOnce(&mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result,
) -> ::core::fmt::Result {
    use ::core::fmt::{Alignment, Write};

    let Some(width) = f.width() else {
        return render(f);
    };

    let extra = width.saturating_sub(length()?);

    let before = match f.align().unwrap_or(default) {
        Alignment::Left => 0,
        Alignment::Center => extra / 2,
        Alignment::Right => extra,
    };

    let fill = f.fill();

    for _ in 0..before {
        f.write_char(fill)?;
    }

    render(f)?;

    for _ in before..extra {
        f.write_char(fill)?;
    }

    Ok(())
}
