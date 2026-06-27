use anyhow::Result;
use camlock_core::profiles::CalibrationMatrix;

pub fn apply_ccm_rgba(frame: &mut [[f32; 4]], matrix: &CalibrationMatrix) -> Result<()> {
    for pixel in frame.iter_mut() {
        let linear = [pixel[0], pixel[1], pixel[2]];
        let corrected = mul3(matrix, linear);
        pixel[0] = corrected[0].clamp(0.0, 1.0);
        pixel[1] = corrected[1].clamp(0.0, 1.0);
        pixel[2] = corrected[2].clamp(0.0, 1.0);
    }
    Ok(())
}

fn mul3(matrix: &CalibrationMatrix, rgb: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = matrix.matrix[row][0] * rgb[0]
            + matrix.matrix[row][1] * rgb[1]
            + matrix.matrix[row][2] * rgb[2]
            + matrix.offset[row];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_matrix_keeps_pixels() {
        let matrix = CalibrationMatrix::identity();
        let mut frame = vec![[0.1, 0.2, 0.3, 1.0], [0.9, 0.8, 0.7, 1.0]];
        apply_ccm_rgba(&mut frame, &matrix).unwrap();
        assert!((frame[0][0] - 0.1).abs() < 1e-6);
    }
}
