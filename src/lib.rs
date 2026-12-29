use std::fs::File;
use std::io::BufReader;

use crate::matrix::Matrix;

mod matrix;
mod fft;

pub struct RawImage {
    pub r: Matrix<u8>,
    pub g: Matrix<u8>,
    pub b: Matrix<u8>,
}

impl RawImage {
    pub fn new(path: &str) -> RawImage {
        let (interleaved, width, height) = file_to_image(path);
        let area = (width * height) as usize;
        assert!(interleaved.len() == area);
        let mut r = Matrix { data: vec![0; area], width, height };
        let mut g = Matrix { data: vec![0; area], width, height };
        let mut b = Matrix { data: vec![0; area], width, height };
        for i in 0..area {
            r.data[i] = interleaved[3 * i];
            g.data[i] = interleaved[3 * i + 1];
            b.data[i] = interleaved[3 * i + 2];
        }
        return RawImage {r, g, b};
    }
}

fn file_to_image(path: &str) -> (Vec<u8>, usize, usize) {
    let decoder = png::Decoder::new(BufReader::new(File::open(path).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert!(info.color_type == png::ColorType::Rgb);
    assert!(info.bit_depth == png::BitDepth::Eight);
    let (width, height) = (info.width, info.height);
    println!("{:?}", info);
    return (buf, width as usize, height as usize);
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn it_works() {
    //     let result = add(2, 2);
    //     assert_eq!(result, 4);
    // }
}
