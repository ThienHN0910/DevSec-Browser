use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use rand::RngCore;
use sha2::{Digest, Sha256};

fn derive_key(master_password: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(master_password.as_bytes());
    let output = hasher.finalize();

    let mut key = [0u8; 32];
    key.copy_from_slice(&output);
    key
}

pub fn encrypt(master_password: &str, plaintext: &str) -> Result<String, String> {
    let key = derive_key(master_password);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;

    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|_| "encryption failed".to_string())?;

    Ok(format!(
        "{}:{}",
        STANDARD.encode(nonce_bytes),
        STANDARD.encode(ciphertext)
    ))
}

pub fn decrypt(master_password: &str, encrypted_value: &str) -> Result<String, String> {
    let key = derive_key(master_password);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;

    let mut parts = encrypted_value.split(':');
    let nonce_b64 = parts.next().ok_or_else(|| "missing nonce".to_string())?;
    let cipher_b64 = parts
        .next()
        .ok_or_else(|| "missing ciphertext".to_string())?;

    let nonce = STANDARD
        .decode(nonce_b64)
        .map_err(|_| "invalid nonce encoding".to_string())?;
    let ciphertext = STANDARD
        .decode(cipher_b64)
        .map_err(|_| "invalid ciphertext encoding".to_string())?;

    let plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce), ciphertext.as_ref())
        .map_err(|_| "decryption failed".to_string())?;

    String::from_utf8(plaintext).map_err(|_| "invalid utf8 plaintext".to_string())
}

#[cfg(test)]
mod tests {
    use super::{decrypt, encrypt};

    #[test]
    fn encrypts_and_decrypts_round_trip() {
        let password = "CorrectHorseBatteryStaple";
        let source = "supabase-service-role-key";

        let encrypted = encrypt(password, source).expect("encryption should pass");
        let decrypted = decrypt(password, &encrypted).expect("decryption should pass");

        assert_eq!(decrypted, source);
    }

    #[test]
    fn rejects_wrong_password() {
        let encrypted = encrypt("pw-one", "secret").expect("encryption should pass");
        let result = decrypt("pw-two", &encrypted);

        assert!(result.is_err());
    }
}
