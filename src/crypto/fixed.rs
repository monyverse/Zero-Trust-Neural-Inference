use super::field::F;

pub struct Q32_32;

impl Q32_32 {
    pub const SCALE: i128 = 1i128 << 32;
}

pub fn encode_f64_to_f(x: f64) -> F {
    let v = (x * Q32_32::SCALE as f64).round() as i128;
    F::new(v as u128)
}

pub fn decode_f_to_f64(x: F) -> f64 {
    // Handle negative values by checking if the field element represents a negative number
    let val = x.0;
    let half_modulus = super::field::MODULUS / 2;
    
    if val > half_modulus {
        // This represents a negative number in two's complement style
        let negative_val = (super::field::MODULUS - val) as i128;
        -(negative_val as f64) / (Q32_32::SCALE as f64)
    } else {
        (val as f64) / (Q32_32::SCALE as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_point_encoding_positive() {
        let x = 3.14159;
        let encoded = encode_f64_to_f(x);
        let decoded = decode_f_to_f64(encoded);
        
        // Should be approximately equal (within fixed-point precision)
        assert!((decoded - x).abs() < 1e-6, "Decoded: {}, Expected: {}", decoded, x);
    }

    #[test]
    fn test_fixed_point_encoding_negative() {
        let x = -2.71828;
        let encoded = encode_f64_to_f(x);
        let decoded = decode_f_to_f64(encoded);
        
        // Should be approximately equal
        assert!((decoded - x).abs() < 1e-6, "Decoded: {}, Expected: {}", decoded, x);
    }

    #[test]
    fn test_fixed_point_encoding_zero() {
        let x = 0.0;
        let encoded = encode_f64_to_f(x);
        let decoded = decode_f_to_f64(encoded);
        
        assert_eq!(decoded, 0.0);
        assert_eq!(encoded, F::zero());
    }

    #[test]
    fn test_fixed_point_encoding_one() {
        let x = 1.0;
        let encoded = encode_f64_to_f(x);
        let decoded = decode_f_to_f64(encoded);
        
        assert!((decoded - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_fixed_point_precision() {
        // Test that we can represent small fractional values
        let x = 0.00001;
        let encoded = encode_f64_to_f(x);
        let decoded = decode_f_to_f64(encoded);
        
        assert!((decoded - x).abs() < 1e-6);
    }

    #[test]
    fn test_fixed_point_large_values() {
        // Test larger values within reasonable range
        let x = 1000.5;
        let encoded = encode_f64_to_f(x);
        let decoded = decode_f_to_f64(encoded);
        
        assert!((decoded - x).abs() < 1e-6);
    }

    #[test]
    fn test_fixed_point_arithmetic_properties() {
        let x = 2.5;
        let y = 1.5;
        
        let encoded_x = encode_f64_to_f(x);
        let encoded_y = encode_f64_to_f(y);
        
        // Test addition in field space
        let sum_encoded = encoded_x.add(encoded_y);
        let sum_decoded = decode_f_to_f64(sum_encoded);
        
        assert!((sum_decoded - (x + y)).abs() < 1e-6, 
                "Sum: {}, Expected: {}", sum_decoded, x + y);
    }

    #[test]
    fn test_q32_32_scale() {
        // Verify the scale constant
        assert_eq!(Q32_32::SCALE, 4294967296i128); // 2^32
    }
}


