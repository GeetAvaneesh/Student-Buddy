use aes_gcm::{Aes256Gcm, Key, Nonce};
use aes_gcm::aead::{Aead, KeyInit};
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use pbkdf2::pbkdf2;
use hmac::Hmac;
use sha2::Sha256;
use rand::RngCore;

const PBKDF2_ITER: u32 = 100_000;
const SALT_LEN: usize = 16;
const KEY_LEN: usize = 32;

type HmacSha256 = Hmac<Sha256>;

pub fn generate_salt() -> Vec<u8> {
    let mut salt = vec![0u8; SALT_LEN];
    rand::thread_rng().fill_bytes(&mut salt);
    salt
}

pub fn derive_key_from_password(password: &str, salt: &[u8]) -> [u8; KEY_LEN] {
    let mut out = [0u8; KEY_LEN];
    pbkdf2::<HmacSha256>(password.as_bytes(), salt, PBKDF2_ITER, &mut out);
    out
}

pub fn hash_password(password: &str, salt: &[u8]) -> String {
    let key = derive_key_from_password(password, salt);
    STANDARD.encode(&key)
}

pub fn verify_password(password: &str, salt: &[u8], stored_hash_b64: &str) -> bool {
    let key = derive_key_from_password(password, salt);
    match STANDARD.decode(stored_hash_b64) {
        Ok(stored) => stored == key,
        Err(_) => false,
    }
}

pub fn encrypt_with_key(key_bytes: &[u8; KEY_LEN], plaintext: &str) -> Result<String, String> {
    let key = Key::<Aes256Gcm>::from_slice(key_bytes);
    let cipher = Aes256Gcm::new(key);
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    match cipher.encrypt(nonce, plaintext.as_bytes()) {
        Ok(mut ct) => {
            let mut out = Vec::with_capacity(12 + ct.len());
            out.extend_from_slice(&nonce_bytes);
            out.append(&mut ct);
            Ok(STANDARD.encode(out))
        }
        Err(_) => Err("encryption failed".to_string()),
    }
}

pub fn decrypt_with_key(key_bytes: &[u8; KEY_LEN], ciphertext_b64: &str) -> Result<String, String> {
    let decoded = STANDARD.decode(ciphertext_b64).map_err(|_| "base64 decode failed".to_string())?;
    if decoded.len() < 12 {
        return Err("ciphertext too short".to_string());
    }
    let (nonce_bytes, ct) = decoded.split_at(12);
    let key = Key::<Aes256Gcm>::from_slice(key_bytes);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(nonce_bytes);
    match cipher.decrypt(nonce, ct) {
        Ok(pt) => String::from_utf8(pt).map_err(|_| "utf8 error".to_string()),
        Err(_) => Err("decryption failed".to_string()),
    }
}

