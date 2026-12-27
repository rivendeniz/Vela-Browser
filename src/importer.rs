use crate::storage::{self, Bookmark, HistoryEntry};
use crate::vault;
use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit, Nonce};
use base64::Engine as _;
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct ImportedCredential {
    pub origin: String,
    pub username: String,
    pub password: String,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ImportBundle {
    pub source_label: String,
    pub found_browsers: Vec<String>,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub credentials: Vec<ImportedCredential>,
    pub autofill_emails: Vec<String>,
    pub skipped_v20: usize,
    pub notes: Vec<String>,
}

struct BrowserProfile {
    label: &'static str,
    local_state: PathBuf,
    profile_dir: PathBuf,
}

fn discover_profiles(source: &str) -> Vec<BrowserProfile> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(dirs::data_local_dir);
    let roaming = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(dirs::data_dir);

    let mut out = Vec::new();
    let want_all = source == "all";

    if let Some(ref l) = local {
        if want_all || source == "chrome" {
            let root = l.join("Google").join("Chrome").join("User Data");
            out.push(BrowserProfile {
                label: "Chrome",
                local_state: root.join("Local State"),
                profile_dir: root.join("Default"),
            });
        }
        if want_all || source == "brave" {
            let root = l
                .join("BraveSoftware")
                .join("Brave-Browser")
                .join("User Data");
            out.push(BrowserProfile {
                label: "Brave",
                local_state: root.join("Local State"),
                profile_dir: root.join("Default"),
            });
        }
        if want_all || source == "edge" {
            let root = l.join("Microsoft").join("Edge").join("User Data");
            out.push(BrowserProfile {
                label: "Edge",
                local_state: root.join("Local State"),
                profile_dir: root.join("Default"),
            });
        }
    }

    if let Some(ref r) = roaming {
        if want_all || source == "operagx" {
            let root = r.join("Opera Software").join("Opera GX Stable");
            out.push(BrowserProfile {
                label: "Opera GX",
                local_state: root.join("Local State"),
                profile_dir: root,
            });
        }
    }

    out.into_iter()
        .filter(|p| p.profile_dir.exists())
        .collect()
}

pub fn run_import(source: &str) -> ImportBundle {
    let source_label = match source {
        "chrome" => "Google Chrome",
        "brave" => "Brave",
        "operagx" => "Opera GX",
        "edge" => "Microsoft Edge",
        _ => "Tüm tarayıcılar",
    }
    .to_string();

    let mut bundle = ImportBundle {
        source_label,
        ..Default::default()
    };

    let profiles = discover_profiles(source);
    if profiles.is_empty() {
        bundle
            .notes
            .push("Seçilen tarayıcı profili bu bilgisayarda bulunamadı.".to_string());
        return bundle;
    }

    let mut seen_emails: HashSet<String> = HashSet::new();

    for profile in profiles {
        bundle.found_browsers.push(profile.label.to_string());

        let bm_path = profile.profile_dir.join("Bookmarks");
        if bm_path.exists() {
            import_bookmarks(&bm_path, &mut bundle.bookmarks);
        }

        let hist_path = profile.profile_dir.join("History");
        if hist_path.exists() {
            import_history(&hist_path, profile.label, &mut bundle.history);
        }

        let login_path = profile.profile_dir.join("Login Data");
        if login_path.exists() {
            let master_key = load_master_key(&profile.local_state);
            let (creds, skipped) = import_passwords(&login_path, profile.label, master_key.as_deref());
            bundle.credentials.extend(creds);
            bundle.skipped_v20 += skipped;
        }

        let web_data_path = profile.profile_dir.join("Web Data");
        if web_data_path.exists() {
            import_autofill_emails(&web_data_path, profile.label, &mut seen_emails);
        }
    }

    bundle.autofill_emails = seen_emails.into_iter().collect();
    bundle.autofill_emails.sort();

    if !bundle.autofill_emails.is_empty() {
        save_imported_emails(&bundle.autofill_emails);
    }

    if bundle.skipped_v20 > 0 {
        bundle.notes.push(format!(
            "{} şifre v20 (App-Bound) şifrelemeli olduğu için çözülemedi. Tarayıcınızdan CSV olarak dışa aktarıp \"CSV’den içe aktar\" düğmesini kullanın.",
            bundle.skipped_v20
        ));
    }

    bundle
}

pub fn save_imported_emails(emails: &[String]) {
    let path = storage::data_dir().join("imported_emails.json");
    let mut existing: HashSet<String> = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_default()
        .into_iter()
        .collect();
    for e in emails {
        existing.insert(e.clone());
    }
    let mut merged: Vec<String> = existing.into_iter().collect();
    merged.sort();
    if let Ok(json) = serde_json::to_string_pretty(&merged) {
        let _ = fs::write(path, json);
    }
}

