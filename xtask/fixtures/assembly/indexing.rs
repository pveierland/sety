use sety::{Position, index::Indexed, unit::Byte};

use super::arithmetic::File;

type Offset<T> = Position<File, Byte, T>;

#[unsafe(no_mangle)]
pub fn get_control(bytes: &[u8], offset: usize) -> Option<u8> {
    bytes.get(offset).copied()
}

#[unsafe(no_mangle)]
pub fn get_indexed(bytes: &[u8], offset: Offset<usize>) -> Option<u8> {
    Indexed::associate(bytes).get(offset).copied()
}

#[unsafe(no_mangle)]
pub fn iter_control(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .fold(0usize, |sum, &b| sum.wrapping_add(b as usize))
}

#[unsafe(no_mangle)]
pub fn iter_indexed(bytes: &[u8]) -> usize {
    Indexed::<Offset<usize>, _>::associate(bytes)
        .iter()
        .fold(0usize, |sum, &b| sum.wrapping_add(b as usize))
}

#[unsafe(no_mangle)]
pub fn indices_control(bytes: &[u8]) -> usize {
    (0..bytes.len()).fold(0usize, |sum, index| sum.wrapping_add(bytes[index] as usize))
}

#[unsafe(no_mangle)]
pub fn indices_indexed(bytes: &[u8]) -> usize {
    let view = Indexed::<Offset<usize>, _>::associate(bytes);

    view.indices()
        .fold(0usize, |sum, index| sum.wrapping_add(view[index] as usize))
}

// Both paths must reject an unrepresentable exclusive endpoint. Consume
// both halves of each pair so the compiler cannot drop either traversal.
#[unsafe(no_mangle)]
pub fn enumerated_control(bytes: &[u8]) -> Option<u32> {
    u32::try_from(bytes.len()).ok()?;

    Some(bytes.iter().enumerate().fold(0u32, |sum, (index, &b)| {
        sum.wrapping_add(index as u32 ^ u32::from(b))
    }))
}

#[unsafe(no_mangle)]
pub fn enumerated_indexed(bytes: &[u8]) -> Option<u32> {
    let view = Indexed::<Offset<u32>, _>::try_associate(bytes).ok()?;

    Some(view.iter_enumerated().fold(0u32, |sum, (index, &b)| {
        sum.wrapping_add(index.raw() ^ u32::from(b))
    }))
}
