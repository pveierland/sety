use sety::{
    CoreSpanOf, Frame, Position, Quantity, Rate,
    unit::{Bit, Byte, Micro, Second},
};

struct File;

impl Frame for File {
    type Base = Bit;
}

type Offset = Position<File, Byte, i32>;

#[test]
fn decorated_fields_preserve_numeric_flags() {
    let value = Quantity::<Byte, u16>::new(255);
    assert_eq!(format!("{value:+#x}"), "+0xff B");
    assert_eq!(format!("{value:+#011X}"), "+0x0000FF B");
    assert_eq!(format!("{value:·^#12o}"), "··0o377 B···");
    assert_eq!(format!("{value:>#.5b}"), "0b11111111 B");
    assert_eq!(format!("{value:#011.3o}"), "0o0000377 B");
    assert!(format!("{value:x?}").ends_with("(ff)"));
    let rate = Rate::<Byte, Micro<Second>, f64>::new(12.5);
    assert_eq!(format!("{rate:+.1e}"), "+1.2e1 B/µs");
    assert_eq!(format!("{rate:+013.2}"), "+0012.50 B/µs");
    assert_eq!(format!("{rate:·<+14.2E}"), "+1.25E1 B/µs··");
}

#[test]
fn span_flags_apply_to_each_number_and_pad_the_entire_interval() {
    let span = CoreSpanOf::<Offset>::try_new(Offset::new(-10)..Offset::new(255)).unwrap();
    assert_eq!(format!("{span:+}"), "[-10, +255)");
    assert_eq!(format!("{span:+015}"), "    [-10, +255)");
    assert_eq!(format!("{span:·^+16.1}"), "··[-10, +255)···");
    assert!(format!("{span:X?}").ends_with("(FFFFFFF6..FF)"));
}

#[test]
fn floating_positions_forward_all_numeric_flags() {
    for raw in [
        0.0,
        -0.0,
        -123.25,
        12.5,
        f64::MIN_POSITIVE,
        f64::INFINITY,
        f64::NAN,
    ] {
        let position = Position::<File, Byte, f64>::new(raw);
        assert_eq!(format!("{position:+#013.3}"), format!("{raw:+#013.3}"));
        assert_eq!(format!("{position:·^-#18.5e}"), format!("{raw:·^-#18.5e}"));
        assert_eq!(format!("{position:+#.2E}"), format!("{raw:+#.2E}"));

        let quantity = Quantity::<Byte, f64>::new(raw);
        assert_eq!(format!("{quantity:+#015.3}"), format!("{raw:+#013.3} B"));
        assert_eq!(format!("{quantity:-#015.3e}"), format!("{raw:-#013.3e} B"));
        assert_eq!(format!("{quantity:+#.2E}"), format!("{raw:+#.2E} B"));
    }
}

#[test]
fn display_adapter_preserves_numeric_flags_and_counts_unicode() {
    use sety::{
        Label, Name,
        unit::{One, Per},
        unit_label,
    };

    let b = Name::<Byte>::try_new("B").unwrap();
    let time = Name::<Micro<Second>>::try_new("µs").unwrap();
    let value = Quantity::<Per<Byte, Micro<Second>>, f64>::new(12.5);
    let shown = value.show(b.per(time));
    assert_eq!(format!("{shown:+013.2}"), "+0012.50 B/µs");
    assert_eq!(format!("{shown:·^+14.2}"), "·+12.50 B/µs··");
    let raw = Quantity::<sety::unit::One, i8>::new(-1);
    assert_eq!(format!("{:05}", raw.show(unit_label!(One))), "-0001");
    let named = value.show(unit_label!(Per<Byte,Micro<Second>>));
    assert_eq!(format!("{named:.2}"), "12.50 B/µs");
}

#[sety::unit(symbol = "m")]
struct Meter;

#[sety::unit(symbol = "msg")]
struct Message;

#[test]
fn explicit_unit_spellings() {
    use sety::{unit::*, unit_label};

    macro_rules! sample {
        ($symbol:expr, $name:literal, $quantity:literal) => {{
            let label = $symbol;
            assert_eq!(label.to_string(), $name);
            assert_eq!(Quantity::new(4u8).show(label).to_string(), $quantity);
        }};
    }

    sample!(unit_label!(Kibi<Byte>), "KiB", "4 KiB");

    sample!(
        unit_label!(Product<Factor<1024>, Byte>),
        "1024 B",
        "4 (1024 B)"
    );

    sample!(unit_label!(Kibi<Kibi<Byte>>), "MiB", "4 MiB");
    sample!(unit_label!(Kibi<Kilo<Byte>>), "1024 kB", "4 (1024 kB)");
    sample!(unit_label!(Kilo<Kilo<Meter>>), "Mm", "4 Mm");
    sample!(unit_label!(Milli<Kilo<Meter>>), "m", "4 m");
    sample!(unit_label!(Square<Kilo<Meter>>), "km²", "4 km²");
    sample!(unit_label!(Kilo<Square<Meter>>), "1000 m²", "4 (1000 m²)");

    sample!(
        unit_label!(Per<Message,Product<Factor<10>,Second>>),
        "msg/(10 s)",
        "4 msg/(10 s)"
    );

    sample!(
        unit_label!(Product<Per<Byte, Message>, Per<Message, Second>>),
        "(B/msg)·(msg/s)",
        "4 (B/msg)·(msg/s)"
    );

    sample!(unit_label!(Power<Second,-2>), "1/s²", "4 1/s²");
    sample!(unit_label!(Per<Byte,Byte>), "B/B", "4 B/B");
    sample!(unit_label!(One), "1", "4");
}
