#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accounts;
mod adblock;
mod downloader;
mod importer;
mod storage;
mod ui_chrome;
mod ui_newtab;
mod updater;
mod vault;

use serde::{Deserialize, Serialize};
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Fullscreen, Icon, WindowBuilder};
use url::Url;
use wry::{NewWindowResponse, Rect, WebView, WebViewBuilder};

const BASE_CHROME_HEIGHT: f64 = 84.0;
const BM_BAR_HEIGHT: f64 = 30.0;
const NEW_TAB_URL: &str = "vela://yeni";
// Sayfa odaktayken de tarayıcı kısayolları çalışsın.
const SHORTCUT_JS: &str = r#"addEventListener('keydown', e => {
  if (!e.isTrusted) return;
  const k = e.key.toLowerCase();
  if ((e.ctrlKey && !e.altKey && /^([tnwlkfrdhjpb0-9+=-]|tab)$/.test(k)) || k === 'f11' || k === 'f12') {
    e.preventDefault(); e.stopPropagation();
    window.ipc.postMessage(JSON.stringify({type:'shortcut', key:e.key, ctrl:e.ctrlKey, shift:e.shiftKey}));
  }
}, true);"#;

#[derive(Debug)]
enum UserEvent {
    ChromeIpc(String),
    ContentIpc { tab_id: usize, payload: String },
    TitleChanged { tab_id: usize, title: String },
    UrlChanged { tab_id: usize, url: String },
    PageFinished { tab_id: usize, url: String },
    OpenNewTab(String),
    DownloadStarted { filename: String, url: String, path: String },
    DownloadDone { filename: String, success: bool },
    CustomDownloadDone { label: String, result: Result<(String, String), String> },
    Toast(String),
    UpdateResult(Result<Option<updater::UpdateInfo>, String>, bool),
    InstallResult(Result<(), String>),
    ImportDone(importer::ImportBundle),
}

struct Tab {
    id: usize,
    title: String,
    url: String,
    blocked: u64,
    pinned: bool,
    muted: bool,
    incognito: bool,
    zoom: f64,
    loading: bool,
    webview: WebView,
}

