use super::{super::fmt::pad_field, Error, Ratio, prefix};

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
#[must_use]
/// A nonempty static symbol component.
pub struct SymbolText(pub(super) &'static str);

impl SymbolText {
    /// Rejects empty symbol text.
    pub const fn try_new(text: &'static str) -> Result<Self, Error> {
        if text.is_empty() {
            Err(Error::EmptySymbol)
        } else {
            Ok(Self(text))
        }
    }

    #[must_use]
    /// Returns the original static text.
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
#[must_use]
/// A structured, allocation-free unit label.
pub struct Symbol(pub(super) Node);

type Child = &'static Symbol;
type Input = &'static Option<Symbol>;

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub(super) enum Node {
    Name(SymbolText),
    Prefix(SymbolText, Option<Ratio>, SymbolText),
    Attached(SymbolText, Child),
    Factor(Ratio),
    Multiple(Ratio, Child),
    Product(Child, Child),
    Power(Child, i32),
}

impl Symbol {
    /// Creates a named symbol from nonempty static text.
    pub const fn try_new(text: &'static str) -> Result<Self, Error> {
        match SymbolText::try_new(text) {
            Ok(t) => Ok(Self(Node::Name(t))),
            Err(e) => Err(e),
        }
    }

    /// Represents a positive coefficient, including the multiplicative
    /// identity.
    pub const fn factor(r: Ratio) -> Self {
        Self(Node::Factor(r))
    }

    #[must_use]
    /// Returns the prefix of a simple prefixed name.
    pub const fn prefix(self) -> Option<&'static str> {
        if let Node::Prefix(p, _, _) = self.0 {
            Some(p.as_str())
        } else {
            None
        }
    }

    #[must_use]
    /// Returns the bare text of a name or a simple prefixed name.
    pub const fn text(self) -> Option<&'static str> {
        match self.0 {
            Node::Name(t) | Node::Prefix(_, _, t) => Some(t.as_str()),
            _ => None,
        }
    }

    pub(super) const fn is_one(self) -> bool {
        matches!(self.0,Node::Factor(r) if r.numerator()==1 && r.denominator()==1)
    }

    pub(super) const fn product(a: Input, b: Input) -> Option<Self> {
        match (a.as_ref(), b.as_ref()) {
            (Some(x), Some(y)) if x.is_one() => Some(*y),
            (Some(x), Some(y)) if y.is_one() => Some(*x),
            (Some(a), Some(b)) => Some(Self(Node::Product(a, b))),
            _ => None,
        }
    }

    pub(super) const fn power(a: Input, n: i32) -> Option<Self> {
        match n {
            0 => Some(Self::factor(Ratio::ONE)),
            1 => *a,
            _ if matches!(*a, Some(x) if x.is_one()) => *a,
            _ => match a.as_ref() {
                Some(x) => Some(Self(Node::Power(x, n))),
                None => None,
            },
        }
    }

    pub(super) const fn prefixed(p: SymbolText, r: Option<Ratio>, a: Input) -> Option<Self> {
        let Some(x) = a.as_ref() else { return None };

        if let Some(y) = Self::attach(p, r, *x) {
            return Some(y);
        }

        Some(Self(match r {
            Some(r) => Node::Multiple(r, x),
            None => Node::Attached(p, x),
        }))
    }

    // A name, a combined prefix or the identity can be handled by value.
    pub(super) const fn attach(p: SymbolText, r: Option<Ratio>, x: Self) -> Option<Self> {
        match x.0 {
            Node::Factor(_) if x.is_one() => {
                return match r {
                    Some(v) => Some(Self::factor(v)),
                    None => Some(Self(Node::Name(p))),
                };
            }
            Node::Name(t) => return Some(Self(Node::Prefix(p, r, t))),
            Node::Prefix(_, Some(s), t) => {
                if let Some(r) = r
                    && let Some(both) = r.checked_mul(s)
                {
                    if both.numerator() == both.denominator() {
                        return Some(Self(Node::Name(t)));
                    }

                    if let Some(label) = prefix::lookup(both) {
                        return Some(Self(Node::Prefix(label, Some(both), t)));
                    }
                }
            }
            _ => {}
        }

        None
    }

    pub(super) fn compound(self) -> bool {
        match self.0 {
            Node::Name(_) | Node::Prefix(..) => false,
            Node::Factor(r) => r.denominator() != 1,
            _ => true,
        }
    }

    pub(crate) fn render(self, w: &mut dyn ::core::fmt::Write, group: bool) -> ::core::fmt::Result {
        use Node::*;
        let parens = group && self.compound();

        if parens {
            w.write_str("(")?;
        }

        match self.0 {
            Name(t) => w.write_str(t.as_str())?,
            Prefix(p, _, t) => {
                w.write_str(p.as_str())?;
                w.write_str(t.as_str())?;
            }
            Factor(r) => write!(w, "{r}")?,
            Attached(p, a) => {
                w.write_str(p.as_str())?;
                w.write_str("(")?;
                a.render(w, false)?;
                w.write_str(")")?;
            }
            Multiple(r, a) => {
                Self::factor(r).render(w, true)?;
                w.write_str(" ")?;
                a.render(w, !matches!(a.0,Power(_,n) if n>1))?;
            }
            Product(a, b) => {
                let left = a;

                if let Power(unit, -1) = b.0 {
                    left.render(w, true)?;
                    w.write_str("/")?;
                    unit.render(w, true)?;
                } else {
                    left.render(w, true)?;

                    w.write_str(if matches!(left.0, Factor(_)) {
                        " "
                    } else {
                        "·"
                    })?;

                    b.render(w, !matches!((left.0,b.0),(Factor(_),Power(_,n)) if n>1))?;
                }
            }
            Power(a, n) => {
                if n < 0 {
                    w.write_str("1/")?;
                }

                a.render(w, true)?;

                if n.unsigned_abs() != 1 {
                    superscript(w, n.unsigned_abs())?;
                }
            }
        }

        if parens {
            w.write_str(")")?;
        }

        Ok(())
    }

    // A coefficient belongs to the unit, outside the formatted scalar.
    pub(crate) fn suffix(self, w: &mut dyn ::core::fmt::Write) -> ::core::fmt::Result {
        if self.is_one() {
            return Ok(());
        }

        w.write_str(" ")?;

        let group = match self.0 {
            Node::Factor(_) | Node::Multiple(..) => true,
            Node::Product(a, _) => matches!(a.0, Node::Factor(_)),
            _ => false,
        };

        if group {
            w.write_str("(")?;
            self.render(w, false)?;
            w.write_str(")")
        } else {
            self.render(w, false)
        }
    }
}

