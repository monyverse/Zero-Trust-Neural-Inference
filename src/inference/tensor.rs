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
}


