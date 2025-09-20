use crate::crypto::field::F;
use crate::crypto::triples::{TripleSource, BeaverTriple};
use super::tensor::Tensor;

pub struct SecureOps;

impl SecureOps {
    pub fn add(a: &Tensor<F>, b: &Tensor<F>) -> Tensor<F> {
        assert_eq!(a.rows, b.rows); assert_eq!(a.cols, b.cols);
        let mut out = a.clone();
        for i in 0..a.data.len() { out.data[i] = a.data[i].add(b.data[i]); }
        out
    }

    // Toy elementwise multiplication using triples idiomatically in MPC (placeholder wiring)
    pub fn mul(a: &Tensor<F>, b: &Tensor<F>, triples: &mut TripleSource) -> Tensor<F> {
        assert_eq!(a.rows, b.rows); assert_eq!(a.cols, b.cols);
        let mut out = Tensor { data: vec![F::zero(); a.data.len()], rows: a.rows, cols: a.cols };
        for idx in 0..a.data.len() {
            let t = triples.next();
            // In real MPC, parties locally compute with openings of e,f; here we just compute plaintext for MVP
            let e = a.data[idx].sub(t.a);
            let f = b.data[idx].sub(t.b);
            let z = t.c.add(e.mul(t.b)).add(f.mul(t.a)).add(e.mul(f));
            out.data[idx] = z;
        }
        out
    }

    pub fn matmul(a: &Tensor<F>, b: &Tensor<F>, triples: &mut TripleSource) -> Tensor<F> {
        assert_eq!(a.cols, b.rows);
        let mut out = Tensor { data: vec![F::zero(); a.rows * b.cols], rows: a.rows, cols: b.cols };
        for r in 0..a.rows {
            for c in 0..b.cols {
                let mut acc = F::zero();
                for k in 0..a.cols {
                    let t = triples.next();
                    let x = a.get(r, k);
                    let y = b.get(k, c);
                    let e = x.sub(t.a);
                    let f = y.sub(t.b);
                    let prod = t.c.add(e.mul(t.b)).add(f.mul(t.a)).add(e.mul(f));
                    acc = acc.add(prod);
                }
                out.set(r, c, acc);
            }
        }
        out
    }
}


