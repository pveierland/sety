#![cfg_attr(sety_nightly, feature(const_trait_impl))]
use sety::{
    Element, Error, Span,
    index::{Indexed, IndexedMut, SliceExt, SliceKey},
};

pub struct Document(pub u32);

#[sety::quantity(unit = Element<Document>)]
pub struct DocCount(usize);

#[sety::position(delta = DocCount, index(element = Document), frame = Self)]
pub struct DocIndex(usize);

#[sety::span(index(element = Document))]
pub struct DocRange(Span<DocIndex>);

#[sety::position(frame = DocIndex, delta = DocCount)]
pub struct Other(usize);

#[sety::span]
pub struct OtherRange(Span<Other>);

#[sety::quantity(unit = Element<Document>, repr = unsigned_int)]
pub struct Count<T = usize>(T);

#[sety::position(frame = DocIndex,delta = Count<T>,index(element = Document), repr = unsigned_int)]
pub struct Row<T = usize>(T);

#[sety::span(index(element = Document), repr = unsigned_int)]
pub struct Rows<T = usize>(Span<Row<T>>);

fn interval(a: usize, b: usize) -> DocRange {
    DocRange::try_new(DocIndex::new(a)..DocIndex::new(b)).unwrap()
}

#[test]
fn storage_and_keys() {
    fn marker<T: Send + Sync + Unpin>() {}
    marker::<Element<std::rc::Rc<Document>>>();
    let mut rows = [Document(5), Document(7), Document(11), Document(13)];
    let i = DocIndex::new;
    let r = interval(1, 3);
    rows[i(0)].0 += 1;
    rows[r][0].0 = 9;
    let docs = rows.indexed::<DocIndex>();
    let copy = docs;

    assert_eq!(
        std::mem::size_of_val(&copy),
        std::mem::size_of::<&[Document]>()
    );

    assert_eq!(docs.len().raw(), 4);
    assert_eq!(docs[i(0)].0, 6);
    assert_eq!(docs.get(i(1)).unwrap().0, 9);
    assert_eq!(docs[r][1].0, 11);
    assert_eq!(docs.get(r).unwrap().len(), 2);
    assert_eq!(docs[i(1)..i(3)].len(), 2);
    assert_eq!(docs[..i(2)].len(), 2);
    assert_eq!(docs[i(2)..].len(), 2);
    assert_eq!(docs[..].len(), 4);
    assert!(docs.get(i(4)).is_none());
    assert!(docs.get(i(3)..i(2)).is_none());
    assert!(docs.get(interval(3, 5)).is_none());

    let foreign = rows.indexed::<Other>();
    let h = OtherRange::from_core(r.into_core());
    assert_eq!(foreign[h].len(), 2);
    type Core = sety::Position<DocIndex, Element<Document>, usize>;
    assert_eq!(rows.indexed::<Core>()[r.into_core()].len(), 2);

    for a in 0..=4 {
        for b in a..=4 {
            let w = docs.window(i(a)..i(b)).unwrap();

            for c in 0..=5 {
                for d in 0..=5 {
                    let legal = a <= c && c <= d && d <= b;
                    let sub = w.window(i(c)..i(d));
                    assert_eq!(sub.is_some(), legal);
                    assert_eq!(w.get(i(c)..i(d)).is_some(), legal);

                    if let Some(sub) = sub {
                        assert_eq!(
                            sub.indices().map(|k| k.raw()).collect::<Vec<_>>(),
                            (c..d).collect::<Vec<_>>()
                        );

                        assert!(std::ptr::eq(sub.as_slice(), &rows[c..d]));
                    }
                }
            }
        }
    }

    let scores = Indexed::<DocIndex, _>::associate(&[2, 3, 5, 7]);
    let names = [String::from("row")];
    let refs = [&names[0][..]];
    assert_eq!(Indexed::<DocIndex, _>::associate(&refs)[i(0)], "row");
    let w = docs.window(r).unwrap();
    assert_eq!((w.start().raw(), w.end().raw(), w.len().raw()), (1, 3, 2));
    assert_eq!(w.first_index().unwrap().raw(), 1);
    assert_eq!(w.last_index().unwrap().raw(), 2);
    assert!(w.get(i(0)).is_none() && w.get(i(3)).is_none());
    assert!(w.window(..i(0)).is_none() && w.window(i(4)..i(4)).is_none());
    assert_eq!(w.window(i(2)..).unwrap()[i(2)].0, 11);
    assert_eq!(w.window(..).unwrap().start().raw(), 1);

    assert_eq!(
        w.iter_enumerated()
            .rev()
            .map(|(k, d)| scores[k] * d.0)
            .collect::<Vec<_>>(),
        [55, 27]
    );

    let empty = w.window(i(3)..).unwrap();
    assert!(empty.is_empty() && empty.last_index().is_none() && empty.first_index().is_none());
    assert_eq!((empty.start().raw(), empty.end().raw()), (3, 3));
    assert!(empty.get(i(3)..i(3)).unwrap().is_empty());

    let mut docs = rows.indexed_mut::<DocIndex>();

    for doc in &mut docs {
        doc.0 += 1;
    }

    for k in docs.indices() {
        docs[k].0 += 1;
    }

    docs.get_mut(r).unwrap()[0].0 = 40;
    let mut sub = docs.window_mut(r).unwrap();
    sub.window_mut(i(2)..).unwrap()[i(2)].0 = 50;

    for (k, d) in sub.iter_enumerated_mut() {
        d.0 += k.raw() as u32;
    }

    assert_eq!((rows[i(1)].0, rows[i(2)].0), (41, 52));
    let mut side = [1, 2, 3];
    IndexedMut::<DocIndex, _>::associate(&mut side)[r].fill(4);
    assert_eq!(side, [1, 4, 4]);
}

