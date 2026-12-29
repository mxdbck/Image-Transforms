use std::f64::consts::PI;
use num::complex::Complex64;

type c64 = Complex64;

use crate::Matrix;

// Source : https://en.wikipedia.org/wiki/Cooley%E2%80%93Tukey_FFT_algorithm#Pseudocode
pub fn recursive_fft_1d(input: &[c64], output: &mut [c64], stride: usize, N: usize) {
    if N == 1 {
        output[0] = input[0];
    } else {
        recursive_fft_1d(&input[0..input.len()], &mut output[0..(N/2)], 2 * stride, N / 2);
        recursive_fft_1d(&input[stride..input.len()], &mut output[(N/2)..N], 2 * stride, N / 2);
        for k in 0..(N / 2) {
            let p = output[k];
            let power = c64::i() * (-2.0 * PI * (k as f64) / (N as f64));
            let q = power.exp() * output[k + N / 2];
            output[k] = p + q;
            output[k + N / 2] = p - q;
        }
    }
    return;
}

impl Matrix<c64> {
    pub fn fft_2d(self: &Self) -> Matrix<c64> {
        let output_data = vec![c64::ZERO; self.data.len()];
        let mut result = Matrix {
            data: output_data,
            width: self.width,
            height: self.height,
        };
        for row in 0..(self.height) {
            recursive_fft_1d(
                &self.data[((row * self.width) as usize)..(((row + 1) * self.width) as usize)],
                &mut result.data[((row * self.width) as usize)..(((row + 1) * self.width) as usize)],
                1,
                self.width as usize
            );
        }
        result = result.transpose();
        for row in 0..(result.height) {
            recursive_fft_1d(
                &result.data[((row * result.width) as usize)..(((row + 1) * result.width) as usize)].to_vec(),
                &mut result.data[((row * result.width) as usize)..(((row + 1) * result.width) as usize)],
                1,
                self.width as usize
            );
        }
        return result.transpose();
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_1() {
        let input: Vec<c64> = [1, 0, 0, 4, 0, 7, 0, 1].iter().map(|a| c64 {re: *a as f64, im: 0.0}).collect();
        let mut output: Vec<c64> = vec![0; 8].iter().map(|a| c64 {re: *a as f64, im: 0.0}).collect();
        recursive_fft_1d(&input, &mut output, 1, 8);
    }

    #[test]
    fn fft_2() {
        let input: Vec<c64> = [1, 6, 7, 8, 13, 6, 37, 8, 12, 6, 72, 82, 12, 6, 2, 82].iter().map(|a| c64 {re: *a as f64, im: 0.0}).collect();
        let input_matrix = Matrix {
            data: input,
            width: 4,
            height: 4,
        };
        println!("{:?}", input_matrix.data);
        let output_matrix = input_matrix.fft_2d();
        println!("{:?}", output_matrix.data);
    }
}