#[derive(Serialize)]
struct TabDto {
    id: usize,
    title: String,
    url: String,
    blocked: u64,
    pinned: bool,
    muted: bool,
    incognito: bool,
    zoom: f64,
    is_video_site: bool,
    loading: bool,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum ChromeMsg {
    #[serde(rename = "chrome_ready")]
    ChromeReady,
    #[serde(rename = "new_tab")]
    NewTab { url: Option<String> },
    #[serde(rename = "new_incognito_tab")]
    NewIncognitoTab,
    #[serde(rename = "reopen_tab")]
    ReopenTab,
    #[serde(rename = "close_tab")]
    CloseTab { id: usize },
    #[serde(rename = "switch_tab")]
    SwitchTab { id: usize },
    #[serde(rename = "cycle_tab")]
    CycleTab { dir: i32 },
    #[serde(rename = "switch_index")]
    SwitchIndex { index: usize },
    #[serde(rename = "toggle_pin")]
    TogglePin { id: usize },
    #[serde(rename = "toggle_mute")]
    ToggleMute { id: usize },
    #[serde(rename = "zoom_set")]
    ZoomSet { delta: f64 },
    #[serde(rename = "find")]
    Find { query: String, backward: bool },
    #[serde(rename = "pip")]
    Pip,
    #[serde(rename = "print")]
    Print,
    #[serde(rename = "open_downloads")]
    OpenDownloads,
    #[serde(rename = "download_tab_page")]
    DownloadTabPage { id: Option<usize> },
    #[serde(rename = "download_tab_media")]
    DownloadTabMedia { id: Option<usize>, audio_only: bool },
    #[serde(rename = "download_custom_url")]
    DownloadCustomUrl { url: String, mode: String },
    #[serde(rename = "toggle_allowlist")]
    ToggleAllowlist,
    #[serde(rename = "navigate")]
    Navigate { url: String },
    #[serde(rename = "back")]
    Back,
    #[serde(rename = "forward")]
    Forward,
    #[serde(rename = "reload")]
    Reload,
    #[serde(rename = "account")]
    Account {
        action: String,
        #[serde(default)]
        name: String,
        #[serde(default)]
        password: String,
    },
    #[serde(rename = "import_csv")]
    ImportCsv { text: String },
    #[serde(rename = "stop")]
    Stop,
    #[serde(rename = "move_tab")]
    MoveTab { id: usize, to_id: usize },
    #[serde(rename = "devtools")]
    DevTools,
    #[serde(rename = "toggle_fullscreen")]
    ToggleFullscreen,
    #[serde(rename = "toggle_bookmark")]
    ToggleBookmark,
    #[serde(rename = "remove_bookmark")]
    RemoveBookmark { index: usize },
    #[serde(rename = "delete_password")]
    DeletePassword { index: usize },
    #[serde(rename = "clear_history")]
    ClearHistory,
    #[serde(rename = "toggle_setting")]
    ToggleSetting { key: String },
    #[serde(rename = "save_settings")]
    SaveSettings {
        search_engine: String,
        theme: String,
        github_repo: String,
    },
    #[serde(rename = "panel_toggle")]
    PanelToggle {
        open: bool,
        #[serde(default)]
        find: bool,
    },
    #[serde(rename = "check_update")]
    CheckUpdate,
    #[serde(rename = "install_update")]
    InstallUpdate,
    #[serde(rename = "import_browser")]
    ImportBrowser { source: String },
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum ContentMsg {
    #[serde(rename = "shortcut")]
    Shortcut { key: String, ctrl: bool, shift: bool },
    #[serde(rename = "ad_blocked")]
    AdBlocked { count: u64 },
    #[serde(rename = "newtab_nav")]
    NewTabNav { url: String },
    #[serde(rename = "add_shortcut")]
    AddShortcut { title: String, url: String },
    #[serde(rename = "remove_shortcut")]
    RemoveShortcut { index: usize },
    #[serde(rename = "save_password")]
    SavePassword {
        origin: String,
        username: String,
        password: String,
    },
}

fn chrome_height(settings: &storage::Settings) -> f64 {
    if settings.show_bookmarks_bar {
        BASE_CHROME_HEIGHT + BM_BAR_HEIGHT
    } else {
        BASE_CHROME_HEIGHT
    }
}

fn load_window_icon() -> Option<Icon> {
    let bytes = include_bytes!("../assets/vela.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

fn normalize_input(raw: &str, settings: &storage::Settings) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == NEW_TAB_URL {
        return NEW_TAB_URL.to_string();
    }
    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("file://")
    {
        return trimmed.to_string();
    }
    if !trimmed.contains(' ') && (trimmed.contains('.') || trimmed.starts_with("localhost")) {
        if Url::parse(&format!("https://{trimmed}")).is_ok() {
            return format!("https://{trimmed}");
        }
    }
    settings.search_url(trimmed)
}

fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn content_rect(window: &tao::window::Window, settings: &storage::Settings) -> Rect {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    let ch = chrome_height(settings);
    let h = (size.height - ch).max(100.0);
    Rect {
        position: LogicalPosition::new(0.0, ch).into(),
        size: LogicalSize::new(size.width.max(200.0), h).into(),
    }
}

fn chrome_rect(
    window: &tao::window::Window,
    settings: &storage::Settings,
    expanded: bool,
) -> Rect {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    let ch = chrome_height(settings);
    let h = if expanded {
        size.height.max(ch)
    } else {
        ch
    };
    Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: LogicalSize::new(size.width.max(200.0), h).into(),
    }
}

fn render_newtab(
    wv: &WebView,
    shortcuts: &[storage::Shortcut],
    settings: &storage::Settings,
    vault_len: usize,
) {
    let _ = wv.load_html(&ui_newtab::build_newtab_html(
        shortcuts,
        settings.total_blocked,
        vault_len,
        &settings.theme,
        updater::CURRENT_VERSION,
    ));
}

#[allow(clippy::too_many_arguments)]
fn spawn_tab_webview(
    window: &tao::window::Window,
    tab_id: usize,
    target_url: &str,
    incognito: bool,
    settings: &storage::Settings,
    shortcuts: &[storage::Shortcut],
    vault_len: usize,
    proxy: EventLoopProxy<UserEvent>,
) -> wry::Result<WebView> {
    let shield_script = adblock::build_init_script(
        settings.adblock_enabled,
        settings.youtube_adblock,
        settings.twitch_adblock,
        settings.kick_adblock,
        settings.block_cookie_banners,
        settings.anti_fingerprint,
        &settings.allowlist,
    );
    let vault_script = if incognito {
        String::new()
    } else {
        vault::build_capture_script(settings.auto_save_passwords)
    };

    let p_ipc = proxy.clone();
    let p_title = proxy.clone();
    let p_load = proxy.clone();
    let p_new = proxy.clone();
    let p_dl_start = proxy.clone();
    let p_dl_done = proxy.clone();

    let mut builder = WebViewBuilder::new()
        .with_bounds(content_rect(window, settings))
        .with_visible(true)
        .with_autoplay(true)
        .with_devtools(true)
        .with_incognito(incognito)
        .with_background_color((6, 9, 17, 255))
        .with_initialization_script(SHORTCUT_JS)
        .with_ipc_handler(move |req| {
            let _ = p_ipc.send_event(UserEvent::ContentIpc {
                tab_id,
                payload: req.body().to_string(),
            });
        })
        .with_document_title_changed_handler(move |title| {
            let _ = p_title.send_event(UserEvent::TitleChanged { tab_id, title });
        })
        .with_on_page_load_handler(move |event, url| match event {
            wry::PageLoadEvent::Started => {
                let _ = p_load.send_event(UserEvent::UrlChanged { tab_id, url });
            }
            wry::PageLoadEvent::Finished => {
                let _ = p_load.send_event(UserEvent::PageFinished { tab_id, url });
            }
        })
        .with_new_window_req_handler(move |url, _features| {
            let _ = p_new.send_event(UserEvent::OpenNewTab(url));
            NewWindowResponse::Deny
        })
        .with_download_started_handler(move |url, path| {
            let filename = url
                .split('/')
                .last()
                .and_then(|s| s.split('?').next())
                .filter(|s| !s.is_empty())
                .unwrap_or("indirilen_dosya")
                .to_string();
            // Var olan dosyanın üzerine yazma: "ad (1).uzanti"
            let dir = storage::downloads_dir();
            let mut dest = dir.join(&filename);
            let (stem, ext) = match filename.rsplit_once('.') {
                Some((s, e)) => (s.to_string(), format!(".{e}")),
                None => (filename.clone(), String::new()),
            };
            let mut n = 1;
            while dest.exists() {
                dest = dir.join(format!("{stem} ({n}){ext}"));
                n += 1;
            }
            let path_str = dest.to_string_lossy().to_string();
            *path = dest;
            let _ = p_dl_start.send_event(UserEvent::DownloadStarted {
                filename,
                url,
                path: path_str,
            });
            true
        })
        .with_download_completed_handler(move |_url, path, success| {
            let name = path
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
                .unwrap_or_else(|| "Dosya".to_string());
            let _ = p_dl_done.send_event(UserEvent::DownloadDone {
                filename: name,
                success,
            });
        });

    if !shield_script.is_empty() {
        builder = builder.with_initialization_script(&shield_script);
    }
    if !vault_script.is_empty() {
        builder = builder.with_initialization_script(&vault_script);
    }

    if target_url == NEW_TAB_URL {
        builder = builder.with_html(ui_newtab::build_newtab_html(
            shortcuts,
            settings.total_blocked,
            vault_len,
            &settings.theme,
            updater::CURRENT_VERSION,
        ));
    } else {
        builder = builder.with_url(target_url);
    }

    builder.build_as_child(window)
}

#[allow(clippy::too_many_arguments)]
fn push_state(
    chrome: &WebView,
    tabs: &[Tab],
    active_id: usize,
    settings: &storage::Settings,
    bookmarks: &[storage::Bookmark],
    history: &[storage::HistoryEntry],
    vault_entries: &[vault::SavedCredential],
    downloads: &[storage::DownloadEntry],
    available_update: &Option<updater::UpdateInfo>,
) {
    let tab_dtos: Vec<TabDto> = tabs
        .iter()
        .map(|t| TabDto {
            id: t.id,
            title: t.title.clone(),
            url: t.url.clone(),
            blocked: t.blocked,
            pinned: t.pinned,
            muted: t.muted,
            incognito: t.incognito,
            zoom: t.zoom,
            loading: t.loading,
            is_video_site: downloader::is_video_site(&t.url),
        })
        .collect();

    let payload = json!({
        "tabs": tab_dtos,
        "activeId": active_id,
        "version": updater::CURRENT_VERSION,
        "account": accounts::current_name(),
        "settings": settings,
        "bookmarks": bookmarks,
        "history": history,
        "vault": vault_entries,
        "downloads": downloads,
        "update": available_update,
    });

    if let Ok(json_str) = serde_json::to_string(&payload) {
        let _ = chrome.evaluate_script(&format!(
            "window.renderState && window.renderState({json_str});"
        ));
    }
}

fn send_toast(chrome: &WebView, text: &str) {
    if let Ok(json_str) = serde_json::to_string(text) {
        let _ = chrome.evaluate_script(&format!(
            "window.showToast && window.showToast({json_str});"
        ));
    }
}

fn relayout(
    window: &tao::window::Window,
    chrome: &WebView,
    tabs: &[Tab],
    settings: &storage::Settings,
    panel_open: bool,
) {
    let _ = chrome.set_bounds(chrome_rect(window, settings, panel_open));
    let rect = content_rect(window, settings);
    for t in tabs {
        let _ = t.webview.set_bounds(rect);
    }
}

fn save_current_session(tabs: &[Tab]) {
    let session: Vec<storage::SessionTab> = tabs
        .iter()
        .filter(|t| !t.incognito)
        .map(|t| storage::SessionTab {
            url: t.url.clone(),
            title: t.title.clone(),
            pinned: t.pinned,
        })
        .collect();
    storage::save_session(&session);
}

fn spawn_update_check(repo: String, proxy: EventLoopProxy<UserEvent>, manual: bool) {
    std::thread::spawn(move || {
        let res = updater::check_for_updates(&repo);
        let _ = proxy.send_event(UserEvent::UpdateResult(res, manual));
    });
}

fn spawn_page_download(
    url: String,
    title: String,
    label: String,
    proxy: EventLoopProxy<UserEvent>,
) {
    std::thread::spawn(move || {
        let res = downloader::save_webpage(&url, &title)
            .map(|(fname, path)| (fname, path.to_string_lossy().to_string()));
        let _ = proxy.send_event(UserEvent::CustomDownloadDone { label, result: res });
    });
}

fn spawn_media_download(
    url: String,
    audio_only: bool,
    label: String,
    proxy: EventLoopProxy<UserEvent>,
) {
    std::thread::spawn(move || {
        let p_status = proxy.clone();
        let res = downloader::download_media(&url, audio_only, |msg| {
            let _ = p_status.send_event(UserEvent::Toast(msg.to_string()));
        })
        .map(|(fname, path)| (fname, path.to_string_lossy().to_string()));
        let _ = proxy.send_event(UserEvent::CustomDownloadDone { label, result: res });
    });
}

fn main() {
    accounts::apply_web_profile();
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title("VELA Tarayıcı")
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(640.0, 480.0));

    if let Some(icon) = load_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }

    let window = wb.build(&event_loop).expect("Pencere oluşturulamadı");

    let mut settings = storage::load_settings();
    let mut bookmarks = storage::load_bookmarks();
    let mut shortcuts = storage::load_shortcuts();
    let mut history = storage::load_history();
    let mut downloads = storage::load_downloads();
    let mut vault_entries = vault::load_vault();
    let mut closed_tabs: Vec<(String, String)> = Vec::new();
    let mut available_update: Option<updater::UpdateInfo> = None;
    let mut panel_open = false;

    let p_chrome = proxy.clone();
    let chrome = WebViewBuilder::new()
        .with_bounds(chrome_rect(&window, &settings, false))
        .with_background_color((6, 9, 17, 255))
        .with_html(ui_chrome::build_chrome_html())
        .with_ipc_handler(move |req| {
            let _ = p_chrome.send_event(UserEvent::ChromeIpc(req.body().to_string()));
        })
        .build_as_child(&window)
        .expect("Tarayıcı arayüzü oluşturulamadı");

    let mut next_tab_id: usize = 1;
    let mut tabs: Vec<Tab> = Vec::new();

    // Oturum geri yükleme
    let initial_session = if settings.restore_session {
        storage::load_session()
    } else {
        Vec::new()
    };

    if initial_session.is_empty() {
        if let Ok(wv) = spawn_tab_webview(
            &window,
            next_tab_id,
            NEW_TAB_URL,
            false,
            &settings,
            &shortcuts,
            vault_entries.len(),
            proxy.clone(),
        ) {
            tabs.push(Tab {
                id: next_tab_id,
                title: "Yeni Sekme".to_string(),
                url: NEW_TAB_URL.to_string(),
                blocked: 0,
                pinned: false,
                muted: false,
                incognito: false,
                zoom: 1.0,
                loading: false,
                webview: wv,
            });
            next_tab_id += 1;
        }
    } else {
        for st in initial_session.into_iter().take(12) {
            let target = normalize_input(&st.url, &settings);
            if let Ok(wv) = spawn_tab_webview(
                &window,
                next_tab_id,
                &target,
                false,
                &settings,
                &shortcuts,
                vault_entries.len(),
                proxy.clone(),
            ) {
                tabs.push(Tab {
                    id: next_tab_id,
                    title: if st.title.trim().is_empty() {
                        "Yeni Sekme".to_string()
                    } else {
                        st.title
                    },
                    url: target,
                    blocked: 0,
                    pinned: st.pinned,
                    muted: false,
                    incognito: false,
                    zoom: 1.0,
                    loading: false,
                    webview: wv,
                });
                next_tab_id += 1;
            }
        }
    }

    let mut active_id: usize = tabs.last().map(|t| t.id).unwrap_or(1);
    for t in &tabs {
        let _ = t.webview.set_visible(t.id == active_id);
    }

