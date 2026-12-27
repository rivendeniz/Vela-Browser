/// VELA v2.0 Tam Özellikli Üst Arayüz (Chrome)
/// Gizli sekme, sekme sabitleme/susturma, yer imleri çubuğu, indirmeler yöneticisi,
/// sayfada bul, komut paleti, PiP, şifre üretici, 4 tema ve site bazlı kalkan.

pub fn build_chrome_html() -> String {
    r##"<!DOCTYPE html>
<html lang="tr">
<head>
<meta charset="UTF-8">
<title>VELA</title>
<style>
  :root {
    --bg: #060911;
    --bg-bar: #0C111E;
    --surface: #131B2E;
    --surface-hover: #1B253D;
    --border: rgba(255, 255, 255, 0.085);
    --text: #F1F5F9;
    --muted: #94A3B8;
    --accent: #38BDF8;
    --accent-2: #6366F1;
    --accent-3: #A855F7;
    --shield: #22C55E;
    --danger: #F43F5E;
    --incog: #C084FC;
  }
  [data-theme="obsidian"] {
    --bg: #050507;
    --bg-bar: #0C0C10;
    --surface: #17171D;
    --surface-hover: #22222B;
    --accent: #E2E8F0;
    --accent-2: #94A3B8;
    --accent-3: #64748B;
  }
  [data-theme="crimson"] {
    --bg: #090509;
    --bg-bar: #130A10;
    --surface: #21111B;
    --surface-hover: #2E1725;
    --accent: #FB7185;
    --accent-2: #F43F5E;
    --accent-3: #F59E0B;
  }
  [data-theme="emerald"] {
    --bg: #040B09;
    --bg-bar: #091512;
    --surface: #10241F;
    --surface-hover: #17342D;
    --accent: #34D399;
    --accent-2: #10B981;
    --accent-3: #06B6D4;
  }

  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  html, body {
    width: 100%; height: 100%;
    background: var(--bg);
    color: var(--text);
    font-family: 'Inter', 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif;
    overflow: hidden;
  }

  .tabs-bar {
    height: 38px;
    background: var(--bg);
    display: flex;
    align-items: flex-end;
    padding: 4px 10px 0 10px;
    gap: 5px;
    border-bottom: 1px solid var(--border);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 0 10px 6px 2px;
    font-weight: 800;
    font-size: 12.5px;
    letter-spacing: 0.14em;
    background: linear-gradient(125deg, #F8FAFC, var(--accent) 52%, var(--accent-3));
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    flex-shrink: 0;
  }
  .brand svg { width: 18px; height: 18px; flex-shrink: 0; }

  .tabs-list {
    display: flex;
    align-items: flex-end;
    gap: 4px;
    flex: 1;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
  }
  .tabs-list::-webkit-scrollbar { display: none; }

  .tab {
    height: 31px;
    min-width: 108px;
    max-width: 220px;
    flex: 1 1 160px;
    background: rgba(255,255,255,0.025);
    border: 1px solid transparent;
    border-bottom: none;
    border-radius: 10px 10px 0 0;
    padding: 0 8px;
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
    font-size: 12px;
    cursor: pointer;
    transition: background-color 150ms ease-out, color 150ms ease-out;
    position: relative;
  }
  .tab.pinned {
    flex: 0 0 42px;
    min-width: 42px;
    max-width: 42px;
    justify-content: center;
    padding: 0;
  }
  .tab:hover { background: rgba(255,255,255,0.06); color: var(--text); }
  .tab.active {
    background: var(--bg-bar);
    color: var(--text);
    border-color: var(--border);
  }
  .tab.active::before {
    content: '';
    position: absolute;
    top: 0; left: 8px; right: 8px; height: 2px;
    border-radius: 0 0 2px 2px;
    background: linear-gradient(90deg, var(--accent), var(--accent-2), var(--accent-3));
  }
  .tab.incognito.active::before {
    background: linear-gradient(90deg, #C084FC, #9333EA);
  }
  .tab-dot {
    width: 6px; height: 6px; border-radius: 50%;
    background: var(--accent); flex-shrink: 0; opacity: 0.5;
  }
  .tab.incognito .tab-dot { background: var(--incog); opacity: 0.9; }
  .tab.active .tab-dot { opacity: 1; }
  .tab-title {
    flex: 1;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .tab.pinned .tab-title, .tab.pinned .tab-close, .tab.pinned .tab-act { display: none; }
  .tab-act, .tab-close {
    width: 17px; height: 17px;
    border-radius: 5px;
    border: none;
    background: transparent;
    color: var(--muted);
    font-size: 11px;
    display: flex; align-items: center; justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    opacity: 0.65;
  }
  .tab-act:hover { opacity: 1; background: rgba(255,255,255,0.1); color: var(--text); }
  .tab-act.muted { color: #FB7185; opacity: 1; }
  .tab-close { font-size: 13px; }
  .tab-close:hover { opacity: 1; background: rgba(244,63,94,0.22); color: #FB7185; }

  .new-tab-btn {
    width: 28px; height: 28px;
    margin-bottom: 3px;
    border-radius: 8px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--muted);
    font-size: 16px;
    display: flex; align-items: center; justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
  }
  .new-tab-btn:hover { background: var(--surface-hover); color: var(--text); border-color: var(--border); }

  .nav-bar {
    height: 46px;
    background: var(--bg-bar);
    display: flex;
    align-items: center;
    padding: 0 10px;
    gap: 5px;
    border-bottom: 1px solid var(--border);
  }
  .icon-btn {
    width: 30px; height: 30px;
    border-radius: 8px;
    border: none;
    background: transparent;
    color: var(--muted);
    font-size: 14px;
    display: flex; align-items: center; justify-content: center;
    cursor: pointer;
    transition: background-color 140ms ease-out, color 140ms ease-out;
    flex-shrink: 0;
  }
  .icon-btn:hover { background: var(--surface-hover); color: var(--text); }
  .icon-btn svg { width: 15px; height: 15px; }
  .icon-btn.bookmarked { color: #FBBF24; }

  .omnibox {
    flex: 1;
    height: 32px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 10px;
    display: flex;
    align-items: center;
    padding: 0 6px 0 10px;
    gap: 7px;
    transition: border-color 150ms ease-out, box-shadow 150ms ease-out;
  }
  .omnibox:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.14);
  }
  .lock-icon { width: 14px; height: 14px; color: var(--accent); flex-shrink: 0; }
  .omnibox input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 13px;
    user-select: text;
  }
  .omnibox input::placeholder { color: #64748B; }
  .zoom-tag {
    font-size: 11px;
    color: var(--accent);
    padding: 2px 6px;
    border-radius: 6px;
    background: rgba(56,189,248,0.12);
    cursor: pointer;
    display: none;
    font-variant-numeric: tabular-nums;
  }
  .zoom-tag.show { display: inline-block; }

  .shield-pill {
    height: 28px;
    padding: 0 9px;
    border-radius: 9px;
    border: 1px solid rgba(34,197,94,0.32);
    background: rgba(34,197,94,0.11);
    color: #4ADE80;
    font-size: 12px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    display: flex;
    align-items: center;
    gap: 4px;
    cursor: pointer;
    flex-shrink: 0;
  }
  .shield-pill.off { border-color: var(--border); background: var(--surface); color: var(--muted); }
  .shield-pill svg { width: 13px; height: 13px; }

  .update-btn {
    display: none;
    height: 28px;
    padding: 0 10px;
    border-radius: 9px;
    border: none;
    background: linear-gradient(135deg, var(--accent-2), var(--accent-3));
    color: #FFF;
    font-size: 12px;
    font-weight: 600;
    align-items: center;
    cursor: pointer;
    flex-shrink: 0;
  }
  .update-btn.show { display: flex; }

  /* Yer İmleri Çubuğu */
  .bm-bar {
    display: none;
    height: 30px;
    background: var(--bg-bar);
    border-bottom: 1px solid var(--border);
    padding: 0 10px;
    align-items: center;
    gap: 4px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .bm-bar.show { display: flex; }
  .bm-bar::-webkit-scrollbar { display: none; }
  .bm-chip {
    height: 22px;
    padding: 0 9px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: #CBD5E1;
    font-size: 12px;
    cursor: pointer;
    white-space: nowrap;
  }
  .bm-chip:hover { background: var(--surface-hover); color: #FFF; }

  /* Açılır Paneller */
  .panel {
    display: none;
    position: fixed;
    top: 88px;
    right: 10px;
    width: 365px;
    max-height: calc(100vh - 100px);
    overflow-y: auto;
    background: rgba(12, 17, 30, 0.97);
    backdrop-filter: blur(18px);
    -webkit-backdrop-filter: blur(18px);
    border: 1px solid rgba(255,255,255,0.12);
    border-radius: 14px;
    padding: 15px;
    box-shadow: 0 22px 52px rgba(0,0,0,0.65);
    z-index: 999;
  }
  .panel.open { display: block; }
  .panel.shifted { top: 118px; max-height: calc(100vh - 130px); }
  .panel h3 {
    font-size: 14px;
    font-weight: 600;
    margin-bottom: 11px;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 0;
    border-bottom: 1px solid rgba(255,255,255,0.06);
    font-size: 12.5px;
    gap: 8px;
  }
  .row:last-child { border-bottom: none; }
  .stat-box {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-bottom: 10px;
  }
  .stat {
    background: rgba(255,255,255,0.035);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 9px;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  .stat b { display: block; font-size: 18px; color: #4ADE80; }
  .stat span { font-size: 11.5px; color: var(--muted); }

  .toggle {
    position: relative; width: 36px; height: 20px;
    background: #27324B; border-radius: 20px; cursor: pointer;
    transition: background-color 150ms ease-out; border: none;
    flex-shrink: 0;
  }
  .toggle.on { background: var(--shield); }
  .toggle::after {
    content: ''; position: absolute; top: 3px; left: 3px;
    width: 14px; height: 14px; border-radius: 50%; background: #FFF;
    transition: transform 150ms cubic-bezier(0.22, 1, 0.36, 1);
  }
  .toggle.on::after { transform: translateX(16px); }

  select, .field-input {
    background: #070B14;
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 6px 9px;
    font-size: 12.5px;
    outline: none;
    user-select: text;
  }
  .field-input { width: 100%; margin-top: 5px; }
  .btn-primary {
    width: 100%;
    margin-top: 9px;
    padding: 8px;
    border-radius: 9px;
    border: none;
    background: linear-gradient(135deg, var(--accent-2), var(--accent-3));
    color: #FFF;
    font-weight: 600;
    font-size: 12.5px;
    cursor: pointer;
  }
  .btn-secondary {
    width: 100%;
    margin-top: 7px;
    padding: 7px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 12.5px;
    cursor: pointer;
  }
  .btn-secondary:hover { background: var(--surface-hover); }

  .list-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 7px 8px;
    border-radius: 8px;
    cursor: pointer;
    font-size: 12.5px;
  }
  .list-item:hover { background: var(--surface-hover); }
  .list-item span { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; flex: 1; }
  .list-item button { border: none; background: transparent; color: var(--muted); cursor: pointer; font-size: 13px; }

  .vault-card {
    background: rgba(255,255,255,0.035);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 10px;
    margin-bottom: 8px;
  }
  .vault-origin { font-size: 12px; font-weight: 600; color: var(--accent); word-break: break-all; }
  .vault-user { font-size: 12px; color: var(--text); margin-top: 2px; user-select: text; }
  .vault-pass { font-size: 12px; color: var(--muted); margin-top: 2px; user-select: text; }
  .vault-actions { display: flex; gap: 5px; margin-top: 7px; }
  .mini-btn {
    flex: 1; height: 25px; border-radius: 6px; border: 1px solid var(--border);
    background: var(--surface); color: var(--text); font-size: 11.5px; cursor: pointer;
  }
  .mini-btn:hover { background: var(--surface-hover); }
  .mini-btn.del { flex: 0 0 38px; color: #FB7185; }

  .muted-note { font-size: 11.5px; color: var(--muted); margin-top: 6px; line-height: 1.4; }

  /* Sayfada Bul Barı */
  .find-bar {
    display: none;
    position: fixed;
    top: 88px; right: 16px;
    background: #10172A;
    border: 1px solid rgba(255,255,255,0.14);
    border-radius: 12px;
    padding: 6px 8px;
    gap: 6px;
    align-items: center;
    box-shadow: 0 14px 36px rgba(0,0,0,0.58);
    z-index: 1050;
  }
  .find-bar.open { display: flex; }
  .find-bar input {
    width: 190px; background: #070B14; color: var(--text);
    border: 1px solid var(--border); border-radius: 7px;
    padding: 5px 8px; font-size: 12.5px; outline: none; user-select: text;
  }

  /* Komut Paleti (Ctrl+K) */
  .cmd-backdrop {
    display: none;
    position: fixed;
    inset: 0;
    background: rgba(3,5,10,0.58);
    z-index: 1100;
    align-items: flex-start;
    justify-content: center;
    padding-top: 90px;
  }
  .cmd-backdrop.open { display: flex; }
  .cmd-box {
    width: 460px; max-width: 92vw;
    background: #0E1426;
    border: 1px solid rgba(255,255,255,0.15);
    border-radius: 14px;
    padding: 10px;
    box-shadow: 0 24px 64px rgba(0,0,0,0.7);
  }
  .cmd-box input {
    width: 100%; height: 38px;
    background: #070B14; color: var(--text);
    border: 1px solid var(--border); border-radius: 9px;
    padding: 0 12px; font-size: 13.5px; outline: none; user-select: text;
    margin-bottom: 8px;
  }
  .cmd-list { max-height: 280px; overflow-y: auto; }

  .toast {
    display: none;
    position: fixed;
    top: 88px; left: 50%;
    transform: translateX(-50%);
    background: #131B2E;
    border: 1px solid rgba(56,189,248,0.45);
    color: var(--text);
    padding: 7px 15px;
    border-radius: 20px;
    font-size: 12.5px;
    box-shadow: 0 10px 28px rgba(0,0,0,0.5);
    z-index: 1200;
  }
  .toast.show { display: block; }

  @media (prefers-reduced-motion: reduce) {
    .tab, .icon-btn, .omnibox, .toggle, .toggle::after { transition: none !important; }
  }
</style>
</head>
<body>
  <div class="tabs-bar">
    <div class="brand" title="VELA Tarayıcı">
      <svg viewBox="0 0 64 64" fill="none">
        <rect x="2" y="2" width="60" height="60" rx="16" fill="#0B1020" stroke="url(#cvr)" stroke-width="2.5"/>
        <path d="M13 17 L24 17 L33 45 L28 50 Z" fill="url(#cvl)"/>
        <path d="M51 17 L40 17 L31 45 L36 50 Z" fill="url(#cvr2)"/>
        <path d="M32 27 L37 17 L41 17 L32 39 L23 17 L27 17 Z" fill="#FFFFFF"/>
        <defs>
          <linearGradient id="cvl" x1="0" y1="0" x2="64" y2="64"><stop stop-color="#38BDF8"/><stop offset="1" stop-color="#8B5CF6"/></linearGradient>
          <linearGradient id="cvr2" x1="0" y1="0" x2="64" y2="64"><stop stop-color="#A855F7"/><stop offset="1" stop-color="#22D3EE"/></linearGradient>
          <linearGradient id="cvr" x1="0" y1="0" x2="64" y2="64"><stop stop-color="#38BDF8"/><stop offset="1" stop-color="#A855F7"/></linearGradient>
        </defs>
      </svg>
      <span>VELA</span>
    </div>
    <div class="tabs-list" id="tabsList"></div>
    <button class="new-tab-btn" id="newTabBtn" title="Yeni sekme (Ctrl+T)">+</button>
    <button class="new-tab-btn" id="newIncogBtn" title="Gizli sekme (Ctrl+Shift+N)">◐</button>
  </div>

  <div class="nav-bar">
    <button class="icon-btn" id="backBtn" title="Geri">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M15 18l-6-6 6-6"/></svg>
    </button>
    <button class="icon-btn" id="fwdBtn" title="İleri">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M9 18l6-6-6-6"/></svg>
    </button>
    <button class="icon-btn" id="reloadBtn" title="Yenile (Ctrl+R)">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M21 12a9 9 0 1 1-3-6.7L21 8"/><path d="M21 3v5h-5"/></svg>
    </button>
    <button class="icon-btn" id="homeBtn" title="Ana sayfa">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 10.5L12 3l9 7.5"/><path d="M5 10v10h14V10"/></svg>
    </button>

    <div class="omnibox">
      <svg class="lock-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>
      <input id="urlInput" type="text" placeholder="Web adresi girin, arayın veya Ctrl+K ile komut açın" autocomplete="off" spellcheck="false" />
      <span class="zoom-tag" id="zoomTag" title="Yakınlaştırmayı sıfırla (Ctrl+0)">100%</span>
      <button class="icon-btn" id="bookmarkBtn" style="width:24px;height:24px" title="Yer imlerine ekle (Ctrl+D)">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="12 2 15.1 8.3 22 9.3 17 14.1 18.2 21 12 17.7 5.8 21 7 14.1 2 9.3 8.9 8.3 12 2"/></svg>
      </button>
    </div>

    <button class="update-btn" id="updateBtn" title="Yeni sürümü indir ve yükle"><span>Güncelle</span></button>

    <button class="shield-pill" id="shieldBtn" title="VELA kalkanı">
      <svg viewBox="0 0 24 24" fill="currentColor"><path d="M12 2l8 3.5v6c0 5-3.4 9.5-8 10.8C7.4 21 4 16.5 4 11.5v-6L12 2z"/></svg>
      <span id="shieldCount">0</span>
    </button>

    <button class="icon-btn" id="pipBtn" title="Resim içinde resim (PiP)">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="5" width="18" height="14" rx="2"/><rect x="12" y="11" width="7" height="6" rx="1" fill="currentColor"/></svg>
    </button>
    <button class="icon-btn" id="vaultBtn" title="Şifre kasası">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="8" cy="12" r="4"/><path d="M12 12h9M18 12v3M21 12v2"/></svg>
    </button>
    <button class="icon-btn" id="dlBtn" title="İndirmeler (Ctrl+J)">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 3v12m0 0l-4-4m4 4l4-4M4 19h16"/></svg>
    </button>
    <button class="icon-btn" id="bmPanelBtn" title="Yer imleri">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M19 21l-7-5-7 5V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z"/></svg>
    </button>
    <button class="icon-btn" id="histPanelBtn" title="Geçmiş (Ctrl+H)">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></svg>
    </button>
    <button class="icon-btn" id="settingsBtn" title="Ayarlar">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.09a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.09a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
    </button>
  </div>

  <div class="bm-bar" id="bmBar"></div>
  <div class="toast" id="toast"></div>

  <!-- Sayfada Bul -->
  <div class="find-bar" id="findBar">
    <input id="findInput" type="text" placeholder="Sayfada bul..." />
    <button class="mini-btn" id="findPrev" style="flex:0 0 28px">↑</button>
    <button class="mini-btn" id="findNext" style="flex:0 0 28px">↓</button>
    <button class="mini-btn" id="findClose" style="flex:0 0 28px">×</button>
  </div>

  <!-- Komut Paleti (Ctrl+K) -->
  <div class="cmd-backdrop" id="cmdBackdrop">
    <div class="cmd-box">
      <input id="cmdInput" type="text" placeholder="Komut ara..." autocomplete="off" />
      <div class="cmd-list" id="cmdList"></div>
    </div>
  </div>

  <!-- Reklam & Gizlilik Kalkanı -->
  <div class="panel" id="shieldPanel">
    <h3><span>VELA kalkanı</span><button class="toggle on" id="tglMaster"></button></h3>
    <div class="stat-box">
      <div class="stat"><b id="stTabBlocked">0</b><span>Bu sekmede</span></div>
      <div class="stat"><b id="stTotalBlocked">0</b><span>Toplam</span></div>
    </div>
    <div class="row"><span>YouTube reklamları</span><button class="toggle on" id="tglYT"></button></div>
    <div class="row"><span>Twitch reklamları</span><button class="toggle on" id="tglTW"></button></div>
    <div class="row"><span>Kick reklamları</span><button class="toggle on" id="tglKK"></button></div>
    <div class="row"><span>Çerez bildirimlerini gizle</span><button class="toggle on" id="tglCookie"></button></div>
    <div class="row"><span>İzleyici / DNT koruması</span><button class="toggle on" id="tglDnt"></button></div>
    <button class="btn-secondary" id="allowSiteBtn">Bu sitede kalkanı duraklat</button>
    <button class="btn-primary" id="applyReloadBtn">Sayfayı yenile ve uygula</button>
  </div>

  <!-- Şifre Kasası -->
  <div class="panel" id="vaultPanel">
    <h3><span>Şifre kasası</span><button class="toggle on" id="tglAutoPass"></button></h3>
    <input class="field-input" id="vaultSearch" placeholder="Site veya kullanıcı ara..." style="margin-top:0;margin-bottom:8px;" />
    <button class="btn-secondary" id="genPassBtn" style="margin-top:0;margin-bottom:10px;">Güçlü şifre üret ve kopyala</button>
    <div id="vaultList"></div>
  </div>

  <!-- İndirmeler -->
  <div class="panel" id="dlPanel">
    <h3><span>İndirmeler</span><button id="openDlBtn" style="border:none;background:transparent;color:var(--accent);cursor:pointer;font-size:12px;">Klasörü aç</button></h3>
    <div class="vault-card" style="margin-bottom:10px;">
      <div class="vault-origin" id="dlActiveLabel">Aktif sekmeyi indir</div>
      <div class="vault-actions" style="margin-top:8px;">
        <button class="mini-btn" id="dlPageBtn" title="Aktif web sayfasını çevrimdışı HTML olarak kaydet">Web Sayfası</button>
        <button class="mini-btn" id="dlVideoBtn" title="YouTube, Twitch, Kick veya desteklenen videoyu indir">Video (MP4)</button>
        <button class="mini-btn" id="dlAudioBtn" title="Sadece sesi indir">Ses (MP3)</button>
      </div>
      <div class="muted-note" style="font-size:10.5px;margin-top:6px;">Video indirmeleri için yt-dlp ilk kullanımda otomatik kurulur.</div>
    </div>
    <div class="vault-card" style="margin-bottom:10px;">
      <div class="vault-user" style="font-size:11.5px;color:var(--muted);">Bağlantıdan indir (isteğe bağlı)</div>
      <input class="field-input" id="dlCustomUrl" placeholder="https://youtube.com/watch?v=... veya site adresi" style="margin-top:5px;" />
      <div class="vault-actions" style="margin-top:7px;">
        <button class="mini-btn" id="dlCustomPageBtn">Sayfa</button>
        <button class="mini-btn" id="dlCustomVideoBtn">Video</button>
        <button class="mini-btn" id="dlCustomAudioBtn">Ses</button>
      </div>
    </div>
    <div id="dlList"></div>
  </div>

  <!-- Yer İmleri -->
  <div class="panel" id="bmPanel">
    <h3><span>Yer imleri</span></h3>
    <div id="bmList"></div>
  </div>

  <!-- Geçmiş -->
  <div class="panel" id="histPanel">
    <h3><span>Geçmiş</span><button id="clearHistBtn" style="border:none;background:transparent;color:#FB7185;cursor:pointer;font-size:12px;">Temizle</button></h3>
    <input class="field-input" id="histSearch" placeholder="Geçmişte ara..." style="margin-top:0;margin-bottom:8px;" />
    <div id="histList"></div>
  </div>

  <!-- Ayarlar -->
  <div class="panel" id="settingsPanel">
    <h3><span>VELA ayarları</span><span id="verLabel" style="font-size:12px;color:var(--muted);">v2.0.0</span></h3>
    <div class="row">
      <span>Tema</span>
      <select id="themeSel">
        <option value="aurora">Aurora</option>
        <option value="obsidian">Gece (Obsidian)</option>
        <option value="crimson">Kızıl (Crimson)</option>
        <option value="emerald">Zümrüt (Emerald)</option>
      </select>
    </div>
    <div class="row">
      <span>Arama motoru</span>
      <select id="searchEngineSel">
        <option value="google">Google</option>
        <option value="duckduckgo">DuckDuckGo</option>
        <option value="brave">Brave Search</option>
        <option value="bing">Bing</option>
        <option value="yandex">Yandex TR</option>
      </select>
    </div>
    <div class="row"><span>Yer imleri çubuğu</span><button class="toggle" id="tglBmBar"></button></div>
    <div class="row"><span>Oturumu geri yükle</span><button class="toggle on" id="tglSession"></button></div>
    <div class="row"><span>Otomatik şifre kaydetme</span><button class="toggle on" id="tglAutoPassSettings"></button></div>
    <div class="row"><span>Otomatik güncelleme</span><button class="toggle on" id="tglAutoUpd"></button></div>
    <div class="row">
      <span>Yakınlaştırma</span>
      <div style="display:flex;gap:5px;">
        <button class="mini-btn" id="zoomOutBtn" style="width:28px;flex:none">-</button>
        <button class="mini-btn" id="zoomResetBtn" style="width:48px;flex:none">100%</button>
        <button class="mini-btn" id="zoomInBtn" style="width:28px;flex:none">+</button>
      </div>
    </div>
    <div style="margin-top:8px;">
      <label style="font-size:12px;color:var(--muted);">GitHub deposu (sahip/depo)</label>
      <input class="field-input" id="repoInput" placeholder="kullaniciadi/vela-browser" />
    </div>
    <button class="btn-primary" id="saveSettingsBtn">Ayarları kaydet</button>
    <button class="btn-secondary" id="printBtn">Sayfayı yazdır (Ctrl+P)</button>
    <button class="btn-secondary" id="checkUpdateBtn">Güncellemeleri denetle</button>
    <div id="updateStatus" class="muted-note" style="text-align:center;"></div>
  </div>

<script>
  const send = (msg) => window.ipc.postMessage(JSON.stringify(msg));
  const revealedVault = new Set();
  const PANELS = ['shieldPanel', 'vaultPanel', 'dlPanel', 'bmPanel', 'histPanel', 'settingsPanel'];

  let state = {
    tabs: [], activeId: 0, version: '2.0.0',
    settings: {
      search_engine: 'google', theme: 'aurora', show_bookmarks_bar: false,
      restore_session: true, adblock_enabled: true, youtube_adblock: true,
      twitch_adblock: true, kick_adblock: true, block_cookie_banners: true,
      anti_fingerprint: true, allowlist: [], auto_save_passwords: true,
      auto_update_check: true, github_repo: '', total_blocked: 0
    },
    bookmarks: [], history: [], vault: [], downloads: [], update: null
  };

  function applyTheme(t) {
    if (!t || t === 'aurora') document.documentElement.removeAttribute('data-theme');
    else document.documentElement.setAttribute('data-theme', t);
  }

  function hostOf(url) {
    try { return new URL(url).hostname.toLowerCase(); } catch (_) { return ''; }
  }

  function openPanel(id) {
    const target = document.getElementById(id);
    const willOpen = !target.classList.contains('open');
    PANELS.forEach(p => document.getElementById(p).classList.remove('open'));
    document.getElementById('findBar').classList.remove('open');
    if (willOpen) target.classList.add('open');
    send({ type: 'panel_toggle', open: willOpen });
  }

  function closeAllOverlays() {
    PANELS.forEach(p => document.getElementById(p).classList.remove('open'));
    document.getElementById('findBar').classList.remove('open');
    document.getElementById('cmdBackdrop').classList.remove('open');
    send({ type: 'panel_toggle', open: false });
  }

  let toastTimer = null;
  window.showToast = (text) => {
    const el = document.getElementById('toast');
    el.textContent = text;
    el.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove('show'), 3000);
  };
  window.setUpdateStatus = (t) => { document.getElementById('updateStatus').textContent = t; };
  window.focusUrlBar = () => { const i = document.getElementById('urlInput'); i.focus(); i.select(); };

  function openFind() {
    PANELS.forEach(p => document.getElementById(p).classList.remove('open'));
    document.getElementById('findBar').classList.add('open');
    send({ type: 'panel_toggle', open: true });
    document.getElementById('findInput').focus();
    document.getElementById('findInput').select();
  }

  const COMMANDS = [
    { label: 'Yeni sekme (Ctrl+T)', run: () => send({ type: 'new_tab', url: 'vela://yeni' }) },
    { label: 'Gizli sekme aç (Ctrl+Shift+N)', run: () => send({ type: 'new_incognito_tab' }) },
    { label: 'Kapatılan sekmeyi geri aç (Ctrl+Shift+T)', run: () => send({ type: 'reopen_tab' }) },
    { label: 'Aktif sekmeyi sabitle / çöz', run: () => send({ type: 'toggle_pin', id: state.activeId }) },
    { label: 'Aktif sekme sesini kapat / aç', run: () => send({ type: 'toggle_mute', id: state.activeId }) },
    { label: 'Sayfada bul (Ctrl+F)', run: () => openFind() },
    { label: 'Resim içinde resim (PiP)', run: () => send({ type: 'pip' }) },
    { label: 'Şifre kasasını aç', run: () => openPanel('vaultPanel') },
    { label: 'Aktif sekmeyi web sayfası olarak indir (HTML)', run: () => send({ type: 'download_tab_page', id: state.activeId }) },
    { label: 'Aktif sekmeden video indir (YouTube/Twitch/Kick)', run: () => send({ type: 'download_tab_media', id: state.activeId, audio_only: false }) },
    { label: 'Aktif sekmeden ses indir (MP3/M4A)', run: () => send({ type: 'download_tab_media', id: state.activeId, audio_only: true }) },
    { label: 'İndirmeleri aç (Ctrl+J)', run: () => openPanel('dlPanel') },
    { label: 'Geçmişi aç (Ctrl+H)', run: () => openPanel('histPanel') },
    { label: 'Yer imleri çubuğunu aç / kapat (Ctrl+Shift+B)', run: () => send({ type: 'toggle_setting', key: 'show_bookmarks_bar' }) },
    { label: 'Tam ekran (F11)', run: () => send({ type: 'toggle_fullscreen' }) },
    { label: 'Yazdır (Ctrl+P)', run: () => send({ type: 'print' }) },
    { label: 'Geliştirici araçları (F12)', run: () => send({ type: 'devtools' }) },
    { label: 'Ayarları aç', run: () => openPanel('settingsPanel') },
  ];

  function openCmd() {
    PANELS.forEach(p => document.getElementById(p).classList.remove('open'));
    document.getElementById('cmdBackdrop').classList.add('open');
    send({ type: 'panel_toggle', open: true });
    const inp = document.getElementById('cmdInput');
    inp.value = '';
    renderCmd('');
    inp.focus();
  }

  function renderCmd(filter) {
    const q = filter.toLowerCase().trim();
    const list = document.getElementById('cmdList');
    list.innerHTML = '';
    COMMANDS.filter(c => !q || c.label.toLowerCase().includes(q)).forEach(c => {
      const row = document.createElement('div');
      row.className = 'list-item';
      const sp = document.createElement('span');
      sp.textContent = c.label;
      row.appendChild(sp);
      row.onclick = () => { closeAllOverlays(); c.run(); };
      list.appendChild(row);
    });
  }

  document.getElementById('cmdInput').addEventListener('input', (e) => renderCmd(e.target.value));
  document.getElementById('cmdBackdrop').addEventListener('click', (e) => {
    if (e.target.id === 'cmdBackdrop') closeAllOverlays();
  });

  function renderVault() {
    const q = (document.getElementById('vaultSearch').value || '').toLowerCase().trim();
    const vaultList = document.getElementById('vaultList');
    vaultList.innerHTML = '';
    const entries = state.vault || [];
    const filtered = entries.map((v, idx) => ({ v, idx })).filter(({ v }) =>
      !q || v.origin.toLowerCase().includes(q) || (v.username || '').toLowerCase().includes(q)
    );
    if (!filtered.length) {
      const empty = document.createElement('div');
      empty.className = 'muted-note';
      empty.textContent = 'Kayıtlı şifre bulunamadı.';
      vaultList.appendChild(empty);
      return;
    }
    filtered.forEach(({ v, idx }) => {
      const card = document.createElement('div');
      card.className = 'vault-card';
      const org = document.createElement('div');
      org.className = 'vault-origin';
      org.textContent = v.origin;
      const usr = document.createElement('div');
      usr.className = 'vault-user';
      usr.textContent = v.username || '(kullanıcı adı yok)';
      const key = v.origin + '|' + v.username;
      const pwd = document.createElement('div');
      pwd.className = 'vault-pass';
      pwd.textContent = revealedVault.has(key) ? v.password : '••••••••••';
      const acts = document.createElement('div');
      acts.className = 'vault-actions';

      const tBtn = document.createElement('button');
      tBtn.className = 'mini-btn';
      tBtn.textContent = revealedVault.has(key) ? 'Gizle' : 'Göster';
      tBtn.onclick = () => { if (revealedVault.has(key)) revealedVault.delete(key); else revealedVault.add(key); renderVault(); };

      const cU = document.createElement('button');
      cU.className = 'mini-btn'; cU.textContent = 'Ad';
      cU.onclick = () => { navigator.clipboard && navigator.clipboard.writeText(v.username || ''); window.showToast('Kullanıcı adı kopyalandı.'); };

      const cP = document.createElement('button');
      cP.className = 'mini-btn'; cP.textContent = 'Şifre';
      cP.onclick = () => { navigator.clipboard && navigator.clipboard.writeText(v.password || ''); window.showToast('Şifre kopyalandı.'); };

      const del = document.createElement('button');
      del.className = 'mini-btn del'; del.textContent = 'Sil';
      del.onclick = () => { revealedVault.delete(key); send({ type: 'delete_password', index: idx }); };

      acts.append(tBtn, cU, cP, del);
      card.append(org, usr, pwd, acts);
      vaultList.appendChild(card);
    });
  }

  function renderHistory() {
    const q = (document.getElementById('histSearch').value || '').toLowerCase().trim();
    const histList = document.getElementById('histList');
    histList.innerHTML = '';
    const recent = [...state.history].reverse().filter(h =>
      !q || (h.title || '').toLowerCase().includes(q) || (h.url || '').toLowerCase().includes(q)
    ).slice(0, 60);
    if (!recent.length) {
      const empty = document.createElement('div');
      empty.className = 'muted-note';
      empty.textContent = 'Kayıt yok.';
      histList.appendChild(empty);
      return;
    }
    recent.forEach(h => {
      const row = document.createElement('div');
      row.className = 'list-item';
      const sp = document.createElement('span');
      sp.textContent = h.title || h.url;
      row.appendChild(sp);
      row.onclick = () => { closeAllOverlays(); send({ type: 'navigate', url: h.url }); };
      histList.appendChild(row);
    });
  }

  window.renderState = (next) => {
    state = next;
    applyTheme(state.settings.theme);
    document.getElementById('verLabel').textContent = 'v' + state.version;

    // Yer imleri çubuğu
    const bmBar = document.getElementById('bmBar');
    bmBar.classList.toggle('show', !!state.settings.show_bookmarks_bar);
    PANELS.forEach(p => document.getElementById(p).classList.toggle('shifted', !!state.settings.show_bookmarks_bar));
    bmBar.innerHTML = '';
    (state.bookmarks || []).forEach(b => {
      const chip = document.createElement('button');
      chip.className = 'bm-chip';
      chip.textContent = b.title;
      chip.onclick = () => { closeAllOverlays(); send({ type: 'navigate', url: b.url }); };
      bmBar.appendChild(chip);
    });

    // Sekmeler
    const list = document.getElementById('tabsList');
    list.innerHTML = '';
    state.tabs.forEach(t => {
      const div = document.createElement('div');
      div.className = 'tab' + (t.id === state.activeId ? ' active' : '') + (t.pinned ? ' pinned' : '') + (t.incognito ? ' incognito' : '');
      const dot = document.createElement('span'); dot.className = 'tab-dot';
      const title = document.createElement('span'); title.className = 'tab-title';
      title.textContent = (t.incognito ? '◐ ' : '') + (t.title || 'Yeni Sekme');

      const dlTabBtn = document.createElement('button');
      dlTabBtn.className = 'tab-act';
      dlTabBtn.title = t.is_video_site ? 'Bu sekmeden video/sayfa indir' : 'Bu sekmeyi indir';
      dlTabBtn.textContent = '↓';

      const muteBtn = document.createElement('button');
      muteBtn.className = 'tab-act' + (t.muted ? ' muted' : '');
      muteBtn.title = t.muted ? 'Sesi aç' : 'Sesi kapat';
      muteBtn.textContent = t.muted ? '×' : '♪';

      const pinBtn = document.createElement('button');
      pinBtn.className = 'tab-act';
      pinBtn.title = t.pinned ? 'Sabitlemeyi kaldır' : 'Sekmeyi sabitle';
      pinBtn.textContent = '•';

      const closeBtn = document.createElement('button');
      closeBtn.className = 'tab-close';
      closeBtn.title = 'Sekmeyi kapat';
      closeBtn.textContent = '×';

      div.append(dot, title, dlTabBtn, muteBtn, pinBtn, closeBtn);
      div.oncontextmenu = (e) => { e.preventDefault(); send({ type: 'toggle_pin', id: t.id }); };
      div.onclick = (e) => {
        if (e.target === closeBtn) send({ type: 'close_tab', id: t.id });
        else if (e.target === dlTabBtn) {
          if (t.id !== state.activeId) send({ type: 'switch_tab', id: t.id });
          if (!document.getElementById('dlPanel').classList.contains('open')) openPanel('dlPanel');
        }
        else if (e.target === muteBtn) send({ type: 'toggle_mute', id: t.id });
        else if (e.target === pinBtn) send({ type: 'toggle_pin', id: t.id });
        else { closeAllOverlays(); send({ type: 'switch_tab', id: t.id }); }
      };
      list.appendChild(div);
    });

    const active = state.tabs.find(t => t.id === state.activeId);
    const urlInp = document.getElementById('urlInput');
    if (document.activeElement !== urlInp && active) {
      urlInp.value = active.url === 'vela://yeni' ? '' : active.url;
    }

    const zPct = active ? Math.round((active.zoom || 1) * 100) : 100;
    const zTag = document.getElementById('zoomTag');
    zTag.textContent = zPct + '%';
    zTag.classList.toggle('show', zPct !== 100);
    document.getElementById('zoomResetBtn').textContent = zPct + '%';

    document.getElementById('bookmarkBtn').classList.toggle('bookmarked', !!(active && state.bookmarks.some(b => b.url === active.url)));

    const tabBlocked = active ? active.blocked : 0;
    document.getElementById('shieldCount').textContent = tabBlocked;
    document.getElementById('stTabBlocked').textContent = tabBlocked;
    document.getElementById('stTotalBlocked').textContent = state.settings.total_blocked || 0;

    const curHost = active ? hostOf(active.url) : '';
    const isAllowed = curHost && (state.settings.allowlist || []).includes(curHost);
    document.getElementById('shieldBtn').classList.toggle('off', !state.settings.adblock_enabled || isAllowed);
    const allowBtn = document.getElementById('allowSiteBtn');
    allowBtn.textContent = isAllowed ? 'Bu sitede kalkanı tekrar aç' : 'Bu sitede kalkanı duraklat';
    allowBtn.disabled = !curHost;

    document.getElementById('tglMaster').classList.toggle('on', !!state.settings.adblock_enabled);
    document.getElementById('tglYT').classList.toggle('on', !!state.settings.youtube_adblock);
    document.getElementById('tglTW').classList.toggle('on', !!state.settings.twitch_adblock);
    document.getElementById('tglKK').classList.toggle('on', !!state.settings.kick_adblock);
    document.getElementById('tglCookie').classList.toggle('on', !!state.settings.block_cookie_banners);
    document.getElementById('tglDnt').classList.toggle('on', !!state.settings.anti_fingerprint);
    document.getElementById('tglBmBar').classList.toggle('on', !!state.settings.show_bookmarks_bar);
    document.getElementById('tglSession').classList.toggle('on', !!state.settings.restore_session);
    document.getElementById('tglAutoPass').classList.toggle('on', !!state.settings.auto_save_passwords);
    document.getElementById('tglAutoPassSettings').classList.toggle('on', !!state.settings.auto_save_passwords);
    document.getElementById('tglAutoUpd').classList.toggle('on', !!state.settings.auto_update_check);
    document.getElementById('themeSel').value = state.settings.theme || 'aurora';
    document.getElementById('searchEngineSel').value = state.settings.search_engine || 'google';
    if (document.activeElement !== document.getElementById('repoInput')) {
      document.getElementById('repoInput').value = state.settings.github_repo || '';
    }

    const updBtn = document.getElementById('updateBtn');
    if (state.update) {
      updBtn.classList.add('show');
      updBtn.querySelector('span').textContent = state.update.version + ' güncelle';
    } else updBtn.classList.remove('show');

    renderVault();
    renderHistory();

    // İndirmeler
    const dlLbl = document.getElementById('dlActiveLabel');
    if (dlLbl) {
      dlLbl.textContent = active && active.is_video_site
        ? 'Video sitesi algılandı — indir'
        : 'Aktif sekmeyi indir';
    }
    const dlList = document.getElementById('dlList');
    dlList.innerHTML = '';
    const dls = [...(state.downloads || [])].reverse().slice(0, 30);
    if (!dls.length) {
      const empty = document.createElement('div');
      empty.className = 'muted-note';
      empty.textContent = 'Henüz indirilen dosya yok.';
      dlList.appendChild(empty);
    } else {
      dls.forEach(d => {
        const card = document.createElement('div');
        card.className = 'vault-card';
        const nm = document.createElement('div'); nm.className = 'vault-user'; nm.textContent = d.filename;
        const st = document.createElement('div'); st.className = 'vault-pass'; st.textContent = d.status;
        card.append(nm, st);
        dlList.appendChild(card);
      });
    }

    // Yer imleri
    const bmList = document.getElementById('bmList');
    bmList.innerHTML = '';
    if (!state.bookmarks.length) {
      const empty = document.createElement('div'); empty.className = 'muted-note'; empty.textContent = 'Henüz yer imi yok.'; bmList.appendChild(empty);
    } else {
      state.bookmarks.forEach((b, idx) => {
        const row = document.createElement('div'); row.className = 'list-item';
        const sp = document.createElement('span'); sp.textContent = b.title + ' - ' + b.url;
        const del = document.createElement('button'); del.textContent = '×';
        row.append(sp, del);
        row.onclick = (e) => {
          if (e.target === del) send({ type: 'remove_bookmark', index: idx });
          else { closeAllOverlays(); send({ type: 'navigate', url: b.url }); }
        };
        bmList.appendChild(row);
      });
    }
  };

  // Güçlü şifre üretici (kriptografik crypto.getRandomValues)
  document.getElementById('genPassBtn').onclick = () => {
    const chars = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789!@#$%^&*_-+=';
    const arr = new Uint32Array(20);
    crypto.getRandomValues(arr);
    let out = '';
    for (let i = 0; i < arr.length; i++) out += chars[arr[i] % chars.length];
    navigator.clipboard && navigator.clipboard.writeText(out);
    window.showToast('Güçlü şifre (20 karakter) kopyalandı.');
  };

  document.getElementById('vaultSearch').addEventListener('input', renderVault);
  document.getElementById('histSearch').addEventListener('input', renderHistory);

  document.getElementById('newTabBtn').onclick = () => { closeAllOverlays(); send({ type: 'new_tab', url: 'vela://yeni' }); };
  document.getElementById('newIncogBtn').onclick = () => { closeAllOverlays(); send({ type: 'new_incognito_tab' }); };
  document.getElementById('backBtn').onclick = () => send({ type: 'back' });
  document.getElementById('fwdBtn').onclick = () => send({ type: 'forward' });
  document.getElementById('reloadBtn').onclick = () => send({ type: 'reload' });
  document.getElementById('homeBtn').onclick = () => { closeAllOverlays(); send({ type: 'navigate', url: 'vela://yeni' }); };
  document.getElementById('bookmarkBtn').onclick = () => send({ type: 'toggle_bookmark' });
  document.getElementById('pipBtn').onclick = () => send({ type: 'pip' });
  document.getElementById('shieldBtn').onclick = () => openPanel('shieldPanel');
  document.getElementById('vaultBtn').onclick = () => openPanel('vaultPanel');
  document.getElementById('dlBtn').onclick = () => openPanel('dlPanel');
  document.getElementById('bmPanelBtn').onclick = () => openPanel('bmPanel');
  document.getElementById('histPanelBtn').onclick = () => openPanel('histPanel');
  document.getElementById('settingsBtn').onclick = () => openPanel('settingsPanel');
  document.getElementById('openDlBtn').onclick = () => send({ type: 'open_downloads' });
  document.getElementById('dlPageBtn').onclick = () => send({ type: 'download_tab_page', id: state.activeId });
  document.getElementById('dlVideoBtn').onclick = () => send({ type: 'download_tab_media', id: state.activeId, audio_only: false });
  document.getElementById('dlAudioBtn').onclick = () => send({ type: 'download_tab_media', id: state.activeId, audio_only: true });
  const runCustomDl = (mode) => {
    const inp = document.getElementById('dlCustomUrl');
    const u = (inp.value || '').trim();
    if (!u) { window.showToast('Lütfen bir bağlantı girin.'); return; }
    send({ type: 'download_custom_url', url: u, mode });
    inp.value = '';
  };
  document.getElementById('dlCustomPageBtn').onclick = () => runCustomDl('page');
  document.getElementById('dlCustomVideoBtn').onclick = () => runCustomDl('video');
  document.getElementById('dlCustomAudioBtn').onclick = () => runCustomDl('audio');
  document.getElementById('allowSiteBtn').onclick = () => send({ type: 'toggle_allowlist' });
  document.getElementById('applyReloadBtn').onclick = () => { closeAllOverlays(); send({ type: 'reload' }); };
  document.getElementById('clearHistBtn').onclick = () => send({ type: 'clear_history' });
  document.getElementById('printBtn').onclick = () => { closeAllOverlays(); send({ type: 'print' }); };
  document.getElementById('zoomTag').onclick = () => send({ type: 'zoom_set', delta: 0 });
  document.getElementById('zoomInBtn').onclick = () => send({ type: 'zoom_set', delta: 0.1 });
  document.getElementById('zoomOutBtn').onclick = () => send({ type: 'zoom_set', delta: -0.1 });
  document.getElementById('zoomResetBtn').onclick = () => send({ type: 'zoom_set', delta: 0 });

  document.getElementById('findNext').onclick = () => send({ type: 'find', query: document.getElementById('findInput').value, backward: false });
  document.getElementById('findPrev').onclick = () => send({ type: 'find', query: document.getElementById('findInput').value, backward: true });
  document.getElementById('findClose').onclick = closeAllOverlays;
  document.getElementById('findInput').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') send({ type: 'find', query: e.target.value, backward: e.shiftKey });
    else if (e.key === 'Escape') closeAllOverlays();
  });

  document.getElementById('checkUpdateBtn').onclick = () => {
    window.setUpdateStatus('Güncellemeler denetleniyor...');
    send({ type: 'check_update' });
  };
  document.getElementById('updateBtn').onclick = () => {
    send({ type: 'install_update' });
    window.showToast('Güncelleme indiriliyor, lütfen bekleyin...');
  };

  document.getElementById('urlInput').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      const val = e.target.value.trim();
      if (val) { closeAllOverlays(); send({ type: 'navigate', url: val }); e.target.blur(); }
    } else if (e.key === 'Escape') { e.target.blur(); closeAllOverlays(); }
  });

  function tg(key) { send({ type: 'toggle_setting', key }); }
  document.getElementById('tglMaster').onclick = () => tg('adblock_enabled');
  document.getElementById('tglYT').onclick = () => tg('youtube_adblock');
  document.getElementById('tglTW').onclick = () => tg('twitch_adblock');
  document.getElementById('tglKK').onclick = () => tg('kick_adblock');
  document.getElementById('tglCookie').onclick = () => tg('block_cookie_banners');
  document.getElementById('tglDnt').onclick = () => tg('anti_fingerprint');
  document.getElementById('tglBmBar').onclick = () => tg('show_bookmarks_bar');
  document.getElementById('tglSession').onclick = () => tg('restore_session');
  document.getElementById('tglAutoPass').onclick = () => tg('auto_save_passwords');
  document.getElementById('tglAutoPassSettings').onclick = () => tg('auto_save_passwords');
  document.getElementById('tglAutoUpd').onclick = () => tg('auto_update_check');

  document.getElementById('saveSettingsBtn').onclick = () => {
    send({
      type: 'save_settings',
      search_engine: document.getElementById('searchEngineSel').value,
      theme: document.getElementById('themeSel').value,
      github_repo: document.getElementById('repoInput').value.trim()
    });
    window.showToast('Ayarlar kaydedildi.');
  };

  document.addEventListener('keydown', (e) => {
    const k = e.key.toLowerCase();
    if (e.ctrlKey && e.shiftKey && k === 't') { e.preventDefault(); send({ type: 'reopen_tab' }); }
    else if (e.ctrlKey && e.shiftKey && k === 'n') { e.preventDefault(); send({ type: 'new_incognito_tab' }); }
    else if (e.ctrlKey && e.shiftKey && k === 'b') { e.preventDefault(); tg('show_bookmarks_bar'); }
    else if (e.ctrlKey && e.key === 'Tab') { e.preventDefault(); send({ type: 'cycle_tab', dir: e.shiftKey ? -1 : 1 }); }
    else if (e.ctrlKey && k >= '1' && k <= '9') { e.preventDefault(); send({ type: 'switch_index', index: parseInt(k, 10) - 1 }); }
    else if (e.ctrlKey && k === 't') { e.preventDefault(); send({ type: 'new_tab', url: 'vela://yeni' }); }
    else if (e.ctrlKey && k === 'w') { e.preventDefault(); send({ type: 'close_tab', id: state.activeId }); }
    else if (e.ctrlKey && k === 'l') { e.preventDefault(); window.focusUrlBar(); }
    else if (e.ctrlKey && k === 'k') { e.preventDefault(); openCmd(); }
    else if (e.ctrlKey && k === 'f') { e.preventDefault(); openFind(); }
    else if (e.ctrlKey && k === 'r') { e.preventDefault(); send({ type: 'reload' }); }
    else if (e.ctrlKey && k === 'd') { e.preventDefault(); send({ type: 'toggle_bookmark' }); }
    else if (e.ctrlKey && k === 'h') { e.preventDefault(); openPanel('histPanel'); }
    else if (e.ctrlKey && k === 'j') { e.preventDefault(); openPanel('dlPanel'); }
    else if (e.ctrlKey && k === 'p') { e.preventDefault(); send({ type: 'print' }); }
    else if (e.ctrlKey && (e.key === '+' || e.key === '=')) { e.preventDefault(); send({ type: 'zoom_set', delta: 0.1 }); }
    else if (e.ctrlKey && e.key === '-') { e.preventDefault(); send({ type: 'zoom_set', delta: -0.1 }); }
    else if (e.ctrlKey && e.key === '0') { e.preventDefault(); send({ type: 'zoom_set', delta: 0 }); }
    else if (e.key === 'F5') { e.preventDefault(); send({ type: 'reload' }); }
    else if (e.key === 'F11') { e.preventDefault(); send({ type: 'toggle_fullscreen' }); }
    else if (e.key === 'F12') { e.preventDefault(); send({ type: 'devtools' }); }
    else if (e.key === 'Escape') { closeAllOverlays(); }
  });

  send({ type: 'chrome_ready' });
</script>
</body>
</html>
"##
    .to_string()
}
