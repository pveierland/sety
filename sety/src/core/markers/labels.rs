//! Unit-directed formatting without a runtime field in the quantity.
use super::{Divide, Multiply, Node, Per, Prefix, Prefixed, Product, Quantity, Symbol, Unit};
use core::{fmt, marker::PhantomData};

#[must_use]
/// A static spelling for exactly one unit.
pub struct Name<U: Unit>(&'static str, PhantomData<fn(U) -> U>);

impl<U: Unit> Name<U> {
    /// Binds nonempty text to the unit.
    pub const fn try_new(s: &'static str) -> Result<Self, crate::Error> {
        if s.is_empty() {
            return Err(crate::Error::EmptySymbol);
        }

        Ok(Self(s, PhantomData))
    }

    /// Attaches this name's unit to a scalar.
    pub const fn of<T: crate::Scalar>(self, x: T) -> Quantity<U, T> {
        Quantity::new(x)
    }
}

impl<U: Unit> Copy for Name<U> {}

impl<U: Unit> Clone for Name<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U: Unit> fmt::Display for Name<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

#[derive(Copy, Clone)]
#[must_use]
pub struct Pair<A, B, const PER: bool>(A, B);

#[must_use]
pub struct Attached<P, L>(L, PhantomData<fn(P) -> P>);

impl<P, L: Copy> Copy for Attached<P, L> {}

impl<P, L: Copy> Clone for Attached<P, L> {
    fn clone(&self) -> Self {
        *self
    }
}

// Keep the rendering capability private to the model. Label is the public
// bound.
pub trait Render: fmt::Display + Copy {
    fn node(&self) -> Option<Symbol> {
        None
    }

    fn compound(&self) -> bool {
        self.node().is_some_and(Symbol::compound)
    }

    fn present(&self) -> bool {
        true
    }

    fn coefficient(&self) -> bool {
        matches!(
            self.node(),
            Some(Symbol(Node::Factor(_) | Node::Multiple(..)))
        )
    }

    fn suffix(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.present() || identity(self) {
            return Ok(());
        }

        if self.coefficient() {
            write!(f, " ({self})")
        } else {
            write!(f, " {self}")
        }
    }
}

/// A spelling whose type records its canonical unit.
pub trait Label: Render {
    /// Unit represented by this spelling.
    type U: Unit;

    /// Divides the units and retains both labels.
    fn per<L: Label>(self, rhs: L) -> Pair<Self, L, true>
    where
        Self::U: Divide<L::U>,
    {
        Pair(self, rhs)
    }

    /// Multiplies the units and retains both labels.
    fn times<L: Label>(self, rhs: L) -> Pair<Self, L, false>
    where
        Self::U: Multiply<L::U>,
    {
        Pair(self, rhs)
    }

    /// Attaches a prefix to this label and scales its unit.
    fn prefixed<P: Prefix>(self) -> Attached<P, Self>
    where
        P::Factor: Multiply<Self::U>,
    {
        Attached(self, PhantomData)
    }
}

fn identity<L: Render>(l: &L) -> bool {
    l.node().is_some_and(Symbol::is_one)
}

fn factor<L: Render>(l: &L) -> bool {
    matches!(l.node(), Some(Symbol(Node::Factor(_))))
}

fn child<L: Label>(x: &L, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    if x.compound() {
        write!(f, "({x})")
    } else {
        write!(f, "{x}")
    }
}

fn target<L: Label>(x: &L, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    if matches!(x.node(),Some(Symbol(Node::Power(_,n))) if n>1) {
        write!(f, "{x}")
    } else {
        child(x, f)
    }
}

impl<U: Unit> Label for Name<U> {
    type U = U;
}

impl<U: Unit> Render for Name<U> {
    fn node(&self) -> Option<Symbol> {
        Symbol::try_new(self.0).ok()
    }
}

impl<A: Label, B: Label, const PER: bool> fmt::Display for Pair<A, B, PER> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(a, b) = self;

        if !a.present() || !b.present() {
            return Ok(());
        }

        if identity(b) {
            return write!(f, "{a}");
        }

        if PER {
            child(a, f)?;
            f.write_str("/")?;
            return child(b, f);
        }

        if identity(a) {
            return write!(f, "{b}");
        }

        child(a, f)?;

        if let Some(Symbol(Node::Power(x, -1))) = b.node() {
            f.write_str("/")?;
            return x.render(f, true);
        }

        if factor(a) {
            f.write_str(" ")?;
            target(b, f)
        } else {
            f.write_str("·")?;
            child(b, f)
        }
    }
}