fn copy_to_temp(src: &Path, tag: &str) -> Option<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dest = std::env::temp_dir().join(format!("vela_import_{tag}_{stamp}.sqlite"));
    fs::copy(src, &dest).ok()?;
    Some(dest)
}

fn webkit_to_unix(micros: i64) -> u64 {
    if micros <= 0 {
        return SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
    }
    let secs = (micros as u64) / 1_000_000;
    secs.saturating_sub(11_644_473_600)
}

fn import_bookmarks(path: &Path, out: &mut Vec<Bookmark>) {
    let Ok(raw) = fs::read_to_string(path) else {
        return;
    };
    let Ok(json) = serde_json::from_str::<Value>(&raw) else {
        return;
    };
    if let Some(roots) = json.get("roots").and_then(|v| v.as_object()) {
        for key in ["bookmark_bar", "other", "synced"] {
            if let Some(node) = roots.get(key) {
                walk_bookmark_node(node, out);
            }
        }
    }
}

fn walk_bookmark_node(node: &Value, out: &mut Vec<Bookmark>) {
    let kind = node.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if kind == "url" {
        let url = node
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        if url.starts_with("http://") || url.starts_with("https://") {
            let title = node
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(url)
                .trim();
            out.push(Bookmark {
                title: if title.is_empty() {
                    url.to_string()
                } else {
                    title.to_string()
                },
                url: url.to_string(),
            });
        }
        return;
    }
    if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
        for child in children {
            walk_bookmark_node(child, out);
        }
    }
}

fn import_history(src: &Path, label: &str, out: &mut Vec<HistoryEntry>) {
    let Some(tmp) = copy_to_temp(src, &format!("hist_{}", label.replace(' ', ""))) else {
        return;
    };
    if let Ok(conn) = Connection::open_with_flags(&tmp, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        if let Ok(mut stmt) = conn.prepare(
            "SELECT title, url, last_visit_time FROM urls WHERE url LIKE 'http%' ORDER BY last_visit_time DESC LIMIT 300",
        ) {
            if let Ok(rows) = stmt.query_map([], |row| {
                let title: String = row.get(0).unwrap_or_default();
                let url: String = row.get(1).unwrap_or_default();
                let visit: i64 = row.get(2).unwrap_or(0);
                Ok((title, url, visit))
            }) {
                for row in rows.flatten() {
                    if !row.1.is_empty() {
                        out.push(HistoryEntry {
                            title: if row.0.trim().is_empty() {
                                row.1.clone()
                            } else {
                                row.0
                            },
                            url: row.1,
                            timestamp: webkit_to_unix(row.2),
                        });
                    }
                }
            }
        }
    }
    let _ = fs::remove_file(tmp);
}

fn import_autofill_emails(src: &Path, label: &str, seen: &mut HashSet<String>) {
    let Some(tmp) = copy_to_temp(src, &format!("web_{}", label.replace(' ', ""))) else {
        return;
    };
    if let Ok(conn) = Connection::open_with_flags(&tmp, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        if let Ok(mut stmt) = conn.prepare(
            "SELECT value FROM autofill WHERE value LIKE '%@%' LIMIT 500",
        ) {
            if let Ok(rows) = stmt.query_map([], |row| row.get::<_, String>(0)) {
                for val in rows.flatten() {
                    let clean = val.trim().to_lowercase();
                    if clean.contains('@') && clean.contains('.') && !clean.contains(' ') {
                        seen.insert(clean);
                    }
                }
            }
        }
    }
    let _ = fs::remove_file(tmp);
}

fn import_passwords(
    src: &Path,
    label: &str,
    master_key: Option<&[u8]>,
) -> (Vec<ImportedCredential>, usize) {
    let mut creds = Vec::new();
    let mut skipped_v20 = 0usize;

    let Some(tmp) = copy_to_temp(src, &format!("login_{}", label.replace(' ', ""))) else {
        return (creds, skipped_v20);
    };

    if let Ok(conn) = Connection::open_with_flags(&tmp, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        if let Ok(mut stmt) = conn.prepare(
            "SELECT origin_url, username_value, password_value, date_created FROM logins WHERE blacklisted_by_user = 0",
        ) {
            if let Ok(rows) = stmt.query_map([], |row| {
                let origin_url: String = row.get(0).unwrap_or_default();
                let username: String = row.get(1).unwrap_or_default();
                let enc: Vec<u8> = row.get(2).unwrap_or_default();
                let created: i64 = row.get(3).unwrap_or(0);
                Ok((origin_url, username, enc, created))
            }) {
                for (origin_url, username, enc, created) in rows.flatten() {
                    if enc.is_empty() {
                        continue;
                    }
                    let Some(origin) = vault::extract_origin(&origin_url) else {
                        continue;
                    };
                    if !vault::is_allowed_origin(&origin) {
                        continue;
                    }
                    if enc.starts_with(b"v20") {
                        skipped_v20 += 1;
                        continue;
                    }
                    if let Some(pw) = decrypt_password(&enc, master_key) {
                        if !pw.is_empty() {
                            creds.push(ImportedCredential {
                                origin,
                                username,
                                password: pw,
                                updated_at: webkit_to_unix(created),
                            });
                        }
                    }
                }
            }
        }
    }

    let _ = fs::remove_file(tmp);
    (creds, skipped_v20)
}

