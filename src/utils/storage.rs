use crate::utils::crypto;
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use std::collections::HashMap;

const META_PREFIX: &str = "user:";
const META_SUFFIX: &str = ":meta";
const BLOB_SUFFIX: &str = ":blob";
const SESSION_KEY: &str = "session_username";
const PREFS_SUFFIX: &str = ":prefs";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UserMeta {
    pub username: String,
    pub salt_b64: String,
    pub password_hash_b64: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct UserState {
    pub notes: Vec<String>,
    pub reminders: Vec<String>,
    pub tasks: Vec<String>,
    pub vault_entries: Vec<String>, // each encrypted with vault password
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Preferences {
    pub show_seconds: bool,
}

fn meta_key(username: &str) -> String { format!("{}{}{}", META_PREFIX, username, META_SUFFIX) }
fn blob_key(username: &str) -> String { format!("{}{}{}", META_PREFIX, username, BLOB_SUFFIX) }
fn prefs_key(username: &str) -> String { format!("{}{}{}", META_PREFIX, username, PREFS_SUFFIX) }

pub fn register_user(username: &str, password: &str) -> Result<(), String> {
    if LocalStorage::get::<UserMeta>(&meta_key(username)).is_ok() {
        return Err("username exists".into());
    }
    let salt = crypto::generate_salt();
    let salt_b64 = STANDARD.encode(&salt);
    let pw_hash = crypto::hash_password(password, &salt);
    let meta = UserMeta {
        username: username.to_string(),
        salt_b64: salt_b64.clone(),
        password_hash_b64: pw_hash.clone(),
    };
    LocalStorage::set(&meta_key(username), meta).map_err(|e| format!("{:?}", e))?;
    // create empty state and save
    let state = UserState::default();
    let state_json = serde_json::to_string(&state).map_err(|e| e.to_string())?;
    save_user_blob(username, password, &state_json)?;
    Ok(())
}

pub fn authenticate_user(username: &str, password: &str) -> bool {
    if let Ok(meta) = LocalStorage::get::<UserMeta>(&meta_key(username)) {
        let salt = STANDARD.decode(&meta.salt_b64).unwrap_or_default();
        crypto::verify_password(password, &salt, &meta.password_hash_b64)
    } else {
        false
    }
}

pub fn save_user_blob(username: &str, password: &str, state_json: &str) -> Result<(), String> {
    let meta: UserMeta = LocalStorage::get(&meta_key(username)).map_err(|_| "no meta".to_string())?;
    let salt = STANDARD.decode(&meta.salt_b64).map_err(|_| "salt decode".to_string())?;
    let key = crypto::derive_key_from_password(password, &salt);
    let encrypted = crypto::encrypt_with_key(&key, state_json)?;
    LocalStorage::set(&blob_key(username), encrypted).map_err(|e| format!("{:?}", e))?;
    Ok(())
}

pub fn load_user_blob(username: &str, password: &str) -> Result<String, String> {
    let meta: UserMeta = LocalStorage::get(&meta_key(username)).map_err(|_| "no meta".to_string())?;
    let salt = STANDARD.decode(&meta.salt_b64).map_err(|_| "salt decode".to_string())?;
    let key = crypto::derive_key_from_password(password, &salt);
    let encrypted: String = LocalStorage::get(&blob_key(username)).map_err(|_| "no blob".to_string())?;
    crypto::decrypt_with_key(&key, &encrypted)
}

pub fn add_vault_entry(username: &str, user_password: &str, vault_password: &str, secret: &str) -> Result<(), String> {
    // decrypt outer blob
    let json = load_user_blob(username, user_password)?;
    let mut state: UserState = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    // derive vault key (for simplicity we use username-based salt here; recommend per-entry salt in prod)
    let vault_salt = format!("vault_salt:{}", username);
    let vault_key = crypto::derive_key_from_password(vault_password, vault_salt.as_bytes());
    let encrypted_entry = crypto::encrypt_with_key(&vault_key, secret)?;
    state.vault_entries.push(encrypted_entry);
    let new_json = serde_json::to_string(&state).map_err(|e| e.to_string())?;
    save_user_blob(username, user_password, &new_json)?;
    Ok(())
}

pub fn decrypt_vault_entry(username: &str, vault_password: &str, entry_b64: &str) -> Result<String, String> {
    let vault_salt = format!("vault_salt:{}", username);
    let vault_key = crypto::derive_key_from_password(vault_password, vault_salt.as_bytes());
    crypto::decrypt_with_key(&vault_key, entry_b64)
}

pub fn get_user_state(username: &str, user_password: &str) -> Result<UserState, String> {
    let json = load_user_blob(username, user_password)?;
    let state: UserState = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    Ok(state)
}

pub fn logout_user() {
    LocalStorage::delete(SESSION_KEY);
}

pub fn set_session_username(username: &str) {
    LocalStorage::set(SESSION_KEY, username).ok();
}

pub fn get_session_username() -> Option<String> {
    LocalStorage::get::<String>(SESSION_KEY).ok()
}

pub fn is_logged_in() -> bool {
    get_session_username().is_some()
}

pub fn get_logged_in_username() -> Option<String> {
    get_session_username()
}

pub fn change_user_password(username: &str, new_password: &str) -> Result<(), String> {
    // decrypt blob by asking caller to provide old password externally — for simplicity, here we assume
    // the user provides the old password earlier; a safe change requires verifying old password.
    // We'll implement a simple replace: if meta exists, re-encrypt blob by deriving key from new password using same salt
    let meta: UserMeta = LocalStorage::get(&meta_key(username)).map_err(|_| "meta missing".to_string())?;
    // fetch existing blob encrypted (we cannot decrypt without old password here)
    // For now, return an error instructing caller to re-save using save_user_blob pattern.
    Err("change_user_password: This operation requires the user's current password to re-encrypt data. Use process that provides current password.".to_string())
}

pub fn set_user_preferences(prefs: &Preferences) {
    if let Some(user) = get_session_username() {
        LocalStorage::set(&prefs_key(&user), prefs).ok();
    }
}

pub fn get_user_preferences() -> Option<Preferences> {
    if let Some(user) = get_session_username() {
        LocalStorage::get(&prefs_key(&user)).ok()
    } else {
        None
    }
}

pub fn get_user_preferences_global() -> Preferences {
    get_user_preferences().unwrap_or_default()
}

