use sety::{
    Frame, Position,
    index::{IndexedMut, SliceKey},
    unit::{Bit, Byte},
};

struct File;

impl Frame for File {
    type Base = Bit;
}

type Offset<T> = Position<File, Byte, T>;

#[test]
fn signed_selectors_and_reborrow() {
    let at = Offset::<i128>::new;
    assert_eq!(at(-1).resolve(0..1), None);
    assert_eq!((at(-1)..at(3)).resolve(0..3), None);
    assert_eq!((at(1)..at(3)).resolve(1..3), Some(0..2));
    assert_eq!(at(i128::MAX).resolve(0..usize::MAX), None);
    let mut rows = [1, 2, 3];
    let mut view = IndexedMut::<Offset<u8>, _>::try_associate(&mut rows).unwrap();
    let mut keys = view.indices();
    assert_eq!(keys.next().unwrap().raw(), 0);
    let copy = keys.clone();
    assert_eq!(keys.next_back().unwrap().raw(), 2);
    assert_eq!(copy.count(), 2);
    let mut w = view.window_mut(Offset::new(1)..).unwrap();
    assert_eq!(w.iter_enumerated_mut().next_back().unwrap().0.raw(), 2);
    assert!(format!("{w:?}").contains("1..3"));
    assert_eq!(rows[1], 2);
    assert_eq!(keys.next().unwrap().raw(), 1);
}

#[cfg(feature = "zerocopy-0_8")]
#[test]
fn native_bytes() {
    use sety::{CoreSpanOf, Quantity, Rate};
    use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

    fn writable<T: KnownLayout + Immutable + IntoBytes>() {}
    fn readable<T: KnownLayout + Immutable + IntoBytes + FromBytes>() {}
    fn unaligned<T: Unaligned>() {}
    readable::<Offset<f64>>();
    readable::<Rate<Byte, Bit, i64>>();
    readable::<Quantity<Byte, u128>>();
    writable::<CoreSpanOf<Offset<u32>>>();
    unaligned::<CoreSpanOf<Offset<u8>>>();
    unaligned::<Offset<i8>>();
    let span = CoreSpanOf::<Offset<u32>>::try_new(Offset::new(2)..Offset::new(5)).unwrap();
    assert_eq!(span.as_bytes(), [2u32, 5].as_bytes());

    assert_eq!(
        Offset::<i32>::read_from_bytes(&(-42i32).to_ne_bytes())
            .unwrap()
            .raw(),
        -42
    );
}

#[test]
fn temporary_views_preserve_the_slice_borrow() {
    use sety::index::Indexed;

    type View<'a> = Indexed<'a, Offset<usize>, i32>;
    let at = Offset::<usize>::new;
    let mut data = [4, 5, 6, 7];
    let row = View::associate(&data).get(at(1));
    let slice = View::associate(&data).as_slice();
    let window = View::associate(&data).window(at(1)..).unwrap();
    let mut iter = View::associate(&data).iter();

    let pairs = View::associate(&data)
        .window(at(2)..)
        .unwrap()
        .iter_enumerated();

    let (left, right) = View::associate(&data).split_at(at(2)).unwrap();
    assert_eq!(row, iter.nth(1));
    assert_eq!(window.as_slice(), &slice[1..]);
    assert_eq!(left.as_slice(), &slice[..2]);
    assert!(pairs.eq(right.iter_enumerated()));

    let entry = IndexedMut::<Offset<usize>, _>::associate(&mut data)
        .into_mut(at(1))
        .unwrap();

    *entry += 3;

    let mut tail = IndexedMut::<Offset<usize>, _>::associate(&mut data)
        .into_window(..)
        .unwrap();

    while tail.len().raw() > 1 {
        let next = at(tail.start().raw() + 1);
        tail = tail.into_window(next..).unwrap();
    }

    assert_eq!(tail.view().first_index(), Some(at(3)));
    tail.into_slice()[0] += 1;
    assert_eq!(data, [4, 8, 6, 8]);
}

