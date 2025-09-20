use rand::{RngCore, rngs::OsRng};
use serde::{Serialize, Deserialize};

use super::field::{F, random_f, MODULUS};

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


