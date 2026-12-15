#[test]
fn owner_operations() {
    assert_eq!(Guest::new(41).advance(Fixed::new(1)), Some(Guest::new(42)));
    assert_eq!(Guest::new(u64::MAX).advance(Fixed::new(1)), None);
    let p = Address::new(7u32);
    assert_eq!(end(p, Size::new(4)), Some(Address::new(11)));
    assert_eq!(end(p, Size::new(u32::MAX)), None);
    let size: Size<u64> = Size::new(41u16).into();
    assert_eq!(size.raw(), 41);
    assert!(Size::<u32>::try_from(Size::new(u64::MAX)).is_err());
    let x = Change::new(-1i64);
    assert_eq!(Cursor::new(5i64).checked_add(x), Some(Cursor::new(4)));
    let stride = Stride::new(4u64);
    assert_eq!(stride.checked_apply(Slots::new(3)), Some(Size::new(12u64)));
    let region = Region::try_new(p..Address::new(11u32)).unwrap();
    assert_eq!(region.len(), Size::new(4u32));
    let large: Region<u64> = region.into();
    assert_eq!(large.start(), Address::new(7u64));
}
