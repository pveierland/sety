//! Concrete declaration evaluator. All terms were validated by the parser.
use super::prime;
use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};
use std::collections::BTreeMap;

pub type Map = BTreeMap<u64, BigInt>;
pub type Terms = [(u64, BigInt)];

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }

    a
}

fn ratio(terms: &Terms) -> Option<(u128, u128)> {
    let (mut a, mut b) = (1u128, 1u128);

    for (x, e) in terms {
        if *x == 1 || e.is_zero() {
            continue;
        }

        let y = (*x as u128).checked_pow(e.abs().to_u32()?)?;

        if e.is_positive() {
            let g = gcd(b, y);
            a = a.checked_mul(y / g)?;
            b /= g;
        } else {
            let g = gcd(a, y);
            b = b.checked_mul(y / g)?;
            a /= g;
        }
    }

    Some((a, b))
}

// Only the declaration's u64 terms enter this routine, never an arbitrary
// precision accumulator. Small catalog factors are handled before any of
// this work. Use bounded batches of Brent's rho algorithm for large
// composite literals. A failed batch can only cost time, never change the map.
fn split_literal(n: u64) -> u64 {
    let root = n.isqrt();

    if root * root == n {
        return root;
    }

    if n > u32::MAX as u64 {
        for offset in 1..=8u128 {
            let advance = |x: u64| ((x as u128 * x as u128 + offset) % n as u128) as u64;
            let mut next = 2;

            for shift in 0..18 {
                let anchor = next;
                let steps = 1usize << shift;

                for _ in 0..steps {
                    next = advance(next);
                }

                let batch = steps.min(64);

                for _ in 0..steps / batch {
                    let mut product = 1u128;

                    for _ in 0..batch {
                        next = advance(next);
                        product = product * anchor.abs_diff(next) as u128 % n as u128;
                    }

                    let divisor = gcd(product, n as u128) as u64;

                    if divisor > 1 && divisor < n {
                        return divisor;
                    }

                    if divisor == n {
                        break;
                    }
                }
            }
        }
    }

    // Exhaustive fallback for composites with all factors above 37.
    let mut d = 41;

    while d <= root {
        if n.is_multiple_of(d) {
            return d;
        }

        d += 2;
    }

    unreachable!("checked composite literal")
}

fn record_large(n: u64, e: &BigInt, map: &mut Map) {
    if prime::is_prime(n) {
        *map.entry(n).or_default() += e;
    } else {
        let d = split_literal(n);

        if d == n / d {
            record_large(d, &(e << 1usize), map);
        } else {
            record_large(d, e, map);
            record_large(n / d, e, map);
        }
    }
}

fn record(mut n: u64, e: &BigInt, map: &mut Map) {
    if n == 1 || e.is_zero() {
        return;
    }

    for d in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n.is_multiple_of(d) {
            let slot = map.entry(d).or_default();

            while n.is_multiple_of(d) {
                *slot += e;
                n /= d;
            }

            if n == 1 {
                return;
            }
        }
    }

    record_large(n, e, map);
}

fn sparse(terms: &Terms) -> Map {
    let mut map = Map::new();

    // Cancel repeated literal bases before decomposing their contributions.
    // The common one-ratio case needs no second allocation.
    if terms.len() <= 2 {
        for (n, e) in terms {
            record(*n, e, &mut map);
        }
    } else {
        let mut combined = Map::new();

        for (n, e) in terms {
            *combined.entry(*n).or_default() += e;
        }

        for (n, e) in combined {
            record(n, &e, &mut map);
        }
    }

    map.retain(|_, v| !v.is_zero());
    map
}

pub fn hybrid(terms: &Terms) -> Map {
    if let Some((n, d)) = ratio(terms)
        && n <= u32::MAX as u128
        && d <= u32::MAX as u128
    {
        return sparse(&[(n as u64, 1.into()), (d as u64, (-1).into())]);
    }

    sparse(terms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_width_literal_terms() {
        // Distinct large scale terms, a repeated scale and an entire
        // cancelled tick. Compare the complete map before projection.
        let a = 4_294_967_291u64;

        let b = 4_294_967_279u64;
        let x = a * b;
        let y = a * a;
        let terms = [(x, 3.into()), (y, (-2).into()), (x, (-1).into())];
        assert_eq!(hybrid(&terms), Map::from([(a, (-2).into()), (b, 2.into())]));
        assert!(hybrid(&[(x, 5.into()), (x, (-5).into())]).is_empty());
    }

    #[test]
    fn crossing() {
        let huge = [
            (7, 1000.into()),
            (49, (-500).into()),
            (8, 1.into()),
            (10, (-1).into()),
        ];

        assert_eq!(ratio(&huge), None);
        assert_eq!(hybrid(&huge), sparse(&[(4, 1.into()), (5, (-1).into())]));
        let e = BigInt::from(1) << 200usize;
        assert!(hybrid(&[(2, e.clone()), (2, -e)]).is_empty());

        assert_eq!(
            ratio(&[(2, 127.into()), (2, (-127).into()), (10, (-1).into())]),
            Some((1, 10))
        );
    }
}
