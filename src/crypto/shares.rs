use rand::RngCore;
use serde::{Serialize, Deserialize};

use super::field::{F, random_f};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ShamirShare { pub x: F, pub y: F }

pub fn shamir_split(secret: F, n: usize, k: usize, rng: &mut impl RngCore) -> Vec<ShamirShare> {
    assert!(k >= 2 && k <= n);
    // Polynomial: a0 = secret, a1..a_{k-1} random
    let mut coeffs: Vec<F> = Vec::with_capacity(k);
    coeffs.push(secret);
    for _ in 1..k { coeffs.push(random_f(rng)); }
    // Evaluate at x=1..n
    (1..=n).map(|i| {
        let x = F::new(i as u128);
        let mut y = F::zero();
        let mut pow = F::one();
        for a in &coeffs {
            y = y.add(a.mul(pow));
            pow = pow.mul(x);
        }
        ShamirShare { x, y }
    }).collect()
}

pub fn shamir_reconstruct(shares: &[ShamirShare]) -> F {
    // Lagrange interpolation at x=0
    let k = shares.len();
    let mut secret = F::zero();
    for i in 0..k {
        let xi = shares[i].x;
        let yi = shares[i].y;
        let mut num = F::one();
        let mut den = F::one();
        for j in 0..k {
            if i == j { continue; }
            let xj = shares[j].x;
            num = num.mul(xj.sub(F::zero()));
            den = den.mul(xj.sub(xi));
        }
        let li = num.mul(den.inv().expect("non-invertible"));
        secret = secret.add(yi.mul(li));
    }
    secret
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AdditiveShare { pub parts: Vec<F> }

pub fn additive_split(value: F, n: usize, rng: &mut impl RngCore) -> AdditiveShare {
    let mut parts = Vec::with_capacity(n);
    let mut sum = F::zero();
    for _ in 0..(n-1) {
        let r = random_f(rng);
        sum = sum.add(r);
        parts.push(r);
    }
    let last = value.sub(sum);
    parts.push(last);
    AdditiveShare { parts }
}

pub fn additive_reconstruct(parts: &[F]) -> F {
    parts.iter().fold(F::zero(), |acc, &v| acc.add(v))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn test_shamir_sharing_basic() {
        let mut rng = StdRng::seed_from_u64(12345);
        let secret = F::new(42);
        let n = 5; // total shares
        let k = 3; // threshold
        
        let shares = shamir_split(secret, n, k, &mut rng);
        assert_eq!(shares.len(), n);
        
        // Check that we can reconstruct with exactly k shares
        let reconstructed = shamir_reconstruct(&shares[0..k]);
        assert_eq!(reconstructed, secret);
    }

    #[test]
    fn test_shamir_sharing_any_k_shares() {
        let mut rng = StdRng::seed_from_u64(67890);
        let secret = F::new(12345);
        let n = 7;
        let k = 4;
        
        let shares = shamir_split(secret, n, k, &mut rng);
        
        // Test different combinations of k shares
        for i in 0..=(n-k) {
            let subset = &shares[i..i+k];
            let reconstructed = shamir_reconstruct(subset);
            assert_eq!(reconstructed, secret, "Failed with shares {}-{}", i, i+k-1);
        }
    }

    #[test]
    fn test_shamir_sharing_insufficient_shares() {
        let mut rng = StdRng::seed_from_u64(11111);
        let secret = F::new(777);
        let n = 5;
        let k = 3;
        
        let shares = shamir_split(secret, n, k, &mut rng);
        
        // Try to reconstruct with k-1 shares (should fail to give correct result)
        let insufficient = &shares[0..k-1];
        let reconstructed = shamir_reconstruct(insufficient);
        // With k-1 shares, the result should be different (polynomial underdetermined)
        assert_ne!(reconstructed, secret);
    }

    #[test]
    fn test_shamir_sharing_threshold_2() {
        let mut rng = StdRng::seed_from_u64(22222);
        let secret = F::new(999);
        let n = 4;
        let k = 2; // minimum threshold
        
        let shares = shamir_split(secret, n, k, &mut rng);
        
        // Any 2 shares should reconstruct the secret
        for i in 0..n {
            for j in (i+1)..n {
                let pair = vec![shares[i], shares[j]];
                let reconstructed = shamir_reconstruct(&pair);
                assert_eq!(reconstructed, secret, "Failed with shares {} and {}", i, j);
            }
        }
    }

    #[test]
    fn test_additive_sharing() {
        let mut rng = StdRng::seed_from_u64(33333);
        let value = F::new(54321);
        let n = 5;
        
        let shares = additive_split(value, n, &mut rng);
        assert_eq!(shares.parts.len(), n);
        
        let reconstructed = additive_reconstruct(&shares.parts);
        assert_eq!(reconstructed, value);
    }

    #[test]
    fn test_additive_sharing_deterministic_sum() {
        let mut rng = StdRng::seed_from_u64(44444);
        let value = F::new(100);
        let n = 3;
        
        let shares = additive_split(value, n, &mut rng);
        
        // The sum should always equal the original value
        let mut sum = F::zero();
        for part in &shares.parts {
            sum = sum.add(*part);
        }
        assert_eq!(sum, value);
    }

    #[test]
    fn test_additive_sharing_single_share() {
        let mut rng = StdRng::seed_from_u64(55555);
        let value = F::new(777);
        let n = 1;
        
        let shares = additive_split(value, n, &mut rng);
        assert_eq!(shares.parts.len(), 1);
        assert_eq!(shares.parts[0], value); // Single share should be the value itself
        
        let reconstructed = additive_reconstruct(&shares.parts);
        assert_eq!(reconstructed, value);
    }

    #[test]
    fn test_shamir_share_serialization() {
        let share = ShamirShare { x: F::new(1), y: F::new(42) };
        let json = serde_json::to_string(&share).unwrap();
        let deserialized: ShamirShare = serde_json::from_str(&json).unwrap();
        assert_eq!(share.x, deserialized.x);
        assert_eq!(share.y, deserialized.y);
    }

    #[test]
    fn test_additive_share_serialization() {
        let parts = vec![F::new(10), F::new(20), F::new(30)];
        let share = AdditiveShare { parts: parts.clone() };
        let json = serde_json::to_string(&share).unwrap();
        let deserialized: AdditiveShare = serde_json::from_str(&json).unwrap();
        assert_eq!(share.parts, deserialized.parts);
    }

    #[test]
    fn test_zero_secret_sharing() {
        let mut rng = StdRng::seed_from_u64(66666);
        let secret = F::zero();
        let n = 5;
        let k = 3;
        
        let shares = shamir_split(secret, n, k, &mut rng);
        let reconstructed = shamir_reconstruct(&shares[0..k]);
        assert_eq!(reconstructed, secret);
        
        // Test additive sharing of zero
        let add_shares = additive_split(secret, n, &mut rng);
        let add_reconstructed = additive_reconstruct(&add_shares.parts);
        assert_eq!(add_reconstructed, secret);
    }

    #[test]
    fn test_large_secret_sharing() {
        let mut rng = StdRng::seed_from_u64(77777);
        let secret = F::new(super::super::field::MODULUS - 1); // maximum value
        let n = 5;
        let k = 3;
        
        let shares = shamir_split(secret, n, k, &mut rng);
        let reconstructed = shamir_reconstruct(&shares[0..k]);
        assert_eq!(reconstructed, secret);
    }

    #[test]
    #[should_panic]
    fn test_shamir_invalid_parameters_k_greater_than_n() {
        let mut rng = StdRng::seed_from_u64(88888);
        let secret = F::new(42);
        let n = 3;
        let k = 5; // k > n should panic
        
        shamir_split(secret, n, k, &mut rng);
    }

    #[test]
    #[should_panic] 
    fn test_shamir_invalid_parameters_k_less_than_2() {
        let mut rng = StdRng::seed_from_u64(99999);
        let secret = F::new(42);
        let n = 5;
        let k = 1; // k < 2 should panic
        
        shamir_split(secret, n, k, &mut rng);
    }
}

