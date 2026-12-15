use sety::{
    CoreSpanOf, Frame, Position, Quantity,
    unit::{Bit, Byte},
};

struct File;

impl Frame for File {
    type Base = Bit;
}

type Offset<T> = Position<File, Byte, T>;
type Region<T> = CoreSpanOf<Offset<T>>;

#[test]
fn chunks_match_signed_positions_from_both_ends() {
    let at = Offset::<i8>::new;
    let region = Region::<i8>::try_new(at(i8::MIN)..at(i8::MAX)).unwrap();
    assert!(region.checked_chunks(Quantity::ZERO).is_none());

    for step in 1..=u8::MAX {
        let chunks = region.checked_chunks(Quantity::new(step)).unwrap();
        let expected: Vec<_> = (i8::MIN..i8::MAX).collect();

        let reference = expected.chunks(usize::from(step)).map(|chunk| {
            Region::<i8>::try_new(at(chunk[0])..at(chunk[chunk.len() - 1] + 1)).unwrap()
        });

        assert_eq!(chunks.len(), reference.len());
        assert_eq!(chunks.clone().count(), reference.len());
        assert!(chunks.clone().eq(reference.clone()));
        assert!(chunks.clone().rev().eq(reference.clone().rev()));

        for skip in [0, 1, 2, reference.len() / 2, reference.len(), usize::MAX] {
            let mut forward = chunks.clone();
            let mut backward = chunks.clone();
            let mut front = reference.clone();
            let mut back = reference.clone();
            assert_eq!(forward.nth(skip), front.nth(skip));
            assert_eq!(backward.nth_back(skip), back.nth_back(skip));
            assert_eq!(forward.next_back(), front.next_back());
            assert_eq!(backward.next(), back.next());
            assert!(forward.eq(front));
            assert!(backward.eq(back));
        }
    }
}

#[test]
fn exhausted_cursor_stays_at_the_boundary_reached() {
    let at = Offset::<i8>::new;
    let region = Region::<i8>::try_new(at(-4)..at(7)).unwrap();
    let mut positions = region.iter();
    assert_eq!(positions.nth(1), Some(at(-3)));
    assert_eq!(positions.next_back(), Some(at(6)));
    assert_eq!(positions.len(), 8);
    assert_eq!(positions.clone().last(), Some(at(5)));
    assert_eq!(positions.nth_back(usize::MAX), None);
    assert!(format!("{positions:?}").contains("(-2..-2)"));
    assert_eq!(positions.next(), None);
    let mut pieces = region.checked_chunks(Quantity::new(3)).unwrap();
    assert_eq!(pieces.next().unwrap().end(), at(-1));
    assert_eq!(pieces.nth_back(3), None);
    assert!(format!("{pieces:?}").contains("(-1..-1)"));
    assert_eq!(pieces.next(), None);

    let mut empty = Region::<i8>::empty_at(at(7))
        .checked_chunks(Quantity::ONE)
        .unwrap();

    assert_eq!(empty.next_back(), None);
    assert_eq!(empty.next(), None);
}

#[test]
fn wide_skips_do_not_truncate_or_increment_the_host_index() {
    let at = Offset::<i128>::new;
    let region = Region::<i128>::try_new(at(i128::MIN)..at(i128::MAX)).unwrap();
    let mut positions = region.iter();
    let skip = usize::MAX as i128;
    assert_eq!(positions.size_hint(), (usize::MAX, None));
    assert!(std::panic::catch_unwind(|| positions.clone().count()).is_err());
    assert_eq!(positions.nth(usize::MAX), Some(at(i128::MIN + skip)));

    assert_eq!(
        positions.nth_back(usize::MAX),
        Some(at(i128::MAX - 1 - skip))
    );

    let mut chunks = region.checked_chunks(Quantity::new(2)).unwrap();
    assert_eq!(chunks.size_hint(), (usize::MAX, None));
    assert!(std::panic::catch_unwind(|| chunks.clone().count()).is_err());

    assert_eq!(
        chunks.nth_back(usize::MAX).unwrap().start(),
        at(i128::MAX - 1 - 2 * skip)
    );

    assert_eq!(
        chunks.nth(usize::MAX).unwrap().start(),
        at(i128::MIN + 2 * skip)
    );

    let huge = region.checked_chunks(Quantity::new(u128::MAX)).unwrap();
    assert_eq!(huge.size_hint(), (1, Some(1)));
    assert_eq!(huge.clone().next_back(), Some(region));
    assert_eq!(huge.clone().nth_back(usize::MAX), None);
    assert_eq!(huge.last(), Some(region));
}

#[test]
fn folds_use_only_the_remaining_interval() {
    let at = Offset::<i8>::new;
    let span = Region::<i8>::try_new(at(i8::MIN)..at(i8::MAX)).unwrap();
    let mut positions = span.iter();
    positions.nth(11);
    positions.nth_back(7);
    let mut forward = Vec::new();
    positions.clone().for_each(|x| forward.push(x.raw()));
    let mut backward = Vec::new();
    positions.rev().for_each(|x| backward.push(x.raw()));
    assert!(forward.iter().copied().eq(-116..119));
    assert!(backward.into_iter().eq(forward.into_iter().rev()));

    for width in 1..=u8::MAX {
        let mut pieces = span.checked_chunks(Quantity::new(width)).unwrap();

        for _ in 0..3 {
            let expected = pieces.clone().collect::<Vec<_>>();
            let mut actual = Vec::new();
            pieces.clone().rev().for_each(|h| actual.push(h));
            assert!(actual.into_iter().eq(expected.iter().copied().rev()));
            pieces.next();
            pieces.next_back();
        }
    }
}
