//! Consumer examples from Casita's layout, fetch, admission and verified
//! read paths. Sety owns the arithmetic, the caller owns policy and identity.
#![cfg_attr(sety_nightly, feature(const_trait_impl))]
use sety::{
    Position, Quantity as Q, RangeExt, Rate,
    Rounding::{Ceil, Floor},
    Span,
    unit::{Bit, Byte, Per, Product},
};

#[sety::unit]
struct Entry;

#[sety::unit]
struct Boundary;

#[sety::unit]
struct Shard;

#[sety::unit]
struct Packet;

#[sety::unit]
struct Block;

#[sety::unit]
struct Grant;

#[sety::unit]
struct Root;

type Bytes = Q<Byte, u64>;
type MapCost = Q<Per<Byte, Shard>, u64>;

fn layout(entries: u64, average: u64, target: u64, boundary: u64) -> Option<(u64, u64)> {
    if average == 0 || target == 0 {
        return None;
    }

    let records = Rate::<Byte, Entry, u128>::new(average.into());
    let total = records.checked_apply(Q::new(entries))?;

    let shards =
        Rate::<Byte, Shard, u128>::new(target.into()).checked_inverse::<u64>(total, Ceil)?;

    let boundary_cost = Rate::<Byte, Boundary, u64>::new(boundary);
    let keys = boundary_cost.checked_compose(Rate::<Boundary, Shard, u8>::new(2))?;
    let per_shard = keys.into_quantity().checked_add(MapCost::new(64))?;
    let references = Rate::<Byte, Shard, u64>::from_quantity(per_shard).checked_apply(shards)?;
    let header = Bytes::new(64);
    Some((shards.raw(), references.checked_add(header)?.raw()))
}

#[test]
fn routing_map_counts_the_header_once() {
    type Via = Product<Per<Byte, Boundary>, Per<Boundary, Shard>>;
    let planner: Q<Via, u64> = MapCost::new(320);
    assert_eq!(planner.raw(), 320);
    assert_eq!(layout(43_656, 256, 256, 128), Some((43_656, 13_969_984)));
    assert_eq!(layout(0, 1, 1, 0), Some((0, 64)));
    assert_eq!(layout(1, 0, 1, 1), None);
    assert_eq!(layout(1, 1, 0, 1), None);
    assert_eq!(layout(u64::MAX / 64, 1, 1, 0), None);
    assert_eq!(layout(1, 1, 1, u64::MAX), None);

    for n in [0, 1, 127, 1024, 43_656, 1 << 34, u64::MAX] {
        for avg in [1, 2, 128, 256, 1000, u64::MAX] {
            for target in [1, 3, 256, 1 << 20, u64::MAX] {
                for key in 0..=256 {
                    let count = (u128::from(n) * u128::from(avg)).div_ceil(u128::from(target));

                    let expected = u64::try_from(count).ok().and_then(|shards| {
                        let bytes = count * u128::from(64 + 2 * key) + 64;
                        Some((shards, u64::try_from(bytes).ok()?))
                    });

                    assert_eq!(layout(n, avg, target, key), expected);
                }
            }
        }
    }
}

struct Payload(Bytes);
struct Wire(Bytes);

fn framed(Payload(payload): Payload) -> Option<Wire> {
    let packets = Rate::<Byte, Packet, u64>::new(65_515).checked_inverse::<u64>(payload, Ceil)?;
    let overhead = Rate::<Byte, Packet, u64>::new(5).checked_apply(packets)?;

    Some(Wire(
        payload.checked_add(overhead)?.checked_add(Bytes::new(4))?,
    ))
}

#[test]
fn sideband_accounts_for_the_flush_and_each_packet() {
    for (payload, wire) in [(0, 4), (1, 10), (65_515, 65_524), (65_516, 65_530)] {
        assert_eq!(framed(Payload(Bytes::new(payload))).unwrap().0.raw(), wire);
    }

    assert!(framed(Payload(Bytes::MAX)).is_none());
}

#[test]
fn pool_before_rounding_only_for_shared_pages() {
    let entries = Rate::<Entry, Root, u64>::new(1025);
    let capacity = Rate::<Entry, Block, u64>::new(1024);
    let roots = Q::<Root, u32>::new(3);

    let allocated = capacity
        .checked_inverse::<u64>(entries.checked_apply(roots).unwrap(), Ceil)
        .unwrap();

    let per_root = capacity
        .checked_inverse::<u64>(entries.amount_per_one(), Ceil)
        .unwrap();

    let dedicated = Rate::<Block, Root, u64>::from_amount_per_one(per_root)
        .checked_apply(roots)
        .unwrap();

    assert_eq!((allocated.raw(), dedicated.raw()), (4, 6));
    let footer = Rate::<Byte, Block, u64>::new(32);
    assert_eq!(footer.checked_apply(per_root).unwrap().raw(), 64);
}

