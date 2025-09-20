use super::field::F;

pub struct Q32_32;

impl Q32_32 {
    pub const SCALE: i128 = 1i128 << 32;
}

pub fn encode_f64_to_f(x: f64) -> F {
    let v = (x * Q32_32::SCALE as f64).round() as i128;
    if v < 0 { F::new(((-v) as u128)) } else { F::new(v as u128) }
}

pub fn decode_f_to_f64(x: F) -> f64 {
    (x.0 as f64) / (Q32_32::SCALE as f64)
}


