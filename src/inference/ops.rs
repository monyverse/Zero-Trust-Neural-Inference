use crate::crypto::field::F;
use crate::crypto::triples::TripleSource;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tensor_addition() {
        let a = Tensor::from_data(vec![F::new(1), F::new(2), F::new(3), F::new(4)], 2, 2);
        let b = Tensor::from_data(vec![F::new(5), F::new(6), F::new(7), F::new(8)], 2, 2);
        
        let result = SecureOps::add(&a, &b);
        
        assert_eq!(result.get(0, 0), F::new(6));  // 1 + 5
        assert_eq!(result.get(0, 1), F::new(8));  // 2 + 6
        assert_eq!(result.get(1, 0), F::new(10)); // 3 + 7
        assert_eq!(result.get(1, 1), F::new(12)); // 4 + 8
    }

    #[test]
    #[should_panic]
    fn test_tensor_addition_dimension_mismatch() {
        let a = Tensor::from_data(vec![F::one(); 4], 2, 2);
        let b = Tensor::from_data(vec![F::one(); 6], 2, 3); // Different dimensions
        
        SecureOps::add(&a, &b);
    }

    #[test]
    fn test_tensor_element_wise_multiplication() {
        let mut triples = TripleSource::new();
        
        let a = Tensor::from_data(vec![F::new(2), F::new(3)], 1, 2);
        let b = Tensor::from_data(vec![F::new(4), F::new(5)], 1, 2);
        
        let result = SecureOps::mul(&a, &b, &mut triples);
        
        // In plaintext, this should be [2*4, 3*5] = [8, 15]
        assert_eq!(result.get(0, 0), F::new(8));
        assert_eq!(result.get(0, 1), F::new(15));
    }

    #[test]
    fn test_matrix_multiplication_basic() {
        let mut triples = TripleSource::new();
        
        // A is 2x2, B is 2x2
        let a = Tensor::from_data(vec![F::new(1), F::new(2), F::new(3), F::new(4)], 2, 2);
        let b = Tensor::from_data(vec![F::new(5), F::new(6), F::new(7), F::new(8)], 2, 2);
        
        let result = SecureOps::matmul(&a, &b, &mut triples);
        
        // Matrix multiplication:
        // [1 2] [5 6]   [1*5+2*7  1*6+2*8]   [19 22]
        // [3 4] [7 8] = [3*5+4*7  3*6+4*8] = [43 50]
        
        assert_eq!(result.rows, 2);
        assert_eq!(result.cols, 2);
        assert_eq!(result.get(0, 0), F::new(19));
        assert_eq!(result.get(0, 1), F::new(22));
        assert_eq!(result.get(1, 0), F::new(43));
        assert_eq!(result.get(1, 1), F::new(50));
    }

    #[test]
    fn test_matrix_multiplication_non_square() {
        let mut triples = TripleSource::new();
        
        // A is 2x3, B is 3x2
        let a = Tensor::from_data(vec![F::new(1), F::new(2), F::new(3), F::new(4), F::new(5), F::new(6)], 2, 3);
        let b = Tensor::from_data(vec![F::new(7), F::new(8), F::new(9), F::new(10), F::new(11), F::new(12)], 3, 2);
        
        let result = SecureOps::matmul(&a, &b, &mut triples);
        
        // Result should be 2x2
        // [1 2 3] [7  8 ]   [1*7+2*9+3*11  1*8+2*10+3*12]   [58  64]
        // [4 5 6] [9  10] = [4*7+5*9+6*11  4*8+5*10+6*12] = [139 154]
        //         [11 12]
        
        assert_eq!(result.rows, 2);
        assert_eq!(result.cols, 2);
        assert_eq!(result.get(0, 0), F::new(58));
        assert_eq!(result.get(0, 1), F::new(64));
        assert_eq!(result.get(1, 0), F::new(139));
        assert_eq!(result.get(1, 1), F::new(154));
    }

    #[test]
    #[should_panic]
    fn test_matrix_multiplication_dimension_mismatch() {
        let mut triples = TripleSource::new();
        
        // A is 2x3, B is 4x2 (incompatible for matrix multiplication)
        let a = Tensor::from_data(vec![F::one(); 6], 2, 3);
        let b = Tensor::from_data(vec![F::one(); 8], 4, 2);
        
        SecureOps::matmul(&a, &b, &mut triples);
    }

    #[test]
    fn test_matrix_multiplication_identity() {
        let mut triples = TripleSource::new();
        
        // Multiply by identity matrix
        let a = Tensor::from_data(vec![F::new(1), F::new(2), F::new(3), F::new(4)], 2, 2);
        let identity = Tensor::from_data(vec![F::one(), F::zero(), F::zero(), F::one()], 2, 2);
        
        let result = SecureOps::matmul(&a, &identity, &mut triples);
        
        // Should be the same as original matrix
        assert_eq!(result.get(0, 0), F::new(1));
        assert_eq!(result.get(0, 1), F::new(2));
        assert_eq!(result.get(1, 0), F::new(3));
        assert_eq!(result.get(1, 1), F::new(4));
    }

    #[test]
    fn test_matrix_multiplication_zero() {
        let mut triples = TripleSource::new();
        
        let a = Tensor::from_data(vec![F::new(1), F::new(2), F::new(3), F::new(4)], 2, 2);
        let zero = Tensor::zeros(2, 2);
        
        let result = SecureOps::matmul(&a, &zero, &mut triples);
        
        // Result should be all zeros
        assert!(result.data.iter().all(|&x| x == F::zero()));
    }

    #[test]
    fn test_secure_ops_distributive_property() {
        let mut triples1 = TripleSource::new();
        let mut triples2 = TripleSource::new();
        let mut triples3 = TripleSource::new();
        
        let a = Tensor::from_data(vec![F::new(1), F::new(2)], 1, 2);
        let b = Tensor::from_data(vec![F::new(3), F::new(4)], 1, 2);
        let c = Tensor::from_data(vec![F::new(5), F::new(6)], 1, 2);
        
        // Test: a * (b + c) = a * b + a * c
        let b_plus_c = SecureOps::add(&b, &c);
        let left = SecureOps::mul(&a, &b_plus_c, &mut triples1);
        
        let ab = SecureOps::mul(&a, &b, &mut triples2);
        let ac = SecureOps::mul(&a, &c, &mut triples3);
        let right = SecureOps::add(&ab, &ac);
        
        assert_eq!(left.data, right.data);
    }
}


