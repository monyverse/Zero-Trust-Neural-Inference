use rand::rngs::OsRng;
use super::field::{F, random_f};

pub struct BeaverTriple { pub a: F, pub b: F, pub c: F }

pub struct TripleSource {
    rng: OsRng,
}

impl TripleSource {
    pub fn new() -> Self { Self { rng: OsRng } }
    pub fn next(&mut self) -> BeaverTriple {
        let a = random_f(&mut self.rng);
        let b = random_f(&mut self.rng);
        let c = a.mul(b);
        BeaverTriple { a, b, c }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_beaver_triple_generation() {
        let mut source = TripleSource::new();
        let triple = source.next();
        
        // Verify the relationship a * b = c
        assert_eq!(triple.a.mul(triple.b), triple.c);
    }

    #[test]
    fn test_beaver_triple_uniqueness() {
        let mut source = TripleSource::new();
        let triple1 = source.next();
        let triple2 = source.next();
        
        // Triples should be different (probabilistically)
        assert_ne!(triple1.a, triple2.a);
        assert_ne!(triple1.b, triple2.b);
        assert_ne!(triple1.c, triple2.c);
        
        // But both should satisfy the multiplication relationship
        assert_eq!(triple1.a.mul(triple1.b), triple1.c);
        assert_eq!(triple2.a.mul(triple2.b), triple2.c);
    }

    #[test]
    fn test_beaver_triple_multiple_generation() {
        let mut source = TripleSource::new();
        let count = 10;
        
        for _ in 0..count {
            let triple = source.next();
            assert_eq!(triple.a.mul(triple.b), triple.c);
        }
    }

    #[test]
    fn test_beaver_triple_non_zero_values() {
        let mut source = TripleSource::new();
        let mut found_non_zero = false;
        
        // Generate several triples, at least one should have non-zero values
        for _ in 0..20 {
            let triple = source.next();
            if triple.a != F::zero() && triple.b != F::zero() {
                found_non_zero = true;
                break;
            }
        }
        
        assert!(found_non_zero, "Should generate non-zero values eventually");
    }

    #[test]
    fn test_beaver_triple_with_zero_values() {
        // Create triples manually to test edge cases
        let zero = F::zero();
        let one = F::one();
        
        let triple_zero_a = BeaverTriple { a: zero, b: one, c: zero.mul(one) };
        assert_eq!(triple_zero_a.c, F::zero());
        
        let triple_zero_b = BeaverTriple { a: one, b: zero, c: one.mul(zero) };
        assert_eq!(triple_zero_b.c, F::zero());
        
        let triple_both_zero = BeaverTriple { a: zero, b: zero, c: zero.mul(zero) };
        assert_eq!(triple_both_zero.c, F::zero());
    }
}


