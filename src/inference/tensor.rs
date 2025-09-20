use serde::{Serialize, Deserialize};
use crate::crypto::field::F;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tensor<T> {
    pub data: Vec<T>,
    pub rows: usize,
    pub cols: usize,
}

impl<T: Copy + Default> Tensor<T> {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self { data: vec![T::default(); rows*cols], rows, cols }
    }
}

impl Tensor<F> {
    pub fn get(&self, r: usize, c: usize) -> F { self.data[r*self.cols + c] }
    pub fn set(&mut self, r: usize, c: usize, v: F) { self.data[r*self.cols + c] = v; }
    
    pub fn ones(rows: usize, cols: usize) -> Self {
        Self { data: vec![F::one(); rows*cols], rows, cols }
    }
    
    pub fn from_data(data: Vec<F>, rows: usize, cols: usize) -> Self {
        assert_eq!(data.len(), rows * cols);
        Self { data, rows, cols }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tensor_creation_zeros() {
        let tensor = Tensor::<F>::zeros(3, 4);
        assert_eq!(tensor.rows, 3);
        assert_eq!(tensor.cols, 4);
        assert_eq!(tensor.data.len(), 12);
        assert!(tensor.data.iter().all(|&x| x == F::zero()));
    }

    #[test]
    fn test_tensor_creation_ones() {
        let tensor = Tensor::<F>::ones(2, 3);
        assert_eq!(tensor.rows, 2);
        assert_eq!(tensor.cols, 3);
        assert_eq!(tensor.data.len(), 6);
        assert!(tensor.data.iter().all(|&x| x == F::one()));
    }

    #[test]
    fn test_tensor_from_data() {
        let data = vec![F::new(1), F::new(2), F::new(3), F::new(4)];
        let tensor = Tensor::from_data(data.clone(), 2, 2);
        
        assert_eq!(tensor.rows, 2);
        assert_eq!(tensor.cols, 2);
        assert_eq!(tensor.data, data);
    }

    #[test]
    #[should_panic]
    fn test_tensor_from_data_invalid_dimensions() {
        let data = vec![F::new(1), F::new(2), F::new(3)];
        // 3 elements but claiming 2x2 = 4 should panic
        Tensor::from_data(data, 2, 2);
    }

    #[test]
    fn test_tensor_get_set() {
        let mut tensor = Tensor::<F>::zeros(3, 3);
        
        // Set some values
        tensor.set(0, 0, F::new(10));
        tensor.set(1, 2, F::new(25));
        tensor.set(2, 1, F::new(99));
        
        // Get and verify
        assert_eq!(tensor.get(0, 0), F::new(10));
        assert_eq!(tensor.get(1, 2), F::new(25));
        assert_eq!(tensor.get(2, 1), F::new(99));
        
        // Unmodified positions should still be zero
        assert_eq!(tensor.get(0, 1), F::zero());
        assert_eq!(tensor.get(1, 0), F::zero());
    }

    #[test]
    fn test_tensor_indexing_formula() {
        let tensor = Tensor::<F>::zeros(2, 3);
        
        // Verify the indexing formula: row * cols + col
        tensor.data.iter().enumerate().for_each(|(idx, &val)| {
            let expected_row = idx / tensor.cols;
            let expected_col = idx % tensor.cols;
            assert_eq!(tensor.get(expected_row, expected_col), val);
        });
    }

    #[test]
    fn test_tensor_clone() {
        let mut original = Tensor::ones(2, 2);
        original.set(1, 1, F::new(42));
        
        let cloned = original.clone();
        
        assert_eq!(original.rows, cloned.rows);
        assert_eq!(original.cols, cloned.cols);
        assert_eq!(original.data, cloned.data);
        assert_eq!(cloned.get(1, 1), F::new(42));
    }

    #[test]
    fn test_tensor_serialization() {
        let data = vec![F::new(1), F::new(2), F::new(3), F::new(4)];
        let tensor = Tensor::from_data(data, 2, 2);
        
        let json = serde_json::to_string(&tensor).unwrap();
        let deserialized: Tensor<F> = serde_json::from_str(&json).unwrap();
        
        assert_eq!(tensor.rows, deserialized.rows);
        assert_eq!(tensor.cols, deserialized.cols);
        assert_eq!(tensor.data, deserialized.data);
    }

    #[test]
    fn test_generic_tensor_with_u32() {
        let tensor = Tensor::<u32>::zeros(2, 2);
        assert_eq!(tensor.rows, 2);
        assert_eq!(tensor.cols, 2);
        assert!(tensor.data.iter().all(|&x| x == 0u32));
    }
}


