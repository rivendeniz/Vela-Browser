use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const DEFAULT_GITHUB_REPO: &str = match option_env!("VELA_GITHUB_REPO") {
    Some(r) => r,
    None => "",
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shortcut {
    pub title: String,
    pub url: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadEntry {
    pub filename: String,
    pub url: String,
    pub path: String,
    pub status: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionTab {
    pub url: String,
    pub title: String,
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub search_engine: String,
    pub home_page: String,
    pub theme: String,
    pub show_bookmarks_bar: bool,
    pub restore_session: bool,
    pub adblock_enabled: bool,
    pub youtube_adblock: bool,
    pub twitch_adblock: bool,
    pub kick_adblock: bool,
    pub block_cookie_banners: bool,
    pub anti_fingerprint: bool,
    pub allowlist: Vec<String>,
    pub auto_save_passwords: bool,
    pub auto_update_check: bool,
    pub github_repo: String,
    pub total_blocked: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            search_engine: "google".to_string(),
            home_page: "vela://yeni".to_string(),
            theme: "aurora".to_string(),
            show_bookmarks_bar: false,
            restore_session: true,
            adblock_enabled: true,
            youtube_adblock: true,
            twitch_adblock: true,
            kick_adblock: true,
            block_cookie_banners: true,
            anti_fingerprint: true,
            allowlist: Vec::new(),
            auto_save_passwords: true,
            auto_update_check: true,
            github_repo: DEFAULT_GITHUB_REPO.to_string(),
            total_blocked: 0,
        }
    }
}

impl Settings {
    pub fn effective_repo(&self) -> Option<String> {
        let trimmed = self.github_repo.trim();
        if !trimmed.is_empty() && trimmed.contains('/') {
            return Some(trimmed.to_string());
        }
        let baked = DEFAULT_GITHUB_REPO.trim();
        if !baked.is_empty() && baked.contains('/') {
            return Some(baked.to_string());
        }
        None
    }

    pub fn search_url(&self, query: &str) -> String {
        let encoded = encode_query(query);
        let (host, path) = match self.search_engine.as_str() {
            "duckduckgo" => ("duckduckgo.com", "/?q="),
            "brave" => ("search.brave.com", "/search?q="),
            "bing" => ("www.bing.com", "/search?q="),
            "yandex" => ("yandex.com.tr", "/search/?text="),
            _ => ("www.google.com", "/search?q="),
        };
        format!("https://{host}{path}{encoded}")
    }
}

fn encode_query(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn data_dir() -> PathBuf {
    let base = dirs::data_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("VELA");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn downloads_dir() -> PathBuf {
    dirs::download_dir().unwrap_or_else(|| data_dir().join("Indirilenler"))
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn bookmarks_path() -> PathBuf {
    data_dir().join("bookmarks.json")
}

pub fn shortcuts_path() -> PathBuf {
    data_dir().join("shortcuts.json")
}

pub fn history_path() -> PathBuf {
    data_dir().join("history.json")
}

pub fn downloads_path() -> PathBuf {
    data_dir().join("downloads.json")
}

pub fn session_path() -> PathBuf {
    data_dir().join("session.json")
}

pub fn load_settings() -> Settings {
    fs::read_to_string(settings_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &Settings) {
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(settings_path(), json);
    }
}

pub fn load_bookmarks() -> Vec<Bookmark> {
    fs::read_to_string(bookmarks_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(default_bookmarks)
}

pub fn save_bookmarks(bookmarks: &[Bookmark]) {
    if let Ok(json) = serde_json::to_string_pretty(bookmarks) {
        let _ = fs::write(bookmarks_path(), json);
    }
}

fn default_bookmarks() -> Vec<Bookmark> {
    vec![
        Bookmark {
            title: "YouTube".into(),
            url: ["https://", "www.youtube.com"].concat(),
        },
        Bookmark {
            title: "Twitch".into(),
            url: ["https://", "www.twitch.tv"].concat(),
        },
        Bookmark {
            title: "Kick".into(),
            url: ["https://", "kick.com"].concat(),
        },
        Bookmark {
            title: "GitHub".into(),
            url: ["https://", "github.com"].concat(),
        },
    ]
}

pub fn load_shortcuts() -> Vec<Shortcut> {
    fs::read_to_string(shortcuts_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(default_shortcuts)
}

pub fn save_shortcuts(shortcuts: &[Shortcut]) {
    if let Ok(json) = serde_json::to_string_pretty(shortcuts) {
        let _ = fs::write(shortcuts_path(), json);
    }
}

fn default_shortcuts() -> Vec<Shortcut> {
    vec![
        Shortcut {
            title: "YouTube".into(),
            url: ["https://", "www.youtube.com"].concat(),
            color: "#EF4444".into(),
        },
        Shortcut {
            title: "Twitch".into(),
            url: ["https://", "www.twitch.tv"].concat(),
            color: "#8B5CF6".into(),
        },
        Shortcut {
            title: "Kick".into(),
            url: ["https://", "kick.com"].concat(),
            color: "#22C55E".into(),
        },
        Shortcut {
            title: "GitHub".into(),
            url: ["https://", "github.com"].concat(),
            color: "#38BDF8".into(),
        },
    ]
}

pub fn load_history() -> Vec<HistoryEntry> {
    fs::read_to_string(history_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_history(history: &[HistoryEntry]) {
    let trimmed: &[HistoryEntry] = if history.len() > 800 {
        &history[history.len() - 800..]
    } else {
        history
    };
    if let Ok(json) = serde_json::to_string_pretty(trimmed) {
        let _ = fs::write(history_path(), json);
    }
}

pub fn load_downloads() -> Vec<DownloadEntry> {
    fs::read_to_string(downloads_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_downloads(downloads: &[DownloadEntry]) {
    let trimmed: &[DownloadEntry] = if downloads.len() > 150 {
        &downloads[downloads.len() - 150..]
    } else {
        downloads
    };
    if let Ok(json) = serde_json::to_string_pretty(trimmed) {
        let _ = fs::write(downloads_path(), json);
    }
}

pub fn load_session() -> Vec<SessionTab> {
    fs::read_to_string(session_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_session(tabs: &[SessionTab]) {
    if let Ok(json) = serde_json::to_string_pretty(tabs) {
        let _ = fs::write(session_path(), json);
    }
}

pub fn pick_accent_color(seed: &str) -> String {
    const PALETTE: &[&str] = &[
        "#38BDF8", "#6366F1", "#A855F7", "#22C55E", "#F59E0B", "#EC4899", "#14B8A6", "#F97316",
    ];
    let hash = seed
        .bytes()
        .fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
    PALETTE[hash % PALETTE.len()].to_string()
}
