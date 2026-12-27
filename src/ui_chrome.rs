/// VELA v2.0 Üst Arayüz (Chrome)
/// Arc / Zen / Raycast çizgisinde modern, sade ve akıcı koyu cam arayüz.
/// Tüm IPC bağlantıları, kısayollar ve sekmeden sayfa/video/ses indirme özellikleri eksiksiz korunur.

pub fn build_chrome_html() -> String {
    r##"<!DOCTYPE html>
<html lang="tr">
<head>
<meta charset="UTF-8">
<title>VELA</title>
<style>
  /* Gece (Midnight) — varsayılan */
  :root {
    --bg: #0A0D14;
    --bg-bar: #111622;
    --bg-panel: rgba(16, 22, 34, 0.96);
    --bg-recess: rgba(255, 255, 255, 0.045);
    --surface: rgba(255, 255, 255, 0.065);
    --surface-hover: rgba(255, 255, 255, 0.11);
    --border: rgba(255, 255, 255, 0.08);
    --border-strong: rgba(255, 255, 255, 0.14);
    --text: #F4F6FA;
    --text-2: #B8C2D4;
    --muted: #7C889E;
    --accent: #3B82F6;
    --accent-2: #38BDF8;
    --accent-ring: rgba(59, 130, 246, 0.25);
    --ok: #34D399;
    --ok-bg: rgba(52, 211, 153, 0.12);
    --ok-bd: rgba(52, 211, 153, 0.28);
    --warn: #FBBF24;
    --danger: #FB7185;
    --danger-bg: rgba(251, 113, 133, 0.14);
    --incog: #C084FC;
    --btn-fg: #FFFFFF;
    --shadow: 0 20px 50px rgba(0, 0, 0, 0.62);
    --ease: cubic-bezier(0.22, 1, 0.36, 1);
  }
  /* Buz (Light) */
  [data-theme="obsidian"] {
    --bg: #E8ECF2;
    --bg-bar: #F5F7FA;
    --bg-panel: rgba(255, 255, 255, 0.97);
    --bg-recess: rgba(15, 23, 42, 0.05);
    --surface: rgba(15, 23, 42, 0.055);
    --surface-hover: rgba(15, 23, 42, 0.10);
    --border: rgba(15, 23, 42, 0.09);
    --border-strong: rgba(15, 23, 42, 0.16);
    --text: #0F172A;
    --text-2: #334155;
    --muted: #64748B;
    --accent: #2563EB;
    --accent-2: #0284C7;
    --accent-ring: rgba(37, 99, 235, 0.18);
    --ok: #059669;
    --ok-bg: rgba(5, 150, 105, 0.10);
    --ok-bd: rgba(5, 150, 105, 0.25);
    --warn: #D97706;
    --danger: #E11D48;
    --danger-bg: rgba(225, 29, 72, 0.10);
    --incog: #7C3AED;
    --btn-fg: #FFFFFF;
    --shadow: 0 18px 42px rgba(15, 23, 42, 0.18);
  }
  /* Yakut (Rose Dark) */
  [data-theme="crimson"] {
    --bg: #10090D;
    --bg-bar: #1A0E15;
    --bg-panel: rgba(24, 13, 19, 0.97);
    --bg-recess: rgba(255, 255, 255, 0.045);
    --surface: rgba(255, 255, 255, 0.07);
    --surface-hover: rgba(255, 255, 255, 0.115);
    --border: rgba(255, 255, 255, 0.085);
    --border-strong: rgba(255, 255, 255, 0.14);
    --text: #FAF4F6;
    --text-2: #D4BAC5;
    --muted: #987C88;
    --accent: #F43F5E;
    --accent-2: #FB7185;
    --accent-ring: rgba(244, 63, 94, 0.25);
    --ok: #34D399;
    --ok-bg: rgba(52, 211, 153, 0.12);
    --ok-bd: rgba(52, 211, 153, 0.28);
    --warn: #FBBF24;
    --danger: #FB7185;
    --danger-bg: rgba(251, 113, 133, 0.16);
    --incog: #E879F9;
    --btn-fg: #FFFFFF;
    --shadow: 0 20px 50px rgba(0, 0, 0, 0.65);
  }
  /* Zümrüt (Deep Mint) */
  [data-theme="emerald"] {
    --bg: #07100E;
    --bg-bar: #0D1B17;
    --bg-panel: rgba(12, 26, 22, 0.97);
    --bg-recess: rgba(255, 255, 255, 0.045);
    --surface: rgba(255, 255, 255, 0.068);
    --surface-hover: rgba(255, 255, 255, 0.11);
    --border: rgba(255, 255, 255, 0.08);
    --border-strong: rgba(255, 255, 255, 0.14);
    --text: #F0FAF6;
    --text-2: #B2CFC4;
    --muted: #769A8D;
    --accent: #10B981;
    --accent-2: #2DD4BF;
    --accent-ring: rgba(16, 185, 129, 0.25);
    --ok: #34D399;
    --ok-bg: rgba(52, 211, 153, 0.12);
    --ok-bd: rgba(52, 211, 153, 0.28);
    --warn: #FBBF24;
    --danger: #FB7185;
    --danger-bg: rgba(251, 113, 133, 0.14);
    --incog: #A78BFA;
    --btn-fg: #FFFFFF;
    --shadow: 0 20px 50px rgba(0, 0, 0, 0.65);
  }

  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  html, body {
    width: 100%; height: 100%;
    background: var(--bg);
    color: var(--text);
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, -apple-system, sans-serif;
    overflow: hidden;
    -webkit-font-smoothing: antialiased;
  }

  /* Sekme Çubuğu */
  .tabs-bar {
    height: 40px;
    background: var(--bg);
    display: flex;
    align-items: center;
    padding: 0 10px;
    gap: 6px;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 0 8px 0 2px;
    font-weight: 700;
    font-size: 12.5px;
    letter-spacing: 0.1em;
    color: var(--text);
    flex-shrink: 0;
  }
  .brand svg { width: 19px; height: 19px; flex-shrink: 0; }

  .tabs-list {
    display: flex;
    align-items: center;
    gap: 4px;
    flex: 1;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
    height: 100%;
  }
  .tabs-list::-webkit-scrollbar { display: none; }

  .tab {
    height: 30px;
    min-width: 112px;
    max-width: 230px;
    flex: 1 1 170px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 9px;
    padding: 0 7px 0 10px;
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    position: relative;
    transition: background-color 140ms var(--ease), color 140ms var(--ease), border-color 140ms var(--ease);
  }
  .tab.pinned {
    flex: 0 0 34px;
    min-width: 34px;
    max-width: 34px;
    justify-content: center;
    padding: 0;
  }
  .tab:hover { background: var(--surface); color: var(--text-2); }
  .tab.active {
    background: var(--bg-bar);
    color: var(--text);
    font-weight: 600;
    border-color: var(--border-strong);
    box-shadow: 0 2px 10px rgba(0, 0, 0, 0.18);
  }
  .tab-dot {
    width: 6px; height: 6px;
    border-radius: 50%;
    background: var(--muted);
    flex-shrink: 0;
    opacity: 0.45;
  }
  .tab.active .tab-dot { background: var(--accent-2); opacity: 1; }
  .tab.incognito .tab-dot { background: var(--incog); opacity: 1; }
  .tab-title {
    flex: 1;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .tab.pinned .tab-title, .tab.pinned .tab-close, .tab.pinned .tab-act { display: none; }
  .tab-act, .tab-close {
    width: 18px; height: 18px;
    border-radius: 5px;
    border: none;
    background: transparent;
    color: var(--muted);
    font-size: 11px;
    display: flex; align-items: center; justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    opacity: 0.65;
    transition: background-color 120ms var(--ease), color 120ms var(--ease), opacity 120ms var(--ease);
  }
  .tab:hover .tab-act, .tab.active .tab-act { opacity: 0.85; }
  .tab-act:hover { opacity: 1 !important; background: var(--surface-hover); color: var(--text); }
  .tab-act.muted { color: var(--danger); opacity: 1 !important; }
  .tab-close { font-size: 13.5px; }
  .tab-close:hover { opacity: 1 !important; background: var(--danger-bg); color: var(--danger); }

  .new-tab-btn {
    width: 28px; height: 28px;
    border-radius: 8px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--muted);
    font-size: 16px;
    display: flex; align-items: center; justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition: background-color 140ms var(--ease), color 140ms var(--ease);
  }
  .new-tab-btn:hover { background: var(--surface-hover); color: var(--text); }

  /* Gezinti Çubuğu */
  .nav-bar {
    height: 46px;
    background: var(--bg-bar);
    display: flex;
    align-items: center;
    padding: 0 10px;
    gap: 5px;
    border-top: 1px solid var(--border);
    border-bottom: 1px solid var(--border);
  }
  .icon-btn {
    width: 30px; height: 30px;
    border-radius: 8px;
    border: none;
    background: transparent;
    color: var(--text-2);
    display: flex; align-items: center; justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition: background-color 130ms var(--ease), color 130ms var(--ease), transform 100ms var(--ease);
  }
  .icon-btn:hover { background: var(--surface-hover); color: var(--text); }
  .icon-btn:active { transform: scale(0.95); }
  .icon-btn svg { width: 15px; height: 15px; }
  .icon-btn.bookmarked { color: var(--warn); }

  .omnibox {
    flex: 1;
    height: 32px;
    background: var(--bg-recess);
    border: 1px solid var(--border);
    border-radius: 99px;
    display: flex;
    align-items: center;
    padding: 0 6px 0 12px;
    gap: 8px;
    margin: 0 6px;
    transition: border-color 150ms var(--ease), box-shadow 150ms var(--ease), background-color 150ms var(--ease);
  }
  .omnibox:hover { border-color: var(--border-strong); }
  .omnibox:focus-within {
    border-color: var(--accent);
    background: var(--surface);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }
  .lock-icon { width: 13px; height: 13px; color: var(--ok); flex-shrink: 0; }
  .omnibox input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 12.5px;
    font-family: inherit;
    user-select: text;
  }
  .omnibox input::placeholder { color: var(--muted); }

  .zoom-tag {
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    color: var(--accent-2);
    background: var(--surface-hover);
    padding: 2px 7px;
    border-radius: 99px;
    cursor: pointer;
    display: none;
    font-weight: 600;
  }
  .zoom-tag.show { display: inline-block; }

  .shield-pill {
    height: 28px;
    padding: 0 10px;
    border-radius: 99px;
    border: 1px solid var(--ok-bd);
    background: var(--ok-bg);
    color: var(--ok);
    font-size: 12px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    display: flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    flex-shrink: 0;
    transition: transform 110ms var(--ease), filter 120ms var(--ease);
  }
  .shield-pill:hover { filter: brightness(1.1); }
  .shield-pill:active { transform: scale(0.96); }
  .shield-pill.off {
    border-color: var(--border);
    background: var(--surface);
    color: var(--muted);
  }
  .shield-pill svg { width: 13px; height: 13px; }

  .update-btn {
    display: none;
    height: 28px;
    padding: 0 12px;
    border-radius: 99px;
    border: none;
    background: var(--accent);
    color: var(--btn-fg);
    font-size: 12px;
    font-weight: 600;
    align-items: center;
    cursor: pointer;
    flex-shrink: 0;
  }
  .update-btn:hover { filter: brightness(1.12); }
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
    color: var(--text-2);
    font-size: 11.5px;
    cursor: pointer;
    white-space: nowrap;
  }
  .bm-chip:hover { background: var(--surface-hover); color: var(--text); }

  /* Açılır Paneller */
  .panel {
    display: none;
    position: fixed;
    top: 94px;
    right: 10px;
    width: 360px;
    max-height: calc(100vh - 106px);
    overflow-y: auto;
    background: var(--bg-panel);
    backdrop-filter: blur(22px);
    -webkit-backdrop-filter: blur(22px);
    border: 1px solid var(--border-strong);
    border-radius: 14px;
    padding: 16px;
    box-shadow: var(--shadow);
    z-index: 999;
  }
  .panel.open { display: block; }
  .panel.shifted { top: 124px; max-height: calc(100vh - 136px); }
  .panel h3 {
    font-size: 14px;
    font-weight: 600;
    margin-bottom: 12px;
    padding-bottom: 10px;
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 9px 0;
    border-bottom: 1px solid var(--border);
    font-size: 12.5px;
    color: var(--text-2);
    gap: 10px;
  }
  .row:last-child { border-bottom: none; }

  .stat-box {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-bottom: 10px;
  }
  .stat {
    background: var(--bg-recess);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 10px;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  .stat b { display: block; font-size: 20px; color: var(--ok); }
  .stat span { font-size: 11px; color: var(--muted); }

  .toggle {
    position: relative;
    width: 38px;
    height: 21px;
    background: var(--surface-hover);
    border: 1px solid var(--border-strong);
    border-radius: 99px;
    cursor: pointer;
    flex-shrink: 0;
    transition: background-color 150ms var(--ease), border-color 150ms var(--ease);
  }
  .toggle::after {
    content: '';
    position: absolute;
    top: 2px; left: 2px;
    width: 15px; height: 15px;
    border-radius: 50%;
    background: #FFFFFF;
    transition: transform 150ms var(--ease);
  }
  .toggle.on {
    background: var(--ok);
    border-color: var(--ok);
  }
  .toggle.on::after { transform: translateX(17px); }

  select, .field-input {
    background: var(--bg-recess);
    color: var(--text);
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    padding: 6px 9px;
    font-size: 12px;
    font-family: inherit;
    outline: none;
    user-select: text;
  }
  select:focus, .field-input:focus { border-color: var(--accent); box-shadow: 0 0 0 2px var(--accent-ring); }
  .field-input { width: 100%; margin-top: 5px; }

  .btn-primary {
    width: 100%;
    margin-top: 9px;
    padding: 8.5px 12px;
    border-radius: 9px;
    border: none;
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    color: var(--btn-fg);
    font-weight: 600;
    font-size: 12.5px;
    cursor: pointer;
    transition: filter 130ms var(--ease);
  }
  .btn-primary:hover { filter: brightness(1.09); }

  .btn-secondary {
    width: 100%;
    margin-top: 7px;
    padding: 7.5px 12px;
    border-radius: 9px;
    border: 1px solid var(--border-strong);
    background: var(--surface);
    color: var(--text);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }
  .btn-secondary:hover { background: var(--surface-hover); }
  .btn-secondary:disabled { opacity: 0.45; cursor: not-allowed; }

  .list-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 7px 9px;
    border-radius: 8px;
    cursor: pointer;
    font-size: 12px;
  }
  .list-item:hover { background: var(--surface-hover); }
  .list-item span { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; flex: 1; }
  .list-item button { border: none; background: transparent; color: var(--muted); cursor: pointer; font-size: 13px; padding: 0 4px; }
  .list-item button:hover { color: var(--danger); }

  .vault-card {
    background: var(--bg-recess);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 10px 11px;
    margin-bottom: 8px;
  }
  .vault-origin { font-size: 11.5px; font-weight: 600; color: var(--accent-2); word-break: break-all; }
  .vault-user { font-size: 12px; color: var(--text); margin-top: 2px; user-select: text; }
  .vault-pass { font-size: 11.5px; color: var(--muted); margin-top: 2px; user-select: text; }
  .vault-actions { display: flex; gap: 5px; margin-top: 8px; }

  .mini-btn {
    flex: 1;
    height: 26px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
  }
  .mini-btn:hover { background: var(--surface-hover); }
  .mini-btn.del { flex: 0 0 38px; color: var(--danger); background: var(--danger-bg); border-color: transparent; }
  .mini-btn.accent {
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    border-color: transparent;
    color: #FFFFFF;
    font-weight: 600;
  }
  .mini-btn.accent:hover { filter: brightness(1.08); }

  .muted-note { font-size: 11px; color: var(--muted); margin-top: 6px; line-height: 1.45; }
  .link-btn { border: none; background: transparent; color: var(--accent-2); cursor: pointer; font-size: 12px; font-weight: 500; }
  .link-btn:hover { text-decoration: underline; }
  .link-btn.danger { color: var(--danger); }

  /* Sayfada Bul */
  .find-bar {
    display: none;
    position: fixed;
    top: 94px; right: 12px;
    background: var(--bg-panel);
    backdrop-filter: blur(18px);
    -webkit-backdrop-filter: blur(18px);
    border: 1px solid var(--border-strong);
    border-radius: 12px;
    padding: 6px 8px;
    gap: 5px;
    align-items: center;
    box-shadow: var(--shadow);
    z-index: 1050;
  }
  .find-bar.open { display: flex; }
  .find-bar input {
    width: 190px;
    background: var(--bg-recess);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 7px;
    padding: 5px 9px;
    font-size: 12px;
    outline: none;
    user-select: text;
  }
  .find-bar input:focus { border-color: var(--accent); }

  /* Komut Paleti (Ctrl+K) */
  .cmd-backdrop {
    display: none;
    position: fixed;
    inset: 0;
    background: rgba(5, 8, 14, 0.52);
    backdrop-filter: blur(4px);
    -webkit-backdrop-filter: blur(4px);
    z-index: 1100;
    align-items: flex-start;
    justify-content: center;
    padding-top: 90px;
  }
  .cmd-backdrop.open { display: flex; }
  .cmd-box {
    width: 480px; max-width: 92vw;
    background: var(--bg-panel);
    border: 1px solid var(--border-strong);
    border-radius: 14px;
    padding: 12px;
    box-shadow: var(--shadow);
  }
  .cmd-box input {
    width: 100%; height: 38px;
    background: var(--bg-recess);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 9px;
    padding: 0 13px;
    font-size: 13.5px;
    outline: none;
    user-select: text;
    margin-bottom: 8px;
  }
  .cmd-box input:focus { border-color: var(--accent); box-shadow: 0 0 0 3px var(--accent-ring); }
  .cmd-list { max-height: 290px; overflow-y: auto; }

  .toast {
    display: none;
    position: fixed;
    top: 94px; left: 50%;
    transform: translateX(-50%);
    background: var(--bg-panel);
    border: 1px solid var(--accent);
    color: var(--text);
    padding: 7px 16px;
    border-radius: 99px;
    font-size: 12px;
    font-weight: 500;
    box-shadow: var(--shadow);
    z-index: 1200;
  }
  .toast.show { display: block; }

  @media (prefers-reduced-motion: reduce) {
    .tab, .icon-btn, .omnibox, .toggle, .toggle::after, .shield-pill { transition: none !important; }
  }
  .tab { border-radius: 10px 10px 4px 4px; }
  .tab-fav { width: 14px; height: 14px; flex: none; border-radius: 3px; }
  .tab-spin { width: 12px; height: 12px; flex: none; border: 2px solid var(--border-strong); border-top-color: var(--accent); border-radius: 50%; animation: spin .7s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .omnibox.busy { box-shadow: inset 0 -2px 0 var(--accent); }
  #sug { display: none; position: fixed; z-index: 200; padding: 6px; background: var(--bg-panel); color: var(--text); border: 1px solid var(--border-strong); border-radius: 12px; box-shadow: var(--shadow); }
  .sug-row { display: flex; gap: 10px; padding: 8px 10px; border-radius: 8px; white-space: nowrap; overflow: hidden; cursor: pointer; font-size: 13px; }
  .sug-row b { font-weight: 500; max-width: 55%; overflow: hidden; text-overflow: ellipsis; }
  .sug-row span { color: var(--muted); overflow: hidden; text-overflow: ellipsis; }
  .sug-row:hover, .sug-row.on { background: var(--surface-hover); }
  /* v2.1 görünüm: bağlı sekmeler, hap biçimli adres çubuğu */
  .tabs-bar { border-bottom: 0; }
  .tabs-list { align-items: flex-end; align-self: stretch; }
  .tab { height: 34px; border: 0; border-radius: 11px 11px 0 0; position: relative; max-width: 240px; }
  .tab.active { background: var(--bg-bar); box-shadow: none; font-weight: 500; }
  .tab::before, .tab::after { display: none; }
  .tab:not(.active):not(:hover) { box-shadow: inset -1px 0 0 0 var(--border); }
  .tab .tab-act { display: none; }
  .tab:hover .tab-act, .tab .tab-act.muted { display: inline-flex; align-items: center; justify-content: center; }
  .tab.pinned:hover .tab-act { display: none; }
  .tab-close { border-radius: 50%; }
  .new-tab-btn { border-radius: 50%; align-self: center; }
  .icon-btn { border-radius: 50%; width: 32px; height: 32px; flex: none; }
  .icon-btn svg { width: 17px; height: 17px; }
  .omnibox { border-radius: 999px; height: 34px; border-color: transparent; background: var(--bg-recess); }
  .omnibox:hover { background: var(--surface); }
  .omnibox:focus-within { background: var(--bg); border-color: var(--accent); box-shadow: 0 0 0 3px var(--accent-ring); }
  .panel { border-radius: 16px; padding: 18px; }
  .acct, .acct #acctForm { display: flex; flex-direction: column; gap: 8px; }
  .acct { margin-bottom: 16px; }
  .acct input, .acct button { font: inherit; padding: 8px 10px; border-radius: 9px; border: 1px solid var(--border-strong); background: var(--bg-recess); color: var(--text); }
  .acct button { cursor: pointer; }
  .acct small { color: var(--muted); }
</style>
</head>
<body>
  <div class="tabs-bar">
    <div class="brand" title="VELA Tarayıcı">
      <svg viewBox="0 0 64 64" fill="none" aria-hidden="true">
        <rect x="2" y="2" width="60" height="60" rx="16" fill="#0F172A" stroke="url(#vl-ring)" stroke-width="2.5"/>
        <path d="M15 17 L25 17 L33.5 45 L28 49 Z" fill="url(#vl-l)"/>
        <path d="M49 17 L39 17 L30.5 45 L36 49 Z" fill="url(#vl-r)"/>
        <defs>
          <linearGradient id="vl-l" x1="15" y1="17" x2="34" y2="49"><stop stop-color="#FFFFFF"/><stop offset="1" stop-color="#93C5FD"/></linearGradient>
          <linearGradient id="vl-r" x1="49" y1="17" x2="30" y2="49"><stop stop-color="#38BDF8"/><stop offset="1" stop-color="#3B82F6"/></linearGradient>
          <linearGradient id="vl-ring" x1="0" y1="0" x2="64" y2="64"><stop stop-color="#38BDF8" stop-opacity="0.7"/><stop offset="1" stop-color="#3B82F6" stop-opacity="0.4"/></linearGradient>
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
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><path d="M15 18l-6-6 6-6"/></svg>
    </button>
    <button class="icon-btn" id="fwdBtn" title="İleri">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><path d="M9 18l6-6-6-6"/></svg>
    </button>
    <button class="icon-btn" id="reloadBtn" title="Yenile (Ctrl+R)">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M21 12a9 9 0 1 1-3-6.7L21 8"/><path d="M21 3v5h-5"/></svg>
    </button>
    <button class="icon-btn" id="homeBtn" title="Ana sayfa">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 10.5L12 3l9 7.5"/><path d="M5 10v10h14V10"/></svg>
    </button>

    <div class="omnibox">
      <svg class="lock-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><rect x="4" y="11" width="16" height="10" rx="2.5"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>
      <input id="urlInput" type="text" placeholder="Web adresi gir, ara veya Ctrl+K ile komut aç" autocomplete="off" spellcheck="false" />
      <span class="zoom-tag" id="zoomTag" title="Yakınlaştırmayı sıfırla (Ctrl+0)">100%</span>
      <button class="icon-btn" id="bookmarkBtn" style="width:24px;height:24px;border-radius:99px" title="Yer imlerine ekle (Ctrl+D)">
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
    <button class="mini-btn" id="findPrev" style="flex:0 0 26px">↑</button>
    <button class="mini-btn" id="findNext" style="flex:0 0 26px">↓</button>
    <button class="mini-btn" id="findClose" style="flex:0 0 26px">×</button>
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
    <button class="btn-secondary" id="csvBtn" style="margin-top:0;margin-bottom:6px;">CSV’den şifre içe aktar</button>
    <input type="file" id="csvFile" accept=".csv,text/csv" hidden />
    <p id="csvInfo" style="font-size:11.5px;color:var(--muted);margin:0 0 10px;">Chrome: Google Şifre Yöneticisi → Ayarlar → Şifreleri dışa aktar.</p>
    <div id="vaultList"></div>
  </div>

  <!-- İndirmeler -->
  <div class="panel" id="dlPanel">
    <h3><span>İndirmeler</span><button id="openDlBtn" class="link-btn">Klasörü aç</button></h3>
    <div class="vault-card" style="margin-bottom:10px;">
      <div class="vault-origin" id="dlActiveLabel">Aktif sekmeyi indir</div>
      <div class="vault-actions">
        <button class="mini-btn" id="dlPageBtn" title="Aktif web sayfasını çevrimdışı HTML olarak kaydet">Web Sayfası</button>
        <button class="mini-btn accent" id="dlVideoBtn" title="YouTube, Twitch, Kick veya desteklenen videoyu indir">Video (MP4)</button>
        <button class="mini-btn" id="dlAudioBtn" title="Sadece sesi indir">Ses (MP3)</button>
      </div>
      <div class="muted-note">Video indirmeleri için yt-dlp ilk kullanımda otomatik kurulur.</div>
    </div>
    <div class="vault-card" style="margin-bottom:10px;">
      <div class="vault-user" style="font-size:11.5px;color:var(--muted);">Bağlantıdan indir (isteğe bağlı)</div>
      <input class="field-input" id="dlCustomUrl" placeholder="https://youtube.com/watch?v=... veya site adresi" style="margin-top:5px;" />
      <div class="vault-actions">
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
    <h3><span>Geçmiş</span><button id="clearHistBtn" class="link-btn danger">Temizle</button></h3>
    <input class="field-input" id="histSearch" placeholder="Geçmişte ara..." style="margin-top:0;margin-bottom:8px;" />
    <div id="histList"></div>
  </div>

  <!-- Ayarlar -->
  <div class="panel" id="settingsPanel">
    <div class="acct">
      <b id="acctTitle">Hesap</b>
      <div id="acctForm">
        <input id="acctName" placeholder="Kullanıcı adı" autocomplete="off">
        <input id="acctPass" type="password" placeholder="Parola (en az 6 karakter)">
        <button id="acctLogin">Giriş yap</button> <button id="acctReg">Hesap oluştur</button>
      </div>
      <button id="acctOut">Çıkış yap</button>
      <small id="acctInfo">Hesap bu bilgisayarda saklanır. Giriş veya çıkışta VELA yeniden başlar.</small>
    </div>
    <h3><span>VELA ayarları</span><span id="verLabel" style="font-size:11.5px;color:var(--muted);font-weight:500;">v2.0.0</span></h3>
    <div class="row">
      <span>Tema</span>
      <select id="themeSel">
        <option value="aurora">Gece (Midnight)</option>
        <option value="obsidian">Buz (Açık)</option>
        <option value="crimson">Yakut (Rose)</option>
        <option value="emerald">Zümrüt (Mint)</option>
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
      <div style="display:flex;gap:4px;">
        <button class="mini-btn" id="zoomOutBtn" style="width:26px;flex:none">-</button>
        <button class="mini-btn" id="zoomResetBtn" style="width:48px;flex:none">100%</button>
        <button class="mini-btn" id="zoomInBtn" style="width:26px;flex:none">+</button>
      </div>
    </div>
    <div style="margin-top:10px;padding-top:10px;border-top:1px solid var(--border);">
      <div style="font-size:12px;font-weight:600;margin-bottom:6px;color:var(--text);">Diğer tarayıcılardan aktar</div>
      <div style="font-size:11px;color:var(--muted);margin-bottom:6px;">Yer imi, geçmiş, kayıtlı şifreler, giriş ve otomatik doldurma e-postalarını geçirir.</div>
      <div style="display:grid;grid-template-columns:1fr 1fr;gap:5px;">
        <button class="mini-btn" id="impChromeBtn">Chrome</button>
        <button class="mini-btn" id="impBraveBtn">Brave</button>
        <button class="mini-btn" id="impOperaBtn">Opera GX</button>
        <button class="mini-btn" id="impAllBtn">Hepsini aktar</button>
      </div>
      <div id="importStatus" class="muted-note" style="text-align:left;margin-top:6px;"></div>
    </div>
    <div style="margin-top:8px;">
      <label style="font-size:11.5px;color:var(--muted);">GitHub deposu (sahip/depo)</label>
      <input class="field-input" id="repoInput" placeholder="rivendeniz/Vela-Browser" />
    </div>
    <button class="btn-primary" id="saveSettingsBtn">Ayarları kaydet</button>
    <button class="btn-secondary" id="printBtn">Sayfayı yazdır (Ctrl+P)</button>
    <button class="btn-secondary" id="checkUpdateBtn">Güncellemeleri denetle</button>
    <div id="updateStatus" class="muted-note" style="text-align:center;"></div>
  </div>

<script>
  const send = (msg) => window.ipc.postMessage(JSON.stringify(msg));
  const revealedVault = new Set();
  let reloadIcon = '';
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
  window.setImportStatus = (t) => { document.getElementById('importStatus').textContent = t; };
  window.focusUrlBar = () => { const i = document.getElementById('urlInput'); i.focus(); i.select(); };

  function openFind() {
    PANELS.forEach(p => document.getElementById(p).classList.remove('open'));
    document.getElementById('findBar').classList.add('open');
    send({ type: 'panel_toggle', open: true, find: true });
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
    { label: 'Diğer tarayıcılardan veri aktar (Chrome/Brave/Opera GX)', run: () => { openPanel('settingsPanel'); send({ type: 'import_browser', source: 'all' }); } },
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

    const list = document.getElementById('tabsList');
    list.innerHTML = '';
    state.tabs.forEach(t => {
      const div = document.createElement('div');
      div.className = 'tab' + (t.id === state.activeId ? ' active' : '') + (t.pinned ? ' pinned' : '') + (t.incognito ? ' incognito' : '');
      let dot = document.createElement('span'); dot.className = 'tab-dot';
      if (t.loading) dot.className = 'tab-spin';
      else if (!t.incognito && /^https?:/.test(t.url)) {
        const img = document.createElement('img'); img.className = 'tab-fav'; img.alt = '';
        img.src = new URL('/favicon.ico', t.url).href;
        const fallback = dot; img.onerror = () => img.replaceWith(fallback); dot = img;
      }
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
      div.title = t.title || 'Yeni Sekme';
      div.onauxclick = (e) => { if (e.button === 1) send({ type: 'close_tab', id: t.id }); };
      div.draggable = true;
      div.ondragstart = (e) => e.dataTransfer.setData('text/plain', String(t.id));
      div.ondragover = (e) => e.preventDefault();
      div.ondrop = (e) => { e.preventDefault(); const id = Number(e.dataTransfer.getData('text/plain')); if (id) send({ type: 'move_tab', id, to_id: t.id }); };
      list.appendChild(div);
    });

    const active = state.tabs.find(t => t.id === state.activeId);
    const urlInp = document.getElementById('urlInput');
    document.getElementById('acctTitle').textContent = state.account ? 'Hesap: ' + state.account : 'Hesap (misafir)';
    document.getElementById('acctForm').style.display = state.account ? 'none' : 'flex';
    document.getElementById('acctOut').style.display = state.account ? 'block' : 'none';
    const rb = document.getElementById('reloadBtn');
    reloadIcon = reloadIcon || rb.innerHTML;
    const busy = !!(active && active.loading);
    rb.innerHTML = busy ? '✕' : reloadIcon;
    rb.title = busy ? 'Durdur' : 'Yenile (Ctrl+R)';
    document.querySelector('.omnibox').classList.toggle('busy', busy);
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
  document.getElementById('reloadBtn').onclick = () => {
    const a = state.tabs.find(t => t.id === state.activeId);
    send({ type: a && a.loading ? 'stop' : 'reload' });
  };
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
  document.getElementById('impChromeBtn').onclick = () => send({ type: 'import_browser', source: 'chrome' });
  document.getElementById('impBraveBtn').onclick = () => send({ type: 'import_browser', source: 'brave' });
  document.getElementById('impOperaBtn').onclick = () => send({ type: 'import_browser', source: 'operagx' });
  document.getElementById('impAllBtn').onclick = () => send({ type: 'import_browser', source: 'all' });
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

  // Adres çubuğu önerileri (yer imleri + geçmiş)
  const urlBox = document.getElementById('urlInput');
  const sug = document.createElement('div'); sug.id = 'sug'; document.body.appendChild(sug);
  let picks = [], sel = -1;
  const hideSug = (release) => {
    if (sug.style.display !== 'block') return;
    sug.style.display = 'none'; picks = []; sel = -1;
    if (release) send({ type: 'panel_toggle', open: false });
  };
  const go = (url) => { hideSug(true); urlBox.blur(); send({ type: 'navigate', url }); };
  urlBox.addEventListener('input', () => {
    const q = urlBox.value.trim().toLocaleLowerCase('tr');
    const seen = new Set();
    const all = [...(state.bookmarks || []), ...[...(state.history || [])].reverse()];
    const found = !q ? [] : all.filter(h => {
      if (seen.has(h.url) || !((h.title || '') + ' ' + h.url).toLocaleLowerCase('tr').includes(q)) return false;
      seen.add(h.url); return true;
    }).slice(0, 7);
    if (!found.length) return hideSug(true);
    if (sug.style.display !== 'block') { closeAllOverlays(); send({ type: 'panel_toggle', open: true }); }
    picks = found; sel = -1; sug.innerHTML = '';
    const r = document.querySelector('.omnibox').getBoundingClientRect();
    Object.assign(sug.style, { display: 'block', left: r.left + 'px', top: (r.bottom + 4) + 'px', width: r.width + 'px' });
    found.forEach(h => {
      const row = document.createElement('div'); row.className = 'sug-row';
      const a = document.createElement('b'); a.textContent = h.title || h.url;
      const b = document.createElement('span'); b.textContent = h.url;
      row.append(a, b); row.onmousedown = (e) => { e.preventDefault(); go(h.url); };
      sug.appendChild(row);
    });
  });
  urlBox.addEventListener('keydown', (e) => {
    if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && picks.length) {
      e.preventDefault();
      sel = (sel + (e.key === 'ArrowDown' ? 1 : sel < 0 ? 0 : -1) + picks.length) % picks.length;
      [...sug.children].forEach((c, i) => c.classList.toggle('on', i === sel));
      urlBox.value = picks[sel].url;
    } else if (e.key === 'Enter' || e.key === 'Escape') { hideSug(true); }
  });
  urlBox.addEventListener('blur', () => hideSug(true));

  const acct = (action) => send({ type: 'account', action, name: document.getElementById('acctName').value, password: document.getElementById('acctPass').value });
  document.getElementById('acctLogin').onclick = () => acct('login');
  document.getElementById('acctReg').onclick = () => acct('register');
  document.getElementById('acctOut').onclick = () => acct('logout');
  window.accountMsg = (t) => { document.getElementById('acctInfo').textContent = t; };

  const csvFile = document.getElementById('csvFile');
  document.getElementById('csvBtn').onclick = () => csvFile.click();
  csvFile.onchange = async () => {
    const f = csvFile.files[0];
    if (f) send({ type: 'import_csv', text: await f.text() });
    csvFile.value = '';
  };
  window.csvMsg = (t) => { document.getElementById('csvInfo').textContent = t; };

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
