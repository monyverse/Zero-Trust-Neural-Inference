use anyhow::Result;
use ed25519_dalek::{SigningKey, SECRET_KEY_LENGTH};
use rand::rngs::OsRng;
use zeroize::Zeroize;
use std::fs;

pub fn generate_and_write(path: &str) -> Result<()> {
    let mut rng = OsRng;
    let sk = SigningKey::generate(&mut rng);
    let bytes = sk.to_bytes();
    fs::write(path, &bytes)?;
    // Zeroize local copies
    let mut tmp = bytes;
    tmp.zeroize();
    println!("wrote key to {path}");
    Ok(())
}