#[test]
fn the_caller_sets_minimum_and_maximum_grants() {
    let chunk = Rate::<Byte, Grant, u64>::new(64 * 1024);

    let admit = |bytes| {
        chunk
            .checked_inverse::<u64>(Bytes::new(bytes), Ceil)
            .unwrap()
            .max(Q::ONE)
            .min(Q::new(7))
    };

    assert_eq!(admit(0).raw(), 1);
    assert_eq!(admit(65536).raw(), 1);
    assert_eq!(admit(65537).raw(), 2);
    assert_eq!(admit(u64::MAX).raw(), 7);
}

struct Pack;

impl sety::Frame for Pack {
    type Base = Bit;
}

type Offset = Position<Pack, Byte, u64>;
type Region = Span<Offset>;

fn proof_region(size: Offset, edit: Region, block: Bytes) -> Option<Region> {
    if edit.end() > size || block.is_zero() {
        return None;
    }

    if edit.is_empty() {
        return Some(edit);
    }

    let lo = edit.start().checked_align(block, Floor)?;

    let hi = edit
        .end()
        .checked_align(block, Ceil)
        .unwrap_or(size)
        .min(size);

    Region::try_new(lo..hi).ok()
}

#[test]
fn short_reads_and_edit_coverage_keep_the_original_coordinates() {
    let off = Offset::new;
    let block = Bytes::new(4);
    let empty = Region::empty_at(off(3));
    assert_eq!(proof_region(off(9), empty, block), Some(empty));
    let last = Region::try_new(off(u64::MAX - 2)..Offset::MAX).unwrap();

    assert_eq!(
        proof_region(Offset::MAX, last, block).unwrap().end(),
        Offset::MAX
    );

    let start = off(1u64 << 42);
    let available = start.checked_range(Bytes::new(5)).unwrap();

    let frame_a = available
        .try_span()
        .unwrap()
        .split_at_offset(Bytes::new(2))
        .unwrap()
        .0;

    let frame_b =
        Region::try_from_start_len(start.checked_add(Bytes::new(3)).unwrap(), Bytes::new(2))
            .unwrap();

    let cover = frame_a.hull(frame_b);
    assert_eq!(cover.raw_range(), available.try_span().unwrap().raw_range());
    assert_eq!(cover.relative_range(frame_b), Some(3..5));
    let data = b"abcd";
    assert!(data.get(cover.relative_range(frame_b).unwrap()).is_none());
    assert!(Offset::MAX.checked_range(Bytes::ONE).is_none());
}

// A failed read must preserve the caller's cursor, even when computing the
// requested endpoint overflows. Successful reads borrow the original bytes.
mod binary {
    use sety::{index::Indexed, unit::Byte};

    #[sety::quantity(unit = Byte)]
    struct ByteCount(usize);

    #[sety::position(frame = Self, delta = ByteCount)]
    struct Cursor(usize);

    fn read<'a>(
        input: Indexed<'a, Cursor, u8>,
        cursor: &mut Cursor,
        size: ByteCount,
    ) -> Option<&'a [u8]> {
        let end = cursor.checked_add(size)?;
        let bytes = input.get(*cursor..end)?;
        *cursor = end;
        Some(bytes)
    }

    #[test]
    fn read_length_prefixed_record() {
        let bytes = b"\x03\0\0\0\0\0\0\0abc";
        let input = Indexed::associate(bytes);
        let mut cursor = Cursor::ORIGIN;
        let prefix = read(input, &mut cursor, ByteCount::new(8)).unwrap();
        let size = u64::from_le_bytes(prefix.try_into().unwrap());
        let size = ByteCount::new(usize::try_from(size).unwrap());

        assert_eq!(read(input, &mut cursor, ByteCount::MAX), None);
        assert_eq!(read(input, &mut cursor, ByteCount::new(4)), None);
        assert_eq!(cursor.raw(), 8);
        let payload = read(input, &mut cursor, size).unwrap();
        assert!(core::ptr::eq(payload, &bytes[8..]));
        assert_eq!(cursor, input.end());

        assert_eq!(
            read(input, &mut cursor, ByteCount::ZERO),
            Some(&bytes[11..])
        );

        assert_eq!(read(input, &mut cursor, ByteCount::ONE), None);
        assert_eq!(cursor, input.end());
    }
}
