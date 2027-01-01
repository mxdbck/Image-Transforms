/// The 2D DFT is given by :
/// X\[u, v\]=\\sum\_{x=0}^{N-1} \\sum\_{y=0}^{M-1} I\[x, y\] e^{-2 \\pi i\\left(\\frac{u x}{N}+\\frac{v y}{M}\\right)}
/// u and v can be interpreted as the number of cycles of the waves across all the pixels
/// in the image. Thus, if we use two normalised frequency components fx = u/N and
/// fy = v/M in cycles per pixel (going from -1/2 to 1/2) then we can defined a band-pass
/// filter as removing all components of the signal not within an interval of
/// f = sqrt(fx^2 + fy^2).

use num::{Zero, complex::Complex64};

use crate::{RawImage, matrix::Matrix};

type Spectrum = Matrix<Complex64>;

impl Spectrum {
    pub fn new(image: &RawImage) -> Self {
        unimplemented!()
    }

    pub fn spectrum_image(&self) -> Vec<u8> {
        unimplemented!()
    }

    /// We use cycles/pixel as the frequency unit
    /// ! Only works for power of 2 image dimensions  !
    pub fn band_pass(
        &self,
        low: f64,
        high: f64,
    ) -> Vec<u8> {
        assert!((low <= 0.5) && (low >= 0.0));
        assert!((high <= 0.5) && (high >= 0.0));
        let mut filtered = self.clone();
        for column in 0..self.width {
            for row in 0..self.height {
                let mut fx = column;
                if column >= self.width / 2 {
                    fx -= self.width;
                }
                let mut fy = row;
                if row >= self.height / 2 {
                    fy -= self.height;
                }
                let fx = fx as f64 / self.width as f64;
                let fy = fy as f64 / self.height as f64;
                assert!((fx <= 0.5) && (fx >= 0.0));
                assert!((fy <= 0.5) && (fy >= 0.0));
                let amplitude = (fx * fx + fy * fy).sqrt();
                if amplitude < low && amplitude > low {
                    filtered[(row, column)] = Complex64::zero();
                }
            }
        }
        let image = filtered.fft_2d(true);
        return image.to_u8();
    }
}