fn load_master_key(local_state_path: &Path) -> Option<Vec<u8>> {
    let raw = fs::read_to_string(local_state_path).ok()?;
    let json: Value = serde_json::from_str(&raw).ok()?;
    let enc_b64 = json
        .get("os_crypt")
        .and_then(|o| o.get("encrypted_key"))
        .and_then(|k| k.as_str())?;
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(enc_b64)
        .ok()?;
    if decoded.len() < 5 || &decoded[..5] != b"DPAPI" {
        return None;
    }
    dpapi_unprotect(&decoded[5..])
}

fn decrypt_password(encrypted: &[u8], master_key: Option<&[u8]>) -> Option<String> {
    if (encrypted.starts_with(b"v10") || encrypted.starts_with(b"v11")) && encrypted.len() > 15 {
        let key = master_key?;
        if key.len() != 32 {
            return None;
        }
        let cipher = Aes256Gcm::new_from_slice(key).ok()?;
        let nonce = Nonce::from_slice(&encrypted[3..15]);
        let plain = cipher.decrypt(nonce, &encrypted[15..]).ok()?;
        return String::from_utf8(plain).ok();
    }
    let plain = dpapi_unprotect(encrypted)?;
    String::from_utf8(plain).ok()
}

#[cfg(target_os = "windows")]
fn dpapi_unprotect(data: &[u8]) -> Option<Vec<u8>> {
    use core::ffi::c_void;
    use core::ptr;

    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptUnprotectData(
            p_data_in: *const DataBlob,
            ppsz_data_descr: *mut *mut u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *const c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
    }

    if data.is_empty() {
        return None;
    }

    let in_blob = DataBlob {
        cb_data: u32::try_from(data.len()).ok()?,
        pb_data: data.as_ptr() as *mut u8,
    };
    let mut out_blob = DataBlob {
        cb_data: 0,
        pb_data: ptr::null_mut(),
    };

    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

    unsafe {
        let ok = CryptUnprotectData(
            &in_blob,
            ptr::null_mut(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        );
        if ok == 0 || out_blob.pb_data.is_null() {
            return None;
        }
        let bytes = std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize).to_vec();
        LocalFree(out_blob.pb_data as *mut c_void);
        Some(bytes)
    }
}

#[cfg(not(target_os = "windows"))]
fn dpapi_unprotect(_data: &[u8]) -> Option<Vec<u8>> {
    None
}

/// Tırnaklı alanları (virgül, satır sonu, "") destekleyen CSV okuyucu.
fn csv_rows(text: &str) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut field, mut quoted) = (Vec::new(), Vec::new(), String::new(), false);
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => field.push(chars.next().unwrap_or('"')),
            '"' if quoted => quoted = false,
            '"' if field.is_empty() => quoted = true,
            ',' if !quoted => row.push(std::mem::take(&mut field)),
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            '\r' if !quoted => {}
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// Chrome, Edge, Brave, Opera ve Firefox dışa aktarımları: (origin, kullanıcı, parola).
pub fn parse_password_csv(text: &str) -> Result<Vec<(String, String, String)>, String> {
    let rows = csv_rows(text);
    let head = rows.first().ok_or("Dosya boş.")?;
    let col = |n: &str| head.iter().position(|h| h.trim().eq_ignore_ascii_case(n));
    let (Some(url), Some(user), Some(pass)) = (col("url"), col("username"), col("password")) else {
        return Err("CSV başlığında url, username ve password sütunları olmalı.".into());
    };
    Ok(rows[1..]
        .iter()
        .filter_map(|r| {
            let origin = crate::vault::extract_origin(r.get(url)?)?;
            Some((origin, r.get(user)?.clone(), r.get(pass)?.clone()))
        })
        .collect())
}

#[cfg(test)]
mod csv_tests {
    #[test]
    fn tirnakli_alanlar() {
        let csv = "name,url,username,password\r\nA,https://a.com/x,ali,\"p,\"\"q\"\r\n";
        let got = super::parse_password_csv(csv).unwrap();
        assert_eq!(got, vec![("https://a.com".into(), "ali".into(), "p,\"q".into())]);
    }
}
