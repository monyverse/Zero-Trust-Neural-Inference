use rand::RngCore;
use serde::{Serialize, Deserialize};

// Simple 64-bit prime field (not constant-time optimized; MVP only)
pub const MODULUS: u128 = 0xffff_ffff_ffff_ffff - 58; // pseudo-Mersenne-like placeholder

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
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

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn test_field_basic_operations() {
        let a = F::new(5);
        let b = F::new(3);
        
        assert_eq!(a.add(b), F::new(8));
        assert_eq!(a.sub(b), F::new(2));
        assert_eq!(a.mul(b), F::new(15));
    }

    #[test]
    fn test_field_additive_identity() {
        let a = F::new(42);
        let zero = F::zero();
        
        assert_eq!(a.add(zero), a);
        assert_eq!(zero.add(a), a);
    }

    #[test]
    fn test_field_multiplicative_identity() {
        let a = F::new(42);
        let one = F::one();
        
        assert_eq!(a.mul(one), a);
        assert_eq!(one.mul(a), a);
    }

    #[test]
    fn test_field_subtraction() {
        let a = F::new(3);
        let b = F::new(5);
        
        // 3 - 5 should wrap around in the field
        let result = a.sub(b);
        assert_eq!(result.add(b), a);
    }

    #[test]
    fn test_field_multiplication_distributive() {
        let a = F::new(7);
        let b = F::new(11);
        let c = F::new(13);
        
        // a * (b + c) = a * b + a * c
        let left = a.mul(b.add(c));
        let right = a.mul(b).add(a.mul(c));
        assert_eq!(left, right);
    }

    #[test]
    fn test_field_inverse() {
        let a = F::new(17);
        let inv_a = a.inv().expect("17 should have an inverse");
        
        assert_eq!(a.mul(inv_a), F::one());
        assert_eq!(inv_a.mul(a), F::one());
    }

    #[test]
    fn test_field_zero_no_inverse() {
        let zero = F::zero();
        assert!(zero.inv().is_none());
    }

    #[test]
    fn test_modular_arithmetic() {
        let large = F::new(MODULUS + 10);
        let expected = F::new(10);
        assert_eq!(large, expected);
    }

    #[test]
    fn test_random_field_elements() {
        let mut rng = StdRng::seed_from_u64(12345);
        
        let a = random_f(&mut rng);
        let b = random_f(&mut rng);
        
        // Basic sanity checks
        assert_ne!(a, b); // Very unlikely to be equal
        assert!(a.0 < MODULUS);
        assert!(b.0 < MODULUS);
    }

    #[test]
    fn test_field_element_serialization() {
        let a = F::new(12345);
        let json = serde_json::to_string(&a).unwrap();
        let deserialized: F = serde_json::from_str(&json).unwrap();
        assert_eq!(a, deserialized);
    }

    #[test]
    fn test_extended_euclidean() {
        // Test the extended Euclidean algorithm
        let (x, y, g) = egcd(15, 10);
        assert_eq!(g, 5); // gcd(15, 10) = 5
        
        // Verify Bézout's identity: ax + by = gcd(a, b)
        // Need to handle signed arithmetic carefully
        let a = 15i128;
        let b = 10i128;
        let result = a * x + b * y;
        assert_eq!(result, g as i128);
    }
}