#[test]
fn width_and_bounds() {
    let mut v: Vec<Document> = (0..256).map(Document).collect();
    let i = Row::<u8>::new;
    v.as_mut_slice()[i(255)].0 = 73;
    assert_eq!(v.as_slice()[i(255)].0, 73);
    assert!(matches!(v.try_indexed::<Row<u8>>(), Err(Error::Overflow)));

    assert!(matches!(
        Indexed::<Row<u8>, _>::try_associate(&[(); 256]),
        Err(Error::Overflow)
    ));

    let h = Rows::<u8>::try_new(i(253)..i(255)).unwrap();
    v.as_mut_slice()[h][0].0 = 80;
    let mut docs = v[..255].try_indexed_mut::<Row<u8>>().unwrap();
    assert_eq!(docs.get_mut(h).unwrap()[0].0, 80);
    assert_eq!(docs.end().raw(), 255);
    assert_eq!(docs.indices().nth(254).unwrap().raw(), 254);
    assert_eq!(docs.indices().nth_back(254).unwrap().raw(), 0);
    assert!(docs.indices().nth(usize::MAX).is_none());
    let mut it = docs.indices();
    assert_eq!(it.next().unwrap().raw(), 0);
    assert_eq!(it.next_back().unwrap().raw(), 254);
    assert_eq!(it.len(), 253);
    let wide = v.try_indexed::<Row<u128>>().unwrap();
    assert_eq!(it.next().unwrap().raw(), 1);
    let big = Row::<u128>::new(1 << 100);
    assert!(wide.get(big).is_none());
    assert!(wide.window(..big).is_none());
    assert_eq!(wide.indices().count(), 256);
    struct Bad;

    impl SliceKey<DocIndex> for Bad {
        type Raw = usize;

        fn resolve(self, _: std::ops::Range<usize>) -> Option<usize> {
            Some(usize::MAX)
        }
    }

    assert!(v.indexed::<DocIndex>().get(Bad).is_none());
}

#[test]
#[should_panic]
fn no_native_truncation() {
    let rows = [Document(1)];
    let _ = rows[Row::<u128>::new(1 << 100)].0;
}

#[test]
#[should_panic]
fn window_rejects_parent_row() {
    let rows = [Document(1), Document(2)];
    let docs = rows.indexed::<DocIndex>();
    let _ = docs.window(interval(1, 2)).unwrap()[DocIndex::new(0)].0;
}

#[cfg(feature = "alloc")]
#[test]
fn owned() {
    use sety::index::IndexTable;
    let v: Vec<_> = (0..256).map(Document).collect();
    let (ptr, cap) = (v.as_ptr(), v.capacity());
    let err = IndexTable::<Row<u8>, _>::try_from_vec(v).err().unwrap();
    assert_eq!(err.error(), Error::Overflow);
    let v = err.into_vec();
    assert_eq!((v.as_ptr(), v.capacity(), v.len()), (ptr, cap, 256));
    let mut t = IndexTable::<DocIndex, _>::from_vec(v);
    let k = DocIndex::new(7);
    t.view_mut()[k].0 = 42;
    assert_eq!(t.view().get(k).unwrap().0, 42);
    assert_eq!(t.window(interval(7, 9)).unwrap()[k].0, 42);
    let v = t.into_vec();
    assert_eq!((v.as_ptr(), v.capacity(), v[k.raw()].0), (ptr, cap, 42));
}

