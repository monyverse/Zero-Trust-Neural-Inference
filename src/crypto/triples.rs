use rand::rngs::OsRng;
use rand::RngCore;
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


