use anyhow::Result;
use ed25519_dalek::{SigningKey, Signer, Verifier};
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

pub fn load_key(path: &str) -> Result<SigningKey> {
    let bytes = fs::read(path)?;
    if bytes.len() != 32 {
        return Err(anyhow::anyhow!("Invalid key file: expected 32 bytes, got {}", bytes.len()));
    }
    let key_bytes: [u8; 32] = bytes.try_into()
        .map_err(|_| anyhow::anyhow!("Failed to convert bytes to fixed array"))?;
    let sk = SigningKey::from_bytes(&key_bytes);
    Ok(sk)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use tempfile::NamedTempFile;

    #[test]
    fn test_generate_and_write_key() {
        let temp_file = NamedTempFile::new().unwrap();
        let path = temp_file.path().to_str().unwrap();
        
        let result = generate_and_write(path);
        assert!(result.is_ok());
        
        // Verify file was created and has expected size
        assert!(Path::new(path).exists());
        let metadata = std::fs::metadata(path).unwrap();
        assert_eq!(metadata.len(), 32); // Ed25519 private key is 32 bytes
    }

    #[test]
    fn test_load_key_after_generate() {
        let temp_file = NamedTempFile::new().unwrap();
        let path = temp_file.path().to_str().unwrap();
        
        // Generate and write a key
        generate_and_write(path).unwrap();
        
        // Load the key back
        let loaded_key = load_key(path);
        assert!(loaded_key.is_ok());
    }

    #[test]
    fn test_load_nonexistent_key() {
        let result = load_key("/nonexistent/path/key.bin");
        assert!(result.is_err());
    }

    #[test] 
    fn test_generated_keys_are_different() {
        let temp_file1 = NamedTempFile::new().unwrap();
        let temp_file2 = NamedTempFile::new().unwrap();
        let path1 = temp_file1.path().to_str().unwrap();
        let path2 = temp_file2.path().to_str().unwrap();
        
        generate_and_write(path1).unwrap();
        generate_and_write(path2).unwrap();
        
        let key1_bytes = fs::read(path1).unwrap();
        let key2_bytes = fs::read(path2).unwrap();
        
        // Keys should be different
        assert_ne!(key1_bytes, key2_bytes);
    }

    #[test]
    fn test_key_roundtrip_signature() {
        let temp_file = NamedTempFile::new().unwrap();
        let path = temp_file.path().to_str().unwrap();
        
        // Generate key, save it, load it back
        generate_and_write(path).unwrap();
        let key = load_key(path).unwrap();
        
        // Test that we can use the key for signing
        let message = b"test message";
        let signature = key.sign(message);
        
        // Verify signature with public key
        let public_key = key.verifying_key();
        assert!(public_key.verify_strict(message, &signature).is_ok());
    }
}