    if settings.auto_update_check {
        if let Some(repo) = settings.effective_repo() {
            spawn_update_check(repo, proxy.clone(), false);
        }
    }

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    storage::save_settings(&settings);
                    storage::save_history(&history);
                    storage::save_downloads(&downloads);
                    save_current_session(&tabs);
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    relayout(&window, &chrome, &tabs, &settings, panel_open);
                }
                _ => {}
            },
            Event::UserEvent(user_event) => match user_event {
                UserEvent::ChromeIpc(raw) => {
                    let Ok(msg) = serde_json::from_str::<ChromeMsg>(&raw) else {
                        return;
                    };
                    let mut should_push = true;
                    match msg {
                        ChromeMsg::ChromeReady => {}
                        ChromeMsg::NewTab { url } => {
                            let target = normalize_input(
                                url.as_deref().unwrap_or(NEW_TAB_URL),
                                &settings,
                            );
                            if let Ok(wv) = spawn_tab_webview(
                                &window,
                                next_tab_id,
                                &target,
                                false,
                                &settings,
                                &shortcuts,
                                vault_entries.len(),
                                proxy.clone(),
                            ) {
                                for t in &tabs {
                                    let _ = t.webview.set_visible(false);
                                }
                                tabs.push(Tab {
                                    id: next_tab_id,
                                    title: if target == NEW_TAB_URL {
                                        "Yeni Sekme".into()
                                    } else {
                                        "Yükleniyor...".into()
                                    },
                                    url: target,
                                    blocked: 0,
                                    pinned: false,
                                    muted: false,
                                    incognito: false,
                                    zoom: 1.0,
                                    loading: false,
                                    webview: wv,
                                });
                                active_id = next_tab_id;
                                next_tab_id += 1;
                            }
                        }
                        ChromeMsg::NewIncognitoTab => {
                            if let Ok(wv) = spawn_tab_webview(
                                &window,
                                next_tab_id,
                                NEW_TAB_URL,
                                true,
                                &settings,
                                &shortcuts,
                                vault_entries.len(),
                                proxy.clone(),
                            ) {
                                for t in &tabs {
                                    let _ = t.webview.set_visible(false);
                                }
                                tabs.push(Tab {
                                    id: next_tab_id,
                                    title: "Gizli Sekme".into(),
                                    url: NEW_TAB_URL.into(),
                                    blocked: 0,
                                    pinned: false,
                                    muted: false,
                                    incognito: true,
                                    zoom: 1.0,
                                    loading: false,
                                    webview: wv,
                                });
                                active_id = next_tab_id;
                                next_tab_id += 1;
                                send_toast(&chrome, "Gizli sekme açıldı (geçmiş kaydedilmez).");
                            }
                        }
                        ChromeMsg::ReopenTab => {
                            if let Some((url, title)) = closed_tabs.pop() {
                                if let Ok(wv) = spawn_tab_webview(
                                    &window,
                                    next_tab_id,
                                    &url,
                                    false,
                                    &settings,
                                    &shortcuts,
                                    vault_entries.len(),
                                    proxy.clone(),
                                ) {
                                    for t in &tabs {
                                        let _ = t.webview.set_visible(false);
                                    }
                                    tabs.push(Tab {
                                        id: next_tab_id,
                                        title,
                                        url,
                                        blocked: 0,
                                        pinned: false,
                                        muted: false,
                                        incognito: false,
                                        zoom: 1.0,
                                        loading: false,
                                        webview: wv,
                                    });
                                    active_id = next_tab_id;
                                    next_tab_id += 1;
                                }
                            } else {
                                send_toast(&chrome, "Geri açılacak sekme yok.");
                            }
                        }
                        ChromeMsg::CloseTab { id } => {
                            if let Some(pos) = tabs.iter().position(|t| t.id == id) {
                                if tabs[pos].pinned {
                                    send_toast(&chrome, "Sabitlenmiş sekme önce çözülmeli.");
                                } else if tabs.len() <= 1 {
                                    let t = &mut tabs[0];
                                    if !t.incognito && t.url != NEW_TAB_URL {
                                        closed_tabs.push((t.url.clone(), t.title.clone()));
                                    }
                                    t.url = NEW_TAB_URL.into();
                                    t.title = "Yeni Sekme".into();
                                    t.blocked = 0;
                                    t.zoom = 1.0;
                                    render_newtab(
                                        &t.webview,
                                        &shortcuts,
                                        &settings,
                                        vault_entries.len(),
                                    );
                                } else {
                                    let removed = tabs.remove(pos);
                                    if !removed.incognito && removed.url != NEW_TAB_URL {
                                        closed_tabs.push((removed.url, removed.title));
                                    }
                                    if active_id == id {
                                        let new_pos = pos.min(tabs.len() - 1);
                                        active_id = tabs[new_pos].id;
                                    }
                                    for t in &tabs {
                                        let _ = t.webview.set_visible(t.id == active_id);
                                    }
                                }
                            }
                        }
                        ChromeMsg::SwitchTab { id } => {
                            if tabs.iter().any(|t| t.id == id) {
                                active_id = id;
                                for t in &tabs {
                                    let _ = t.webview.set_visible(t.id == active_id);
                                }
                            }
                        }
                        ChromeMsg::CycleTab { dir } => {
                            if tabs.len() > 1 {
                                if let Some(pos) = tabs.iter().position(|t| t.id == active_id) {
                                    let len = tabs.len() as i32;
                                    let next = ((pos as i32 + dir).rem_euclid(len)) as usize;
                                    active_id = tabs[next].id;
                                    for t in &tabs {
                                        let _ = t.webview.set_visible(t.id == active_id);
                                    }
                                }
                            }
                        }
                        ChromeMsg::SwitchIndex { index } => {
                            if let Some(t) = tabs.get(index) {
                                active_id = t.id;
                                for tab in &tabs {
                                    let _ = tab.webview.set_visible(tab.id == active_id);
                                }
                            }
                        }
                        ChromeMsg::TogglePin { id } => {
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                                t.pinned = !t.pinned;
                            }
                        }
                        ChromeMsg::ToggleMute { id } => {
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                                t.muted = !t.muted;
                                let js = format!(
                                    "document.querySelectorAll('video,audio').forEach(e=>e.muted={});",
                                    if t.muted { "true" } else { "false" }
                                );
                                let _ = t.webview.evaluate_script(&js);
                            }
                        }
                        ChromeMsg::ZoomSet { delta } => {
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                                if delta == 0.0 {
                                    t.zoom = 1.0;
                                } else {
                                    t.zoom = (t.zoom + delta).clamp(0.5, 2.5);
                                }
                                let js = format!(
                                    "document.documentElement.style.zoom='{}%';",
                                    (t.zoom * 100.0).round()
                                );
                                let _ = t.webview.evaluate_script(&js);
                            }
                        }
                        ChromeMsg::Find { query, backward } => {
                            should_push = false;
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                if let Ok(q_json) = serde_json::to_string(&query) {
                                    let js = format!(
                                        "window.find({q_json}, false, {}, true, false, false, false);",
                                        if backward { "true" } else { "false" }
                                    );
                                    let _ = t.webview.evaluate_script(&js);
                                }
                            }
                        }
                        ChromeMsg::Pip => {
                            should_push = false;
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                let _ = t.webview.evaluate_script(
                                    "const v=document.querySelector('video');if(v&&document.pictureInPictureEnabled){if(document.pictureInPictureElement)document.exitPictureInPicture();else v.requestPictureInPicture().catch(()=>{});}",
                                );
                            }
                        }
                        ChromeMsg::Print => {
                            should_push = false;
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                let _ = t.webview.evaluate_script("window.print();");
                            }
                        }
                        ChromeMsg::OpenDownloads => {
                            should_push = false;
                            let dir = storage::downloads_dir();
                            #[cfg(target_os = "windows")]
                            {
                                let _ = std::process::Command::new("explorer.exe")
                                    .arg(dir)
                                    .spawn();
                            }
                        }
                        ChromeMsg::DownloadTabPage { id } => {
                            let target_id = id.unwrap_or(active_id);
                            if let Some(t) = tabs.iter().find(|t| t.id == target_id) {
                                if t.url == NEW_TAB_URL || !t.url.starts_with("http") {
                                    send_toast(&chrome, "İndirilecek geçerli bir web sayfası yok.");
                                } else {
                                    let label = format!("{}.html", downloader::sanitize_filename(&t.title, "sayfa"));
                                    downloads.push(storage::DownloadEntry {
                                        filename: label.clone(),
                                        url: t.url.clone(),
                                        path: String::new(),
                                        status: "Sayfa indiriliyor...".to_string(),
                                        timestamp: now_ts(),
                                    });
                                    storage::save_downloads(&downloads);
                                    send_toast(&chrome, &format!("Sayfa indiriliyor: {label}"));
                                    spawn_page_download(t.url.clone(), t.title.clone(), label, proxy.clone());
                                }
                            }
                        }
                        ChromeMsg::DownloadTabMedia { id, audio_only } => {
                            let target_id = id.unwrap_or(active_id);
                            if let Some(t) = tabs.iter().find(|t| t.id == target_id) {
                                if t.url == NEW_TAB_URL || !t.url.starts_with("http") {
                                    send_toast(&chrome, "İndirilecek geçerli bir video bağlantısı yok.");
                                } else {
                                    let kind = if audio_only { "Ses" } else { "Video" };
                                    let label = format!("[{kind}] {}", downloader::sanitize_filename(&t.title, "medya"));
                                    downloads.push(storage::DownloadEntry {
                                        filename: label.clone(),
                                        url: t.url.clone(),
                                        path: String::new(),
                                        status: format!("{kind} indiriliyor..."),
                                        timestamp: now_ts(),
                                    });
                                    storage::save_downloads(&downloads);
                                    send_toast(&chrome, &format!("{kind} indirme başlatıldı..."));
                                    spawn_media_download(t.url.clone(), audio_only, label, proxy.clone());
                                }
                            }
                        }
                        ChromeMsg::DownloadCustomUrl { url, mode } => {
                            let trimmed = url.trim().to_string();
                            if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
                                send_toast(&chrome, "Lütfen http:// veya https:// ile başlayan geçerli bir adres girin.");
                            } else if mode == "page" {
                                let label = format!("sayfa_{}.html", now_ts() % 10000);
                                downloads.push(storage::DownloadEntry {
                                    filename: label.clone(),
                                    url: trimmed.clone(),
                                    path: String::new(),
                                    status: "Sayfa indiriliyor...".to_string(),
                                    timestamp: now_ts(),
                                });
                                storage::save_downloads(&downloads);
                                send_toast(&chrome, "Web sayfası indiriliyor...");
                                spawn_page_download(trimmed, String::new(), label, proxy.clone());
                            } else {
                                let audio_only = mode == "audio";
                                let kind = if audio_only { "Ses" } else { "Video" };
                                let label = format!("[{kind}] {}", now_ts() % 10000);
                                downloads.push(storage::DownloadEntry {
                                    filename: label.clone(),
                                    url: trimmed.clone(),
                                    path: String::new(),
                                    status: format!("{kind} indiriliyor..."),
                                    timestamp: now_ts(),
                                });
                                storage::save_downloads(&downloads);
                                send_toast(&chrome, &format!("{kind} indirme başlatıldı..."));
                                spawn_media_download(trimmed, audio_only, label, proxy.clone());
                            }
                        }
                        ChromeMsg::ToggleAllowlist => {
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                if let Ok(parsed) = Url::parse(&t.url) {
                                    if let Some(host) = parsed.host_str() {
                                        let h = host.to_lowercase();
                                        if let Some(pos) =
                                            settings.allowlist.iter().position(|x| x == &h)
                                        {
                                            settings.allowlist.remove(pos);
                                            send_toast(
                                                &chrome,
                                                &format!("Kalkan açıldı: {h} (yenileyin)"),
                                            );
                                        } else {
                                            settings.allowlist.push(h.clone());
                                            send_toast(
                                                &chrome,
                                                &format!("Kalkan duraklatıldı: {h} (yenileyin)"),
                                            );
                                        }
                                        storage::save_settings(&settings);
                                    }
                                }
                            }
                        }
                        ChromeMsg::Navigate { url } => {
                            let target = normalize_input(&url, &settings);
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                                t.url = target.clone();
                                t.blocked = 0;
                                if target == NEW_TAB_URL {
                                    t.title = "Yeni Sekme".into();
                                    render_newtab(
                                        &t.webview,
                                        &shortcuts,
                                        &settings,
                                        vault_entries.len(),
                                    );
                                } else {
                                    let _ = t.webview.load_url(&target);
                                }
                            }
                        }
                        ChromeMsg::Back => {
                            should_push = false;
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                let _ = t.webview.evaluate_script("history.back();");
                            }
                        }
                        ChromeMsg::Forward => {
                            should_push = false;
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                let _ = t.webview.evaluate_script("history.forward();");
                            }
                        }
                        ChromeMsg::Account { action, name, password } => {
                            should_push = false;
                            let result = accounts::run(&action, &name, &password).and_then(|_| {
                                // Hesap verileri temiz yüklensin diye yeniden başlat.
                                std::env::current_exe()
                                    .and_then(|exe| std::process::Command::new(exe).spawn())
                                    .map_err(|e| e.to_string())
                            });
                            match result {
                                Ok(_) => std::process::exit(0),
                                Err(e) => {
                                    let _ = chrome.evaluate_script(&format!(
                                        "window.accountMsg({});",
                                        json!(e)
                                    ));
                                }
                            }
                        }
                        ChromeMsg::ImportCsv { text } => {
                            let msg = match importer::parse_password_csv(&text) {
                                Ok(rows) => {
                                    let (total, mut ok) = (rows.len(), 0);
                                    for (origin, user, pass) in rows {
                                        if vault::upsert_credential(&mut vault_entries, origin, user, pass, now_ts()).is_some() {
                                            ok += 1;
                                        }
                                    }
                                    format!("{ok} şifre içe aktarıldı, {} atlandı. Şimdi CSV dosyasını silin.", total - ok)
                                }
                                Err(e) => e,
                            };
                            let _ = chrome.evaluate_script(&format!("window.csvMsg({});", json!(msg)));
                        }
                        ChromeMsg::Stop => {
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                                let _ = t.webview.evaluate_script("window.stop();");
                                t.loading = false;
                            }
                        }
                        ChromeMsg::MoveTab { id, to_id } => {
                            let from = tabs.iter().position(|t| t.id == id);
                            let to = tabs.iter().position(|t| t.id == to_id);
                            if let (Some(from), Some(to)) = (from, to) {
                                let tab = tabs.remove(from);
                                tabs.insert(to, tab);
                            }
                        }
                        ChromeMsg::Reload => {
                            should_push = false;
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                if t.url == NEW_TAB_URL {
                                    render_newtab(
                                        &t.webview,
                                        &shortcuts,
                                        &settings,
                                        vault_entries.len(),
                                    );
                                } else {
                                    let _ = t.webview.reload();
                                }
                            }
                        }
                        ChromeMsg::DevTools => {
                            should_push = false;
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                t.webview.open_devtools();
                            }
                        }
                        ChromeMsg::ToggleFullscreen => {
                            should_push = false;
                            if window.fullscreen().is_some() {
                                window.set_fullscreen(None);
                            } else {
                                window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                            }
                        }
                        ChromeMsg::ToggleBookmark => {
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                if t.url != NEW_TAB_URL {
                                    if let Some(idx) =
                                        bookmarks.iter().position(|b| b.url == t.url)
                                    {
                                        bookmarks.remove(idx);
                                        send_toast(&chrome, "Yer iminden kaldırıldı.");
                                    } else {
                                        bookmarks.push(storage::Bookmark {
                                            title: t.title.clone(),
                                            url: t.url.clone(),
                                        });
                                        send_toast(&chrome, "Yer imlerine eklendi.");
                                    }
                                    storage::save_bookmarks(&bookmarks);
                                }
                            }
                        }
                        ChromeMsg::RemoveBookmark { index } => {
                            if index < bookmarks.len() {
                                bookmarks.remove(index);
                                storage::save_bookmarks(&bookmarks);
                            }
                        }
                        ChromeMsg::DeletePassword { index } => {
                            if index < vault_entries.len() {
                                vault_entries.remove(index);
                                vault::save_vault(&vault_entries);
                                send_toast(&chrome, "Kayıtlı şifre silindi.");
                            }
                        }
                        ChromeMsg::ClearHistory => {
                            history.clear();
                            storage::save_history(&history);
                            send_toast(&chrome, "Geçmiş temizlendi.");
                        }
                        ChromeMsg::ToggleSetting { key } => {
                            match key.as_str() {
                                "adblock_enabled" => {
                                    settings.adblock_enabled = !settings.adblock_enabled;
                                }
                                "youtube_adblock" => {
                                    settings.youtube_adblock = !settings.youtube_adblock;
                                }
                                "twitch_adblock" => {
                                    settings.twitch_adblock = !settings.twitch_adblock;
                                }
                                "kick_adblock" => {
                                    settings.kick_adblock = !settings.kick_adblock;
                                }
                                "block_cookie_banners" => {
                                    settings.block_cookie_banners = !settings.block_cookie_banners;
                                }
                                "anti_fingerprint" => {
                                    settings.anti_fingerprint = !settings.anti_fingerprint;
                                }
                                "show_bookmarks_bar" => {
                                    settings.show_bookmarks_bar = !settings.show_bookmarks_bar;
                                    relayout(&window, &chrome, &tabs, &settings, panel_open);
                                }
                                "restore_session" => {
                                    settings.restore_session = !settings.restore_session;
                                }
                                "auto_save_passwords" => {
                                    settings.auto_save_passwords = !settings.auto_save_passwords;
                                }
                                "auto_update_check" => {
                                    settings.auto_update_check = !settings.auto_update_check;
                                }
                                _ => {}
                            }
                            storage::save_settings(&settings);
                        }
                        ChromeMsg::SaveSettings {
                            search_engine,
                            theme,
                            github_repo,
                        } => {
                            settings.search_engine = search_engine;
                            settings.theme = theme;
                            settings.github_repo = github_repo;
                            storage::save_settings(&settings);
                            if let Ok(t_json) = serde_json::to_string(&settings.theme) {
                                for t in &tabs {
                                    if t.url == NEW_TAB_URL {
                                        let _ = t.webview.evaluate_script(&format!(
                                            "window.setTheme && window.setTheme({t_json});"
                                        ));
                                    }
                                }
                            }
                        }
                        ChromeMsg::PanelToggle { open, find } => {
                            should_push = false;
                            panel_open = open;
                            let mut bar = chrome_rect(&window, &settings, panel_open && !find);
                            let mut page = content_rect(&window, &settings);
                            if open && find {
                                // Sayfada bul: sayfa görünür kalsın, çubuk için aşağı kaydır.
                                let scale = window.scale_factor();
                                let size = window.inner_size().to_logical::<f64>(scale);
                                let top = chrome_height(&settings) + 60.0;
                                bar.size = LogicalSize::new(size.width, top).into();
                                page.position = LogicalPosition::new(0.0, top).into();
                                page.size = LogicalSize::new(size.width, (size.height - top).max(100.0)).into();
                            }
                            let _ = chrome.set_bounds(bar);
                            // Sayfa web görünümü arayüzün üstünde durduğu için panel açıkken gizlenir.
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                let _ = t.webview.set_bounds(page);
                                let _ = t.webview.set_visible(!open || find);
                            }
                        }
                        ChromeMsg::CheckUpdate => {
                            should_push = false;
                            if let Some(repo) = settings.effective_repo() {
                                spawn_update_check(repo, proxy.clone(), true);
                            } else {
                                let _ = chrome.evaluate_script(
                                    "window.setUpdateStatus && window.setUpdateStatus('Önce GitHub deposu (sahip/depo) girin.');",
                                );
                            }
                        }
                        ChromeMsg::InstallUpdate => {
                            should_push = false;
                            if let Some(ref info) = available_update {
                                let dl = info.download_url.clone();
                                let p_inst = proxy.clone();
                                std::thread::spawn(move || {
                                    let res = updater::download_and_install(&dl);
                                    let _ = p_inst.send_event(UserEvent::InstallResult(res));
                                });
                            }
                        }
                        ChromeMsg::ImportBrowser { source } => {
                            should_push = false;
                            let p_imp = proxy.clone();
                            let _ = chrome.evaluate_script(
                                "window.setImportStatus && window.setImportStatus('Veriler taranıyor ve aktarılıyor...');",
                            );
                            std::thread::spawn(move || {
                                let bundle = importer::run_import(&source);
                                let _ = p_imp.send_event(UserEvent::ImportDone(bundle));
                            });
                        }
                    }
                    if should_push {
                        push_state(
                            &chrome,
                            &tabs,
                            active_id,
                            &settings,
                            &bookmarks,
                            &history,
                            &vault_entries,
                            &downloads,
                            &available_update,
                        );
                    }
                }
                UserEvent::ContentIpc { tab_id, payload } => {
                    let Ok(msg) = serde_json::from_str::<ContentMsg>(&payload) else {
                        return;
                    };
                    match msg {
                        ContentMsg::Shortcut { key, ctrl, shift } => {
                            const KEYS: &[&str] = &["t", "n", "w", "l", "k", "f", "r", "d", "h", "j", "p", "b", "tab", "+", "=", "-", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "f11", "f12"];
                            if tab_id == active_id && KEYS.contains(&key.to_lowercase().as_str()) {
                                if matches!(key.to_lowercase().as_str(), "l" | "k" | "f" | "h" | "j") {
                                    let _ = chrome.focus();
                                }
                                let ev = json!({ "key": key, "ctrlKey": ctrl, "shiftKey": shift });
                                let _ = chrome.evaluate_script(&format!(
                                    "document.dispatchEvent(new KeyboardEvent('keydown', {ev}));"
                                ));
                            }
                        }
                        ContentMsg::AdBlocked { count } => {
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == tab_id) {
                                t.blocked = t.blocked.saturating_add(count);
                            }
                            settings.total_blocked = settings.total_blocked.saturating_add(count);
                            storage::save_settings(&settings);
                        }
                        ContentMsg::NewTabNav { url } => {
                            let target = normalize_input(&url, &settings);
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == tab_id) {
                                t.url = target.clone();
                                t.blocked = 0;
                                let _ = t.webview.load_url(&target);
                            }
                        }
                        ContentMsg::AddShortcut { title, url } => {
                            let clean_title = title.trim().to_string();
                            let norm_url = normalize_input(&url, &settings);
                            if !clean_title.is_empty() && norm_url != NEW_TAB_URL {
                                let color = storage::pick_accent_color(&clean_title);
                                shortcuts.push(storage::Shortcut {
                                    title: clean_title,
                                    url: norm_url,
                                    color,
                                });
                                storage::save_shortcuts(&shortcuts);
                                if let Ok(js_arr) = serde_json::to_string(&shortcuts) {
                                    for t in &tabs {
                                        if t.url == NEW_TAB_URL {
                                            let _ = t.webview.evaluate_script(&format!(
                                                "window.renderShortcuts && window.renderShortcuts({js_arr});"
                                            ));
                                        }
                                    }
                                }
                                send_toast(&chrome, "Kısayol ana menüye eklendi.");
                            }
                        }
                        ContentMsg::RemoveShortcut { index } => {
                            if index < shortcuts.len() {
                                shortcuts.remove(index);
                                storage::save_shortcuts(&shortcuts);
                                if let Ok(js_arr) = serde_json::to_string(&shortcuts) {
                                    for t in &tabs {
                                        if t.url == NEW_TAB_URL {
                                            let _ = t.webview.evaluate_script(&format!(
                                                "window.renderShortcuts && window.renderShortcuts({js_arr});"
                                            ));
                                        }
                                    }
                                }
                                send_toast(&chrome, "Kısayol kaldırıldı.");
                            }
                        }
                        ContentMsg::SavePassword {
                            origin,
                            username,
                            password,
                        } => {
                            let is_incog = tabs
                                .iter()
                                .find(|t| t.id == tab_id)
                                .map(|t| t.incognito)
                                .unwrap_or(false);
                            let same_origin = tabs
                                .iter()
                                .find(|t| t.id == tab_id)
                                .and_then(|t| vault::extract_origin(&t.url))
                                == vault::extract_origin(&origin);
                            if settings.auto_save_passwords && !is_incog && same_origin {
                                if let Some(true) = vault::upsert_credential(
                                    &mut vault_entries,
                                    origin,
                                    username,
                                    password,
                                    now_ts(),
                                ) {
                                    send_toast(&chrome, "Şifre kasaya kaydedildi.");
                                }
                            }
                        }
                    }
                    push_state(
                        &chrome,
                        &tabs,
                        active_id,
                        &settings,
                        &bookmarks,
                        &history,
                        &vault_entries,
                        &downloads,
                        &available_update,
                    );
                }
                UserEvent::TitleChanged { tab_id, title } => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        if !title.trim().is_empty() && !title.starts_with("Yeni Sekme") {
                            t.title = title;
                        }
                    }
                    push_state(
                        &chrome,
                        &tabs,
                        active_id,
                        &settings,
                        &bookmarks,
                        &history,
                        &vault_entries,
                        &downloads,
                        &available_update,
                    );
                }
                UserEvent::UrlChanged { tab_id, url } => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        t.loading = url.starts_with("http");
                    }
                    if url.starts_with("http://") || url.starts_with("https://") {
                        let mut title_copy = String::new();
                        let mut is_incog = false;
                        if let Some(t) = tabs.iter_mut().find(|t| t.id == tab_id) {
                            t.url = url.clone();
                            title_copy = t.title.clone();
                            is_incog = t.incognito;
                        }
                        if !is_incog {
                            let should_log = history.last().map(|h| h.url != url).unwrap_or(true);
                            if should_log {
                                history.push(storage::HistoryEntry {
                                    title: title_copy,
                                    url,
                                    timestamp: now_ts(),
                                });
                                storage::save_history(&history);
                            }
                        }
                        push_state(
                            &chrome,
                            &tabs,
                            active_id,
                            &settings,
                            &bookmarks,
                            &history,
                            &vault_entries,
                            &downloads,
                            &available_update,
                        );
                    }
                }
                UserEvent::PageFinished { tab_id, url } => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        t.loading = false;
                    }
                    push_state(&chrome, &tabs, active_id, &settings, &bookmarks, &history, &vault_entries, &downloads, &available_update);
                    if let Some(t) = tabs.iter().find(|t| t.id == tab_id) {
                        if t.muted {
                            let _ = t.webview.evaluate_script(
                                "document.querySelectorAll('video,audio').forEach(e=>e.muted=true);",
                            );
                        }
                        if (t.zoom - 1.0).abs() > 0.01 {
                            let _ = t.webview.evaluate_script(&format!(
                                "document.documentElement.style.zoom='{}%';",
                                (t.zoom * 100.0).round()
                            ));
                        }
                        if !t.incognito && (url.starts_with("http://") || url.starts_with("https://")) {
                            if let Some(origin) = vault::extract_origin(&url) {
                                if let Some(cred) = vault::find_for_origin(&vault_entries, &origin) {
                                    if let Some(js) = vault::build_autofill_js(cred) {
                                        let _ = t.webview.evaluate_script(&js);
                                    }
                                }
                            }
                        }
                    }
                }
                UserEvent::OpenNewTab(url) => {
                    let target = normalize_input(&url, &settings);
                    let incog = tabs
                        .iter()
                        .find(|t| t.id == active_id)
                        .map(|t| t.incognito)
                        .unwrap_or(false);
                    if let Ok(wv) = spawn_tab_webview(
                        &window,
                        next_tab_id,
                        &target,
                        incog,
                        &settings,
                        &shortcuts,
                        vault_entries.len(),
                        proxy.clone(),
                    ) {
                        for t in &tabs {
                            let _ = t.webview.set_visible(false);
                        }
                        tabs.push(Tab {
                            id: next_tab_id,
                            title: "Yükleniyor...".into(),
                            url: target,
                            blocked: 0,
                            pinned: false,
                            muted: false,
                            incognito: incog,
                            zoom: 1.0,
                            loading: false,
                            webview: wv,
                        });
                        active_id = next_tab_id;
                        next_tab_id += 1;
                        push_state(
                            &chrome,
                            &tabs,
                            active_id,
                            &settings,
                            &bookmarks,
                            &history,
                            &vault_entries,
                            &downloads,
                            &available_update,
                        );
                    }
                }
                UserEvent::DownloadStarted {
                    filename,
                    url,
                    path,
                } => {
                    downloads.push(storage::DownloadEntry {
                        filename: filename.clone(),
                        url,
                        path,
                        status: "İndiriliyor...".to_string(),
                        timestamp: now_ts(),
                    });
                    storage::save_downloads(&downloads);
                    send_toast(&chrome, &format!("İndiriliyor: {filename}"));
                    push_state(
                        &chrome,
                        &tabs,
                        active_id,
                        &settings,
                        &bookmarks,
                        &history,
                        &vault_entries,
                        &downloads,
                        &available_update,
                    );
                }
                UserEvent::DownloadDone { filename, success } => {
                    if let Some(d) = downloads.iter_mut().rev().find(|d| d.filename == filename) {
                        d.status = if success {
                            "Tamamlandı".to_string()
                        } else {
                            "Başarısız".to_string()
                        };
                        storage::save_downloads(&downloads);
                    }
                    send_toast(
                        &chrome,
                        &if success {
                            format!("İndirildi: {filename}")
                        } else {
                            format!("İndirme başarısız: {filename}")
                        },
                    );
                    push_state(
                        &chrome,
                        &tabs,
                        active_id,
                        &settings,
                        &bookmarks,
                        &history,
                        &vault_entries,
                        &downloads,
                        &available_update,
                    );
                }
                UserEvent::CustomDownloadDone { label, result } => {
                    match result {
                        Ok((fname, path)) => {
                            if let Some(d) = downloads.iter_mut().rev().find(|d| d.filename == label) {
                                d.filename = fname.clone();
                                d.path = path;
                                d.status = "Tamamlandı".to_string();
                                storage::save_downloads(&downloads);
                            }
                            send_toast(&chrome, &format!("İndirildi: {fname}"));
                        }
                        Err(err) => {
                            if let Some(d) = downloads.iter_mut().rev().find(|d| d.filename == label) {
                                d.status = format!("Hata: {err}");
                                storage::save_downloads(&downloads);
                            }
                            send_toast(&chrome, &format!("İndirme hatası: {err}"));
                        }
                    }
                    push_state(
                        &chrome,
                        &tabs,
                        active_id,
                        &settings,
                        &bookmarks,
                        &history,
                        &vault_entries,
                        &downloads,
                        &available_update,
                    );
                }
                UserEvent::Toast(text) => send_toast(&chrome, &text),
                UserEvent::UpdateResult(res, manual) => match res {
                    Ok(Some(info)) => {
                        let msg =
                            format!("Yeni sürüm mevcut: {}! Güncellemeye hazır.", info.version);
                        available_update = Some(info);
                        send_toast(&chrome, &msg);
                        if let Ok(j) = serde_json::to_string(&msg) {
                            let _ = chrome.evaluate_script(&format!(
                                "window.setUpdateStatus && window.setUpdateStatus({j});"
                            ));
                        }
                        push_state(
                            &chrome,
                            &tabs,
                            active_id,
                            &settings,
                            &bookmarks,
                            &history,
                            &vault_entries,
                            &downloads,
                            &available_update,
                        );
                    }
                    Ok(None) => {
                        if manual {
                            let msg = "VELA zaten en güncel sürümde.";
                            send_toast(&chrome, msg);
                            let _ = chrome.evaluate_script(&format!(
                                "window.setUpdateStatus && window.setUpdateStatus('{msg}');"
                            ));
                        }
                    }
                    Err(e) => {
                        if manual {
                            let msg = format!("Kontrol edilemedi: {e}");
                            if let Ok(j) = serde_json::to_string(&msg) {
                                let _ = chrome.evaluate_script(&format!(
                                    "window.setUpdateStatus && window.setUpdateStatus({j});"
                                ));
                            }
                        }
                    }
                },
                UserEvent::InstallResult(res) => match res {
                    Ok(()) => {
                        storage::save_settings(&settings);
                        storage::save_history(&history);
                        storage::save_downloads(&downloads);
                        save_current_session(&tabs);
                        *control_flow = ControlFlow::Exit;
                    }
                    Err(e) => {
                        send_toast(&chrome, &format!("Güncelleme hatası: {e}"));
                    }
                },
                UserEvent::ImportDone(bundle) => {
                    let mut bm_added = 0usize;
                    for bm in bundle.bookmarks {
                        if !bookmarks.iter().any(|existing| existing.url == bm.url) {
                            bookmarks.push(bm);
                            bm_added += 1;
                        }
                    }
                    if bm_added > 0 {
                        storage::save_bookmarks(&bookmarks);
                    }

                    let mut hist_added = 0usize;
                    for h in bundle.history {
                        if !history.iter().any(|existing| existing.url == h.url) {
                            history.push(h);
                            hist_added += 1;
                        }
                    }
                    if hist_added > 0 {
                        storage::save_history(&history);
                    }

                    let mut pass_added = 0usize;
                    for cred in bundle.credentials {
                        if let Some(true) = vault::upsert_credential(
                            &mut vault_entries,
                            cred.origin,
                            cred.username,
                            cred.password,
                            cred.updated_at,
                        ) {
                            pass_added += 1;
                        }
                    }

                    let email_count = bundle.autofill_emails.len();
                    let msg = if bundle.found_browsers.is_empty() {
                        format!("{}: profil bulunamadı.", bundle.source_label)
                    } else {
                        let mut s = format!(
                            "{} aktarıldı ({}): {} şifre/giriş, {} yer imi, {} geçmiş, {} e-posta",
                            bundle.source_label,
                            bundle.found_browsers.join(", "),
                            pass_added,
                            bm_added,
                            hist_added,
                            email_count
                        );
                        if bundle.skipped_v20 > 0 {
                            s.push_str(&format!(" ({} v20 şifre atlandı)", bundle.skipped_v20));
                        }
                        s
                    };
                    send_toast(&chrome, &msg);
                    if let Ok(j) = serde_json::to_string(&msg) {
                        let _ = chrome.evaluate_script(&format!(
                            "window.setImportStatus && window.setImportStatus({j});"
                        ));
                    }
                    push_state(
                        &chrome,
                        &tabs,
                        active_id,
                        &settings,
                        &bookmarks,
                        &history,
                        &vault_entries,
                        &downloads,
                        &available_update,
                    );
                }
            },
            _ => {}
        }
    });
}
