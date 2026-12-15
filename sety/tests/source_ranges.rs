//! SourceRange relocation and SourceText::expression from mnos-nix-xp.
//! Keep the source identity outside the coordinate and preserve wire offsets.
use sety::{
    CoreSpan, Error, Frame, Position,
    unit::{Bit, Byte},
};

struct Source;
struct Fragment;

impl Frame for Source {
    type Base = Bit;
}

impl Frame for Fragment {
    type Base = Bit;
}

type SourceRange = CoreSpan<Source, Byte, usize>;
type FragmentRange = CoreSpan<Fragment, Byte, usize>;
type Offset = Position<Source, Byte, usize>;

#[test]
fn source_offsets_survive_relocation_and_utf8_slicing() {
    const FRAGMENT: FragmentRange =
        sety::unwrap(FragmentRange::try_new(Position::new(2)..Position::new(5)));

    const ORIGIN: Offset = Offset::new(10);
    const ABSOLUTE: SourceRange = sety::unwrap(FRAGMENT.try_anchored_at(ORIGIN));
    assert_eq!(ABSOLUTE.to_usize_range(), 12..15);
    assert_eq!(ABSOLUTE.len(), FRAGMENT.len());
    assert_eq!(ABSOLUTE.try_relative_to(ORIGIN), Ok(FRAGMENT));

    assert_eq!(
        ABSOLUTE.try_relative_to::<Fragment>(Offset::new(13)),
        Err(Error::Overflow)
    );

    assert_eq!(FRAGMENT.try_anchored_at(Offset::MAX), Err(Error::Overflow));
    let text = "0123456789ab界";
    let slice = |span: SourceRange| text.get(span.to_usize_range());
    assert_eq!(slice(ABSOLUTE), Some("界"));
    assert_eq!(slice(SourceRange::empty_at(Offset::new(12))), Some(""));
    assert_eq!(slice(SourceRange::empty_at(Offset::new(13))), None);
    assert_eq!(slice(SourceRange::empty_at(Offset::new(16))), None);

    assert_eq!(
        SourceRange::try_new(Offset::new(5)..Offset::new(2)),
        Err(Error::Reversed)
    );
}

#[cfg(feature = "serde")]
#[test]
fn source_wire_retains_named_endpoints_and_rejects_reversal() {
    let wire = r#"{"start":2,"end":5}"#;
    let range: SourceRange = serde_json::from_str(wire).unwrap();
    assert_eq!(range.raw_range(), 2..5);
    assert_eq!(serde_json::to_string(&range).unwrap(), wire);
    assert!(serde_json::from_str::<SourceRange>(r#"{"start":5,"end":2}"#).is_err());
}
