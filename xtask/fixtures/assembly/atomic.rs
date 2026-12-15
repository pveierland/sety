//! Match orderings and return values so both sides can use the same native
//! operation, including the cheaper instructions for discarded results.

use core::sync::atomic::{
    AtomicU64,
    Ordering::{AcqRel, Acquire, Relaxed, Release},
};

use sety::{Position, atomic::Atomic, unit::Byte};

use super::{ByteCount, Bytes, arithmetic::File};

type Cursor = Position<File, Byte, u64>;

#[unsafe(no_mangle)]
pub fn load_control(cell: &AtomicU64) -> u64 {
    cell.load(Acquire)
}

#[unsafe(no_mangle)]
pub fn load_atomic(cell: &Atomic<ByteCount>) -> ByteCount {
    cell.load(Acquire)
}

#[unsafe(no_mangle)]
pub fn store_control(cell: &AtomicU64, value: u64) {
    cell.store(value, Release)
}

#[unsafe(no_mangle)]
pub fn store_atomic(cell: &Atomic<ByteCount>, value: ByteCount) {
    cell.store(value, Release)
}

#[unsafe(no_mangle)]
pub fn cas_control(cell: &AtomicU64, old: u64, new: u64) -> Result<u64, u64> {
    cell.compare_exchange(old, new, AcqRel, Acquire)
}

#[unsafe(no_mangle)]
pub fn cas_atomic(cell: &Atomic<Cursor>, old: Cursor, new: Cursor) -> Result<Cursor, Cursor> {
    cell.compare_exchange(old, new, AcqRel, Acquire)
}

#[unsafe(no_mangle)]
pub fn update_control(cell: &AtomicU64, value: u64) -> u64 {
    cell.update(AcqRel, Acquire, |old| old.max(value))
}

#[unsafe(no_mangle)]
pub fn update_atomic(cell: &Atomic<ByteCount>, value: ByteCount) -> ByteCount {
    cell.update(AcqRel, Acquire, |old| old.max(value))
}

#[unsafe(no_mangle)]
pub fn try_update_control(cell: &AtomicU64, delta: u64) -> Result<u64, u64> {
    cell.try_update(AcqRel, Acquire, |old| old.checked_sub(delta))
}

#[unsafe(no_mangle)]
pub fn try_update_atomic(
    cell: &Atomic<ByteCount>,
    delta: ByteCount,
) -> Result<ByteCount, ByteCount> {
    cell.try_update(AcqRel, Acquire, |old| old.checked_sub(delta))
}

#[unsafe(no_mangle)]
pub fn checked_control(cell: &AtomicU64, delta: u64) -> Result<u64, u64> {
    cell.try_update(AcqRel, Acquire, |old| old.checked_add(delta))
}

#[unsafe(no_mangle)]
pub fn checked_atomic(cell: &Atomic<Cursor>, delta: Bytes<u64>) -> Result<Cursor, Cursor> {
    cell.try_fetch_add(delta, AcqRel, Acquire)
}

#[unsafe(no_mangle)]
pub fn saturating_control(cell: &AtomicU64, delta: u64) -> u64 {
    cell.update(AcqRel, Relaxed, |old| old.saturating_add(delta))
}

#[unsafe(no_mangle)]
pub fn saturating_atomic(cell: &Atomic<Cursor>, delta: Bytes<u64>) -> Cursor {
    cell.saturating_fetch_add(delta, AcqRel)
}

#[unsafe(no_mangle)]
pub fn wrapping_control(cell: &AtomicU64, delta: u64) -> u64 {
    cell.fetch_add(delta, Relaxed)
}

#[unsafe(no_mangle)]
pub fn wrapping_atomic(cell: &Atomic<Cursor>, delta: Bytes<u64>) -> Cursor {
    cell.wrapping_fetch_add(delta, Relaxed)
}

#[unsafe(no_mangle)]
pub fn discard_wrap_control(cell: &AtomicU64, delta: u64) {
    cell.fetch_sub(delta, Relaxed);
}

#[unsafe(no_mangle)]
pub fn discard_wrap_atomic(cell: &Atomic<ByteCount>, delta: ByteCount) {
    cell.wrapping_sub(delta, Relaxed)
}

#[unsafe(no_mangle)]
pub fn discard_sat_control(cell: &AtomicU64, delta: u64) {
    cell.update(Release, Relaxed, |old| old.saturating_sub(delta));
}

#[unsafe(no_mangle)]
pub fn discard_sat_atomic(cell: &Atomic<ByteCount>, delta: ByteCount) {
    cell.saturating_sub(delta, Release)
}
