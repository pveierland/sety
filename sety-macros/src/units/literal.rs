//! One literal grammar for attributes, factors and signed powers.
use syn::{LitInt, Result, Token, parse::ParseStream};

fn positive(lit: &LitInt) -> Result<u64> {
    if !matches!(lit.suffix(), "" | "u64") {
        return Err(syn::Error::new(lit.span(), "expected a u64 literal"));
    }

    let n = lit.base10_parse::<u64>()?;

    if n == 0 {
        return Err(syn::Error::new(lit.span(), "factor terms must be positive"));
    }

    Ok(n)
}

pub fn factor(input: ParseStream<'_>) -> Result<(u64, u64)> {
    let n = positive(&input.parse()?)?;

    let d = if input.peek(Token![,]) && input.peek2(LitInt) {
        input.parse::<Token![,]>()?;
        positive(&input.parse()?)?
    } else {
        1
    };

    Ok((n, d))
}

pub fn exponent(input: ParseStream<'_>) -> Result<i32> {
    let minus = input.parse::<Option<Token![-]>>()?.is_some();

    // syn also parses a signed LitInt. Consume exactly one optional sign.
    if input.peek(Token![-]) {
        return Err(input.error("expected one sign at most"));
    }

    let lit: LitInt = input.parse()?;

    if !matches!(lit.suffix(), "" | "i32") {
        return Err(syn::Error::new(lit.span(), "expected an i32 literal"));
    }

    let n = lit.base10_parse::<i64>()?;

    i32::try_from(if minus { -n } else { n })
        .map_err(|_| syn::Error::new(lit.span(), "exponent outside i32"))
}
