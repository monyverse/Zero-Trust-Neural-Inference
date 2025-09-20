use rand::RngCore;
use serde::{Serialize, Deserialize};

// Simple 64-bit prime field (not constant-time optimized; MVP only)
pub const MODULUS: u128 = 0xffff_ffff_ffff_ffff - 58; // pseudo-Mersenne-like placeholder

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct F(pub u128);

impl F {
    pub fn zero() -> Self { F(0) }
    pub fn one() -> Self { F(1) }
    pub fn new(x: u128) -> Self { F(x % MODULUS) }
    pub fn add(self, other: F) -> F { F::new(self.0 + other.0) }
    pub fn sub(self, other: F) -> F { F::new((self.0 + MODULUS) - other.0) }
    pub fn mul(self, other: F) -> F { F::new(self.0 * other.0 % MODULUS) }
    pub fn inv(self) -> Option<F> { mod_inv(self.0, MODULUS).map(F) }
}

pub fn random_f<R: RngCore>(rng: &mut R) -> F {
    let hi = rng.next_u64() as u128;
    let lo = rng.next_u64() as u128;
    F::new((hi << 64) ^ lo)
}

fn egcd(a: u128, b: u128) -> (i128, i128, u128) {
    if a == 0 { return (0, 1, b); }
    let (x, y, g) = egcd(b % a, a);
    (y as i128 - (b / a) as i128 * x as i128, x as i128, g)
}

fn mod_inv(a: u128, m: u128) -> Option<u128> {
    let (x, _y, g) = egcd(a % m, m);
    if g != 1 { return None; }
    let mut r = x % m as i128;
    if r < 0 { r += m as i128; }
    Some(r as u128)
}


