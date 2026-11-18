//! # Math Utilities
//! Utilities related to maths / numbers used within the compiler.

pub fn gcd(mut a: u128, mut b: u128) -> u128 {
    match 0 {
        _ if a == 0 => return b,
        _ if b == 0 => return a,
        _ => {}
    };

    let i = a.trailing_zeros();
    a >>= i;

    let j = b.trailing_zeros();
    b >>= j;

    let min_zeroes = i.min(j);

    loop {
        if a > b {
            (a, b) = (b, a);
        }

        b -= a;

        if b == 0 {
            return a << min_zeroes;
        }

        b >>= b.trailing_zeros();
    }
}
