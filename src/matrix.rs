use std::ops::{Index, IndexMut};

use num::complex::Complex64;

#[derive(Clone)]
pub struct Matrix<T> {
    pub data: Vec<T>,
    pub width: usize,
    pub height: usize,
}

impl<T: Clone> Matrix<T> {
    pub fn clone_column(&self, col_idx: usize) -> Vec<T> {
        assert!(col_idx < self.width);
        let mut column = Vec::with_capacity(self.width);
        for row in 0..self.height {
            column.push(self[(row, col_idx)].clone());
        }
        return column;
    }
}


impl Matrix<Complex64> {
    pub fn transpose(&self) -> Matrix<Complex64> {
        let new_data = self.data.clone();
        let mut new_matrix = Matrix {
            data: new_data,
            width: self.height,
            height: self.width,
        };
        for row in 0..self.height {
            for col in 0..self.width {
                new_matrix[(col, row)] = self[(row, col)];
            }
        }
        return new_matrix;
    }

    pub fn to_c64(input: Vec<u8>, width: usize, height: usize) -> Matrix<Complex64> {
        let new_data = input.iter().map(|x| Complex64 {re: *x as f64, im: 0.0}).collect();
        return Matrix {
            data: new_data,
            width,
            height,
        };
    }

    pub fn to_u8(&self) -> Vec<u8> {
        return self.data.iter().map(|x| *&x.re.round() as u8).collect();
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, (idx1, idx2): (usize, usize)) -> &mut Self::Output {
        return &mut self.data[idx2 + self.width as usize * idx1];
    }
}

impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;

    fn index(&self, (idx1, idx2): (usize, usize)) -> &Self::Output {
        return &self.data[idx2 + self.width as usize * idx1];
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_access() {
        let data = vec![1, 2, 3, 4];
        let mat = Matrix {
            data,
            width: 2,
            height: 2,
        };
        assert!(mat[(0, 0)] == 1);
        assert!(mat[(0, 1)] == 2);
        assert!(mat[(1, 0)] == 3);
        assert!(mat[(1, 1)] == 4);
    }

    #[test]
    fn matrix_mutation() {
        let data = vec![1, 2, 3, 4, 5, 6];
        let mut mat = Matrix {
            data,
            width: 3,
            height: 2,
        };
        assert!(mat[(1,1)] == 5);
        mat[(1, 1)] = 8;
        assert!(mat[(1,1)] == 8);
    }
}