#[test]
fn generic_access_without_model_bounds() {
    fn count<I, T: 'static>(s: &[T]) -> Result<sety::value::ExtentOf<I>, Error>
    where
        I: sety::value::IntPosition<
                Unit: sety::ElementUnit<Element = T>,
                Scalar: sety::UnsignedInt,
            >,
    {
        let v = s.try_indexed::<I>()?;

        for k in v.indices() {
            assert!(v.get(k).is_some());
        }

        Ok(v.len())
    }

    let s = [Document(0), Document(1)];
    assert_eq!(count::<Row<u64>, _>(&s).unwrap().raw(), 2);
    assert_eq!(count::<Row<u8>, _>(&s).unwrap().raw(), 2);
    assert_eq!(count::<DocIndex, _>(&s).unwrap().raw(), 2);
}

#[test]
fn largest_zero_sized_domain_and_empty_cursor() {
    let rows = [(); usize::MAX];
    let view = Indexed::<DocIndex, _>::associate(&rows);
    let end = DocIndex::new(usize::MAX);
    let last = DocIndex::new(usize::MAX - 1);
    assert_eq!(view.indices().len(), usize::MAX);

    assert_eq!(
        view.indices().nth(usize::MAX - 1).unwrap().raw(),
        last.raw()
    );

    assert!(view.get(end).is_none());
    assert_eq!(view.window(last..).unwrap().len().raw(), 1);
    let cursor = view.window(end..end).unwrap();
    assert_eq!(cursor.start().raw(), usize::MAX);
    assert!(cursor.window(..).unwrap().is_empty());
}

#[test]
fn bad_range_cannot_escape_a_window() {
    struct Past;

    impl SliceKey<DocIndex> for Past {
        type Raw = ::core::ops::Range<usize>;

        fn resolve(self, _: Self::Raw) -> Option<Self::Raw> {
            Some(0..2)
        }
    }

    let mut rows = [Document(1), Document(2)];
    let mut v = rows.indexed_mut::<DocIndex>();
    let mut w = v.window_mut(interval(0, 1)).unwrap();
    assert!(w.get_mut(Past).is_none());
    assert!(w.window_mut(Past).is_none());
    assert_eq!(rows[1].0, 2);
}

#[test]
fn domain_element_unit() {
    #[sety::unit(element = Document)]
    struct Record;

    #[sety::quantity(unit = Record)]
    struct Records(usize);

    #[sety::position(frame = Self, delta = Records, index(element = Document))]
    struct Key(usize);

    let data = [Document(8)];
    let docs = data.indexed::<Key>();
    assert_eq!(docs.len().raw(), 1);
    assert_eq!(docs[Key::new(0)].0, data[Key::new(0)].0);
}

#[test]
#[should_panic(expected = "index 1..4 outside view 2..4")]
fn nominal_span_reports_absolute_bounds() {
    let rows = [1; 4];

    let window = Indexed::<DocIndex, _>::associate(&rows)
        .window(interval(2, 4))
        .unwrap();

    let _ = &window[interval(1, 4)];
}

#[test]
#[should_panic(expected = "index out of bounds: the len is 1 but the index is 7")]
fn native_point_uses_slice_diagnostics() {
    let rows = [Document(0)];
    let _ = &rows[DocIndex::new(7)];
}

#[test]
fn bounds_preserve_absolute_endpoints() {
    let at = DocIndex::new;
    let mut data = [Document(0), Document(1), Document(2)];
    let mut view = data.indexed_mut::<DocIndex>();
    assert_eq!(view.bounds(), at(0)..at(3));
    assert_eq!(view.view().bounds(), view.bounds());
    let mut tail = view.window_mut(at(1)..).unwrap();
    assert_eq!(tail.bounds(), at(1)..at(3));
    let cursor = tail.window_mut(at(3)..).unwrap();
    assert_eq!(cursor.bounds(), at(3)..at(3));
    let view = tail.view();

    let selected = view
        .window(core::range::Range::from(view.bounds()))
        .unwrap();

    assert_eq!(selected.bounds(), view.bounds());
    assert_eq!(selected.as_slice().as_ptr(), view.as_slice().as_ptr());

    #[cfg(feature = "alloc")]
    {
        let table = sety::index::IndexTable::<DocIndex, _>::from_vec(Vec::from(data));
        assert_eq!(table.bounds(), at(0)..at(3));
    }
}
