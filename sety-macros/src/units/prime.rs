//! Shared by the host evaluator and the target's const projection.
// The first twelve prime bases suffice for the full u64 domain.
// Widen products before reduction, including on 16-bit targets.
pub const fn is_prime(key: u64) -> bool {
    const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

    if key < 2 {
        return false;
    }

    let mut i = 0;

    while i < BASES.len() {
        let p = BASES[i];

        if key.is_multiple_of(p) {
            return key == p;
        }

        i += 1;
    }

    let n = key as u128;
    let shifts = (key - 1).trailing_zeros();
    i = 0;

    while i < BASES.len() {
        let mut e = (key - 1) >> shifts;
        let mut a = BASES[i] as u128;
        let mut x = 1;

        while e > 0 {
            if e & 1 == 1 {
                x = x * a % n
            }

            a = a * a % n;
            e >>= 1;
        }

        if x != 1 && x != n - 1 {
            let mut j = 1;

            while j < shifts && x != n - 1 {
                x = x * x % n;
                j += 1;
            }

            if x != n - 1 {
                return false;
            }
        }

        i += 1;
    }

    true
}

#[cfg(test)]
#[test]
fn literal_key_domain() {
    for k in [
        0,
        1,
        4,
        49,
        341_550_071_728_321,
        3_825_123_056_546_413_051,
        u64::MAX,
    ] {
        assert!(!is_prime(k));
    }

    for k in [2, 37, 41, 65_537, 18_446_744_073_709_551_557] {
        assert!(is_prime(k));
    }
}