macro_rules! pair_label {
    ($per:literal,$bound:ident,$unit:ident) => {
        impl<A: Label, B: Label> Label for Pair<A, B, $per>
        where
            A::U: $bound<B::U>,
        {
            type U = $unit<A::U, B::U>;
        }

        impl<A: Label, B: Label> Render for Pair<A, B, $per> {
            fn present(&self) -> bool {
                self.0.present() && self.1.present()
            }

            fn node(&self) -> Option<Symbol> {
                if identity(&self.1) {
                    self.0.node()
                } else if !$per && identity(&self.0) {
                    self.1.node()
                } else {
                    None
                }
            }

            fn coefficient(&self) -> bool {
                if identity(&self.1) {
                    self.0.coefficient()
                } else if identity(&self.0) {
                    !$per && self.1.coefficient()
                } else {
                    factor(&self.0)
                }
            }

            fn compound(&self) -> bool {
                if identity(&self.1) {
                    self.0.compound()
                } else if !$per && identity(&self.0) {
                    self.1.compound()
                } else {
                    true
                }
            }
        }
    };
}

pair_label!(true, Divide, Per);
pair_label!(false, Multiply, Product);

impl<P: Prefix, L: Label> Label for Attached<P, L>
where
    P::Factor: Multiply<L::U>,
{
    type U = Prefixed<P, L::U>;
}

impl<P: Prefix, L: Label> Render for Attached<P, L>
where
    P::Factor: Multiply<L::U>,
{
    fn present(&self) -> bool {
        self.0.present()
    }

    fn node(&self) -> Option<Symbol> {
        Symbol::attach(P::TEXT, P::Factor::RATIO, self.0.node()?)
    }

    fn compound(&self) -> bool {
        self.node().is_none_or(Symbol::compound)
    }

    fn coefficient(&self) -> bool {
        self.node().map_or(P::Factor::RATIO.is_some(), |s| {
            matches!(s.0, Node::Factor(_))
        })
    }
}

impl<P: Prefix, L: Label> fmt::Display for Attached<P, L>
where
    P::Factor: Multiply<L::U>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.present() {
            return Ok(());
        }

        if let Some(x) = self.node() {
            return x.render(f, false);
        }

        match P::Factor::RATIO {
            Some(r) => {
                Symbol::factor(r).render(f, true)?;
                f.write_str(" ")?;
                target(&self.0, f)
            }
            None => write!(f, "{}({})", P::TEXT.as_str(), self.0),
        }
    }
}

#[must_use]
/// A scalar paired with a chosen display label.
pub struct Displayed<T, L>(pub(crate) T, pub(crate) L);

// Give the numeric formatter a suffix it can measure independently, so
// precision applies to the number and alignment to the complete field.
struct Suffix<'a, L>(&'a L);

impl<L: Label> fmt::Display for Suffix<'_, L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.suffix(f)
    }
}

impl<T: fmt::Display, L: Label> fmt::Display for Displayed<T, L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        super::super::fmt::decimal(&self.0, Suffix(&self.1), f)
    }
}

#[must_use]
/// An optional structured spelling for a canonical unit.
pub struct Spelling<U: Unit>(Option<crate::Symbol>, PhantomData<fn(U) -> U>);

impl<U: Unit> Copy for Spelling<U> {}

impl<U: Unit> Clone for Spelling<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U: Unit> Spelling<U> {
    #[doc(hidden)]
    pub const fn new(s: Option<crate::Symbol>) -> Self {
        Self(s, PhantomData)
    }

    #[must_use]
    /// Returns the structured symbol when all required parts are present.
    pub const fn symbol(&self) -> Option<crate::Symbol> {
        self.0
    }
}

impl<U: Unit> fmt::Display for Spelling<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(s) = self.0 {
            fmt::Display::fmt(&s, f)
        } else {
            Ok(())
        }
    }
}

impl<U: Unit> Label for Spelling<U> {
    type U = U;
}

impl<U: Unit> Render for Spelling<U> {
    fn node(&self) -> Option<Symbol> {
        self.0
    }

    fn coefficient(&self) -> bool {
        self.0.is_some_and(|s| match s.0 {
            Node::Factor(_) | Node::Multiple(..) => true,
            Node::Product(a, _) => matches!(a.0, Node::Factor(_)),
            _ => false,
        })
    }

    fn present(&self) -> bool {
        self.0.is_some()
    }

    fn compound(&self) -> bool {
        self.0.is_some_and(crate::Symbol::compound)
    }

    fn suffix(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(s) = self.0 {
            s.suffix(f)
        } else {
            Ok(())
        }
    }
}

impl<U: Unit, T: crate::Scalar> Quantity<U, T> {
    /// Format this count with a spelling checked against its unit.
    #[inline]
    pub const fn show<L: Label<U = U>>(self, label: L) -> Displayed<T, L> {
        Displayed(self.raw(), label)
    }
}