fn superscript(w: &mut dyn ::core::fmt::Write, n: u32) -> ::core::fmt::Result {
    if n >= 10 {
        superscript(w, n / 10)?;
    }

    w.write_char(['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][(n % 10) as usize])
}

// One traversal for output, plus a counting traversal only for padded fields.
struct SymbolWriter<'a> {
    dest: Option<&'a mut dyn ::core::fmt::Write>,
    count: usize,
    limit: usize,
}

impl ::core::fmt::Write for SymbolWriter<'_> {
    fn write_str(&mut self, s: &str) -> ::core::fmt::Result {
        for ch in s.chars() {
            if self.count == self.limit {
                break;
            }

            if let Some(out) = &mut self.dest {
                out.write_char(ch)?;
            }

            self.count += 1;
        }

        Ok(())
    }
}

impl ::core::fmt::Display for Symbol {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        let limit = f.precision().unwrap_or(usize::MAX);

        pad_field(
            f,
            ::core::fmt::Alignment::Left,
            || {
                let mut w = SymbolWriter {
                    dest: None,
                    count: 0,
                    limit,
                };

                let _ = self.render(&mut w, false);
                w.count
            },
            |f| {
                self.render(
                    &mut SymbolWriter {
                        dest: Some(f),
                        count: 0,
                        limit,
                    },
                    false,
                )
            },
        )
    }
}