#[test]
fn absolute_windows_check_both_endpoints_and_split_disjointly() {
    use sety::{
        Error,
        index::{Window, WindowMut},
    };

    let at = Offset::<u8>::new;
    let mut data = [1, 2, 3, 4];
    assert_eq!(Window::try_at(at(252), &data).unwrap_err(), Error::Overflow);

    assert_eq!(
        WindowMut::try_at(at(252), &mut data).unwrap_err(),
        Error::Overflow
    );

    let max = Offset::<usize>::new(usize::MAX);
    assert_eq!(Window::try_at(max, &data).unwrap_err(), Error::Overflow);
    assert!(Window::try_at(max, &data[..0]).unwrap().is_empty());

    if let Some(x) = (usize::MAX as u128).checked_add(1) {
        assert_eq!(
            Window::try_at(Offset::new(x), &data[..0]).unwrap_err(),
            Error::Overflow
        );
    }

    let mut window = WindowMut::try_at(at(251), &mut data).unwrap();
    assert_eq!(window.end(), at(255));
    assert!(window.split_at(at(250)).is_none());
    assert!(window.split_at_mut(at(250)).is_none());
    let middle = window.window(at(252)..at(254)).unwrap();
    assert!(middle.split_at(at(255)).is_none());

    for cut in 252..=254 {
        let (left, right) = middle.split_at(at(cut)).unwrap();
        assert_eq!(left.start(), at(252));
        assert_eq!(left.end(), at(cut));
        assert_eq!(right.start(), at(cut));
        assert_eq!(right.end(), at(254));
    }

    let (mut left, mut right) = window.split_at_mut(at(253)).unwrap();
    left[at(252)] = 9;
    right[at(253)] = 8;
    assert_eq!(left.last_index(), Some(at(252)));
    assert_eq!(right.first_index(), Some(at(253)));
    assert_eq!(data, [1, 9, 8, 4]);
}

#[test]
fn skip_across_the_largest_slice() {
    let mut entries = [(); usize::MAX];
    let mut view = IndexedMut::<Offset<usize>, _>::associate(&mut entries);
    let last = usize::MAX - 1;
    assert_eq!(view.iter_enumerated().count(), usize::MAX);
    assert_eq!(view.iter_enumerated().last().unwrap().0.raw(), last);
    assert_eq!(view.iter_enumerated().nth(last).unwrap().0.raw(), last);

    assert_eq!(
        view.iter_enumerated_mut().nth_back(last).unwrap().0.raw(),
        0
    );

    let mut pairs = view.iter_enumerated_mut();
    assert_eq!(pairs.nth(1).unwrap().0.raw(), 1);
    assert_eq!(pairs.nth_back(1).unwrap().0.raw(), last - 1);
    assert_eq!(pairs.len(), usize::MAX - 4);
    assert!(pairs.nth(usize::MAX).is_none());
    assert!(pairs.next_back().is_none());
}

#[test]
fn folds_resume_at_the_remaining_absolute_bounds() {
    use sety::index::WindowMut;
    let mut entries = [0; 9];
    let mut view = WindowMut::try_at(Offset::<u8>::new(246), &mut entries).unwrap();
    let mut keys = view.indices();
    assert_eq!(keys.try_fold(0, |_, k| (k.raw() < 247).then_some(1)), None);
    assert_eq!(keys.try_rfold(0, |_, k| (k.raw() > 253).then_some(1)), None);
    assert_eq!(keys.len(), 5);

    let order = keys.clone().fold(Vec::new(), |mut order, key| {
        order.push(key.raw());
        order
    });

    assert_eq!(order, [248, 249, 250, 251, 252]);
    let mut pairs = view.iter_enumerated_mut();
    assert_eq!(pairs.nth(1).unwrap().0.raw(), 247);
    assert_eq!(pairs.nth_back(1).unwrap().0.raw(), 253);
    pairs.rfold((), |(), (i, v)| *v = i.raw());
    assert!(keys.map(|k| k.raw()).eq(entries[2..7].iter().copied()));
    assert_eq!(entries, [0, 0, 248, 249, 250, 251, 252, 0, 0]);
}

#[test]
#[should_panic(expected = "index 340282366920938463463374607431768211455 outside view 4..6")]
fn wide_point_reports_the_original_coordinate() {
    let mut data = [0, 1];
    let mut view = sety::index::WindowMut::try_at(Offset::new(4u128), &mut data).unwrap();
    view[Offset::new(u128::MAX)] = 3;
}

#[test]
#[should_panic(expected = "selection outside view 4..6")]
fn invalid_custom_selector_reports_absolute_bounds() {
    struct Outside;

    impl SliceKey<Offset<u8>> for Outside {
        type Raw = usize;

        fn resolve(self, _: core::ops::Range<usize>) -> Option<usize> {
            Some(2)
        }
    }

    let view = sety::index::Window::try_at(Offset::new(4u8), &[1, 2]).unwrap();
    let _ = view[Outside];
}

#[test]
fn copyable_selectors_keep_the_same_absolute_coordinates() {
    use sety::index::Indexed;
    let data = [0, 1, 2, 3];
    let view = Indexed::<Offset<u8>, _>::try_associate(&data).unwrap();
    let a = Offset::new(1);
    let b = Offset::new(3);
    let bounds = core::range::Range::from(a..b);
    assert_eq!(view.get(bounds), Some(&data[1..3]));

    assert_eq!(
        view.get(core::range::RangeFrom::from(a..)),
        Some(&data[1..])
    );

    assert_eq!(
        view.get(sety::Span::try_from(bounds).unwrap()),
        Some(&data[1..3])
    );
}
