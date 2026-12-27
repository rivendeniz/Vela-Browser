//! Yerel hesaplar: her hesabın geçmişi, yer imleri, şifreleri ve çerezleri ayrı klasörde.
use aes_gcm::aead::{rand_core::RngCore, OsRng};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::OnceLock};

#[derive(Serialize, Deserialize, Clone)]
struct Account {
    id: String,
    name: String,
    salt: Vec<u8>,
    hash: Vec<u8>,
}

pub fn base() -> PathBuf {
    let dir = dirs::data_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("VELA");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn load() -> Vec<Account> {
    fs::read(base().join("accounts.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn hash(password: &str, salt: &[u8]) -> Vec<u8> {
    let mut out = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<sha2::Sha256>(password.as_bytes(), salt, 200_000, &mut out);
    out.to_vec()
}

fn current() -> Option<&'static Account> {
    static CURRENT: OnceLock<Option<Account>> = OnceLock::new();
    CURRENT
        .get_or_init(|| {
            let id = fs::read_to_string(base().join("active.txt")).ok()?;
            load().into_iter().find(|a| a.id == id.trim())
        })
        .as_ref()
}

pub fn current_name() -> Option<String> {
    current().map(|a| a.name.clone())
}

pub fn active_dir() -> PathBuf {
    let dir = match current() {
        Some(a) => base().join("accounts").join(&a.id),
        None => base(),
    };
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Web görünümleri oluşturulmadan önce çağrılmalı: çerezleri hesaba göre ayırır.
pub fn apply_web_profile() {
    match current() {
        Some(_) => std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", active_dir().join("web")),
        None => std::env::remove_var("WEBVIEW2_USER_DATA_FOLDER"),
    }
}

pub fn run(action: &str, name: &str, password: &str) -> Result<(), String> {
    let name = name.trim();
    let mut list = load();
    let found = list.iter().find(|a| a.name.to_lowercase() == name.to_lowercase());
    let id = match action {
        "logout" => String::new(),
        "login" => match found {
            Some(a) if hash(password, &a.salt) == a.hash => a.id.clone(),
            _ => return Err("Kullanıcı adı veya parola yanlış.".into()),
        },
        "register" => {
            if found.is_some() {
                return Err("Bu kullanıcı adı zaten var.".into());
            }
            if name.is_empty() || password.chars().count() < 6 {
                return Err("Kullanıcı adı ve en az 6 karakterli parola girin.".into());
            }
            let mut salt = vec![0u8; 16];
            OsRng.fill_bytes(&mut salt);
            let id = format!("h{}", list.len() + 1);
            list.push(Account { id: id.clone(), name: name.into(), hash: hash(password, &salt), salt });
            let json = serde_json::to_vec_pretty(&list).map_err(|e| e.to_string())?;
            fs::write(base().join("accounts.json"), json).map_err(|e| e.to_string())?;
            id
        }
        _ => return Err("Bilinmeyen işlem.".into()),
    };
    fs::write(base().join("active.txt"), id).map_err(|e| e.to_string())
}
