use std::f64::consts::PI;
use num::complex::Complex64;

use crate::Matrix;

// Source : https://en.wikipedia.org/wiki/Cooley%E2%80%93Tukey_FFT_algorithm#Pseudocode
pub fn recursive_fft_1d(input: &[Complex64], output: &mut [Complex64], stride: usize, N: usize, inverse: bool) {
    if N == 1 {
        output[0] = input[0];
    } else {
        recursive_fft_1d(&input[0..input.len()], &mut output[0..(N/2)], 2 * stride, N / 2, inverse);
        recursive_fft_1d(&input[stride..input.len()], &mut output[(N/2)..N], 2 * stride, N / 2, inverse);
        for k in 0..(N / 2) {
            let p = output[k];
            let sign = if inverse { 1.0 } else { -1.0 };
            let power = Complex64::i() * (sign * 2.0 * PI * (k as f64) / (N as f64));
            let q = power.exp() * output[k + N / 2];
            output[k] = p + q;
            output[k + N / 2] = p - q;
        }
    }
    if inverse && stride == 1 { // Can only happen in the root call of the recursion
        assert!(N == input.len()); // Sanity
        for i in 0..input.len() {
            output[i].re /= N as f64;
            output[i].im /= N as f64;
        }
    }
    return;
}

fn log_norm(scalar: Complex64) -> f64 {
    unimplemented!()
}

impl Matrix<Complex64> {
    pub fn fft_2d(self: &Self, inverse: bool) -> Matrix<Complex64> {
        let output_data = vec![Complex64::ZERO; self.data.len()];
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
                self.width as usize,
                inverse
            );
        }
        result = result.transpose();
        for row in 0..(result.height) {
            recursive_fft_1d(
                &result.data[((row * result.width) as usize)..(((row + 1) * result.width) as usize)].to_vec(),
                &mut result.data[((row * result.width) as usize)..(((row + 1) * result.width) as usize)],
                1,
                result.width as usize,
                inverse
            );
        }
        return result.transpose();
    }

    pub fn fft_shift_2d(self: &Self) -> Matrix<Complex64> {
        let mut shifted = self.clone();
        for row in 0..shifted.height {
            shifted.data[((row * shifted.width) as usize)..(((row + 1) * shifted.width) as usize)].rotate_right(shifted.width / 2);
        }
        shifted = shifted.transpose();
        for row in 0..shifted.height {
            shifted.data[((row * shifted.width) as usize)..(((row + 1) * shifted.width) as usize)].rotate_right(shifted.width / 2);
        }
        shifted = shifted.transpose();

        return shifted;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_1() {
        let input: Vec<Complex64> = [1, 0, 0, 4, 0, 7, 0, 1].iter().map(|a| Complex64 {re: *a as f64, im: 0.0}).collect();
        let mut output: Vec<Complex64> = vec![0; 8].iter().map(|a| Complex64 {re: *a as f64, im: 0.0}).collect();
        recursive_fft_1d(&input, &mut output, 1, 8, false);
    }

    #[test]
    fn fft_2() {
        let input: Vec<Complex64> = [1, 6, 7, 8, 13, 6, 37, 8, 12, 6, 72, 82, 12, 6, 2, 82].iter().map(|a| Complex64 {re: *a as f64, im: 0.0}).collect();
        let input_matrix = Matrix {
            data: input,
            width: 4,
            height: 4,
        };
        println!("{:?}", input_matrix.data);
        let output_matrix = input_matrix.fft_2d(false);
        println!("{:?}", output_matrix.data);
    }

    #[test]
    fn to_and_fro() {
        let input: Vec<u8> = [1, 6, 7, 8, 13, 6, 37, 8, 12, 6, 72, 82, 12, 6, 2, 82].iter().map(|a| *a as u8).collect();
        let input_matrix = Matrix::to_c64(input.clone(), 4, 4);
        let dft_matrix = input_matrix.fft_2d(false);
        let output_vec = dft_matrix.fft_2d(true).to_u8();
        assert!(output_vec == input);
    }
}
