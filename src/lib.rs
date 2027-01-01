use crate::matrix::Matrix;

mod matrix;
mod fft;
mod spectrum;

#[derive(Clone)]
pub struct RawImage {
    pub r: Matrix<u8>,
    pub g: Matrix<u8>,
    pub b: Matrix<u8>,
}

impl RawImage {
    pub fn from_rgba(data: &[u8], width: usize, height: usize) -> Self {
        assert_eq!(data.len(), 4 * width * height);
        let channel = |i: usize| Matrix {
            data: data.chunks_exact(4).map(|p| p[i]).collect(),
            width,
            height,
        };
        Self {
            r: channel(0),
            g: channel(1),
            b: channel(2),
        }
    }
}
