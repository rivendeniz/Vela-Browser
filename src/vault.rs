use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use url::Url;

/// VELA Şifre Kasası — yalnızca bu cihazda (%APPDATA%\VELA\vault.json) saklanır.
/// Şifreler hiçbir zaman günlüğe yazılmaz veya dış sunucuya gönderilmez.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedCredential {
    pub origin: String,
    pub username: String,
    pub password: String,
    pub updated_at: u64,
}

pub fn vault_path() -> PathBuf {
    crate::storage::data_dir().join("vault.json")
}

pub fn load_vault() -> Vec<SavedCredential> {
    fs::read_to_string(vault_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_vault(entries: &[SavedCredential]) {
    if let Ok(json) = serde_json::to_string_pretty(entries) {
        let _ = fs::write(vault_path(), json);
    }
}

pub fn is_allowed_origin(origin: &str) -> bool {
    let Ok(parsed) = Url::parse(origin) else {
        return false;
    };
    if parsed.scheme() == "https" {
        return parsed.host_str().is_some();
    }
    if parsed.scheme() == "http" {
        if let Some(host) = parsed.host_str() {
            return host == "localhost" || host == "127.0.0.1";
        }
    }
    false
}

pub fn extract_origin(raw_url: &str) -> Option<String> {
    let parsed = Url::parse(raw_url).ok()?;
    let origin = parsed.origin().ascii_serialization();
    if origin == "null" {
        None
    } else {
        Some(origin)
    }
}

pub fn upsert_credential(
    entries: &mut Vec<SavedCredential>,
    origin: String,
    username: String,
    password: String,
    updated_at: u64,
) -> Option<bool> {
    if password.is_empty() || !is_allowed_origin(&origin) {
        return None;
    }
    let clean_user = username.trim().to_string();
    if let Some(existing) = entries
        .iter_mut()
        .find(|e| e.origin == origin && e.username == clean_user)
    {
        if existing.password == password {
            return Some(false);
        }
        existing.password = password;
        existing.updated_at = updated_at;
        save_vault(entries);
        return Some(true);
    }
    entries.push(SavedCredential {
        origin,
        username: clean_user,
        password,
        updated_at,
    });
    save_vault(entries);
    Some(true)
}

pub fn find_for_origin<'a>(
    entries: &'a [SavedCredential],
    origin: &str,
) -> Option<&'a SavedCredential> {
    entries
        .iter()
        .filter(|e| e.origin == origin)
        .max_by_key(|e| e.updated_at)
}

/// Web sayfalarına enjekte edilen otomatik şifre yakalama betiği.
/// Yalnızca HTTPS (veya localhost) üzerinde dolu şifre alanlarını yakalar.
pub fn build_capture_script(enabled: bool) -> String {
    if !enabled {
        return String::new();
    }

    r#"
(function() {
  'use strict';
  if (window.__VELA_VAULT_INIT__) return;
  window.__VELA_VAULT_INIT__ = true;

  function isSecureOrigin() {
    const p = location.protocol;
    const h = (location.hostname || '').toLowerCase();
    return p === 'https:' || (p === 'http:' && (h === 'localhost' || h === '127.0.0.1'));
  }

  function findUsername(root) {
    const selectors = [
      'input[autocomplete="username"]',
      'input[type="email"]',
      'input[name*="user" i]',
      'input[name*="email" i]',
      'input[name*="login" i]',
      'input[id*="user" i]',
      'input[id*="email" i]',
      'input[type="text"]'
    ];
    for (const sel of selectors) {
      const el = root.querySelector(sel);
      if (el && el.value && el.value.trim().length > 0 && el.type !== 'password') {
        return el.value.trim();
      }
    }
    return '';
  }

  function captureFrom(root) {
    if (!isSecureOrigin()) return;
    if (!root || !root.querySelector) return;
    const passInput = root.querySelector('input[type="password"]');
    if (!passInput || !passInput.value || passInput.value.length === 0) return;
    const username = findUsername(root) || findUsername(document);
    if (window.ipc && typeof window.ipc.postMessage === 'function') {
      try {
        window.ipc.postMessage(JSON.stringify({
          type: 'save_password',
          origin: location.origin,
          username: username,
          password: passInput.value
        }));
      } catch (_) {}
    }
  }

  document.addEventListener('submit', (e) => {
    captureFrom(e.target);
  }, true);

  document.addEventListener('click', (e) => {
    const btn = e.target && e.target.closest ? e.target.closest('button[type="submit"], input[type="submit"], button') : null;
    if (!btn) return;
    const form = btn.closest('form') || document;
    captureFrom(form);
  }, true);

  document.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && e.target && e.target.type === 'password') {
      captureFrom(e.target.closest('form') || document);
    }
  }, true);
})();
"#
    .to_string()
}

/// Yalnızca birebir aynı origin için güvenli otomatik doldurma betiği üretir.
pub fn build_autofill_js(cred: &SavedCredential) -> Option<String> {
    let origin_json = serde_json::to_string(&cred.origin).ok()?;
    let user_json = serde_json::to_string(&cred.username).ok()?;
    let pass_json = serde_json::to_string(&cred.password).ok()?;

    Some(format!(
        r#"
(function() {{
  'use strict';
  if (location.origin !== {origin_json}) return;

  function setNativeValue(el, val) {{
    if (!el || el.value === val) return;
    const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value')?.set;
    if (setter) setter.call(el, val);
    else el.value = val;
    el.dispatchEvent(new Event('input', {{ bubbles: true }}));
    el.dispatchEvent(new Event('change', {{ bubbles: true }}));
  }}

  function tryFill() {{
    const passInput = document.querySelector('input[type="password"]');
    if (!passInput) return false;
    const form = passInput.closest('form') || document;
    const userSel = [
      'input[autocomplete="username"]',
      'input[type="email"]',
      'input[name*="user" i]',
      'input[name*="email" i]',
      'input[name*="login" i]',
      'input[type="text"]'
    ];
    if ({user_json}) {{
      for (const s of userSel) {{
        const u = form.querySelector(s);
        if (u && !u.value) {{
          setNativeValue(u, {user_json});
          break;
        }}
      }}
    }}
    if (!passInput.value) {{
      setNativeValue(passInput, {pass_json});
    }}
    return true;
  }}

  if (!tryFill()) {{
    let tries = 0;
    const timer = setInterval(() => {{
      tries++;
      if (tryFill() || tries > 10) clearInterval(timer);
    }}, 450);
  }}
}})();
"#
    ))
}
