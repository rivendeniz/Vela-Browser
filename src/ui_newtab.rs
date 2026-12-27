/// VELA v2.0 Yeni Sekme Sayfası — Arc / Raycast çizgisinde sade, ferah ve modern başlangıç ekranı.
use crate::storage::Shortcut;

pub fn build_newtab_html(
    shortcuts: &[Shortcut],
    total_blocked: u64,
    saved_passwords: usize,
    theme: &str,
    version: &str,
) -> String {
    let shortcuts_json = serde_json::to_string(shortcuts).unwrap_or_else(|_| "[]".to_string());
    let version_json = serde_json::to_string(version).unwrap_or_else(|_| "\"2.0.0\"".to_string());
    let theme_json = serde_json::to_string(theme).unwrap_or_else(|_| "\"aurora\"".to_string());

    format!(
        r##"<!DOCTYPE html>
<html lang="tr">
<head>
<meta charset="UTF-8">
<title>Yeni Sekme — VELA</title>
<style>
  :root {{
    --bg: #0A0D14;
    --glow: rgba(59, 130, 246, 0.14);
    --surface: rgba(255, 255, 255, 0.05);
    --surface-hover: rgba(255, 255, 255, 0.09);
    --border: rgba(255, 255, 255, 0.09);
    --border-strong: rgba(255, 255, 255, 0.16);
    --text: #F4F6FA;
    --muted: #8492A8;
    --accent: #3B82F6;
    --accent-2: #38BDF8;
    --accent-ring: rgba(59, 130, 246, 0.25);
    --ok: #34D399;
    --danger: #FB7185;
    --ease: cubic-bezier(0.22, 1, 0.36, 1);
  }}
  [data-theme="obsidian"] {{
    --bg: #F2F4F8;
    --glow: rgba(37, 99, 235, 0.08);
    --surface: rgba(255, 255, 255, 0.85);
    --surface-hover: #FFFFFF;
    --border: rgba(15, 23, 42, 0.09);
    --border-strong: rgba(15, 23, 42, 0.16);
    --text: #0F172A;
    --muted: #64748B;
    --accent: #2563EB;
    --accent-2: #0284C7;
    --accent-ring: rgba(37, 99, 235, 0.18);
    --ok: #059669;
    --danger: #E11D48;
  }}
  [data-theme="crimson"] {{
    --bg: #10090D;
    --glow: rgba(244, 63, 94, 0.13);
    --surface: rgba(255, 255, 255, 0.05);
    --surface-hover: rgba(255, 255, 255, 0.095);
    --border: rgba(255, 255, 255, 0.09);
    --border-strong: rgba(255, 255, 255, 0.16);
    --text: #FAF4F6;
    --muted: #9D808D;
    --accent: #F43F5E;
    --accent-2: #FB7185;
    --accent-ring: rgba(244, 63, 94, 0.25);
    --ok: #34D399;
    --danger: #FB7185;
  }}
  [data-theme="emerald"] {{
    --bg: #07100E;
    --glow: rgba(16, 185, 129, 0.13);
    --surface: rgba(255, 255, 255, 0.05);
    --surface-hover: rgba(255, 255, 255, 0.095);
    --border: rgba(255, 255, 255, 0.09);
    --border-strong: rgba(255, 255, 255, 0.16);
    --text: #F0FAF6;
    --muted: #7BA193;
    --accent: #10B981;
    --accent-2: #2DD4BF;
    --accent-ring: rgba(16, 185, 129, 0.25);
    --ok: #34D399;
    --danger: #FB7185;
  }}

  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    min-height: 100vh;
    background: var(--bg);
    background-image: radial-gradient(680px circle at 50% 24%, var(--glow), transparent 72%);
    color: var(--text);
    font-family: 'Segoe UI Variable Display', 'Segoe UI', system-ui, -apple-system, sans-serif;
    -webkit-font-smoothing: antialiased;
  }}

  main {{
    min-height: 100vh;
    max-width: 720px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 40px 24px 68px;
    gap: 28px;
  }}

  .hero {{
    text-align: center;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
  }}
  .clock {{
    font-size: 62px;
    font-weight: 600;
    letter-spacing: -0.04em;
    font-variant-numeric: tabular-nums;
    line-height: 1;
    color: var(--text);
  }}
  .date {{
    font-size: 14px;
    color: var(--muted);
    font-weight: 400;
  }}

  /* Arama Kutusu */
  .search-box {{
    width: 100%;
    max-width: 580px;
    display: flex;
    align-items: center;
    background: var(--surface);
    backdrop-filter: blur(18px);
    -webkit-backdrop-filter: blur(18px);
    border: 1px solid var(--border-strong);
    border-radius: 16px;
    padding: 6px 6px 6px 18px;
    gap: 10px;
    box-shadow: 0 12px 36px rgba(0, 0, 0, 0.18);
    transition: border-color 150ms var(--ease), box-shadow 150ms var(--ease), background-color 150ms var(--ease);
  }}
  .search-box:focus-within {{
    border-color: var(--accent);
    background: var(--surface-hover);
    box-shadow: 0 0 0 4px var(--accent-ring), 0 16px 40px rgba(0, 0, 0, 0.22);
  }}
  .search-icon {{
    width: 18px;
    height: 18px;
    color: var(--muted);
    flex-shrink: 0;
  }}
  .search-box input {{
    flex: 1;
    height: 40px;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 14.5px;
    font-family: inherit;
  }}
  .search-box input::placeholder {{ color: var(--muted); }}
  .search-btn {{
    border: none;
    border-radius: 11px;
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    color: #FFFFFF;
    font-family: inherit;
    font-weight: 600;
    font-size: 13px;
    height: 38px;
    padding: 0 20px;
    cursor: pointer;
    transition: filter 130ms var(--ease);
  }}
  .search-btn:hover {{ filter: brightness(1.09); }}

  /* Kısayollar */
  .shortcuts-wrap {{
    width: 100%;
    max-width: 620px;
  }}
  .shortcuts-grid {{
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(108px, 1fr));
    gap: 12px;
  }}
  .tile {{
    position: relative;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 16px 10px 14px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 9px;
    cursor: pointer;
    transition: transform 140ms var(--ease), background-color 140ms var(--ease), border-color 140ms var(--ease);
  }}
  .tile:hover {{
    transform: translateY(-2px);
    background: var(--surface-hover);
    border-color: var(--border-strong);
  }}
  .tile-remove {{
    position: absolute;
    top: 6px;
    right: 6px;
    width: 20px;
    height: 20px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--muted);
    font-size: 14px;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    cursor: pointer;
  }}
  .tile:hover .tile-remove {{ opacity: 1; }}
  .tile-remove:hover {{ color: var(--danger); background: rgba(251, 113, 133, 0.14); }}
  .tile-monogram {{
    width: 40px;
    height: 40px;
    border-radius: 12px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 16px;
    font-weight: 700;
    color: #FFFFFF;
  }}
  .tile-label {{
    max-width: 100%;
    font-size: 12px;
    font-weight: 500;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .tile-add {{
    border-style: dashed;
    border-color: var(--border-strong);
    background: transparent;
  }}
  .tile-add .tile-monogram {{
    background: var(--surface);
    color: var(--accent-2);
    font-size: 20px;
    font-weight: 500;
  }}

  /* Alt Durum Kapsülü */
  .status-pill {{
    display: flex;
    align-items: center;
    gap: 16px;
    flex-wrap: wrap;
    justify-content: center;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 99px;
    padding: 8px 18px;
    font-size: 12px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }}
  .status-pill strong {{ color: var(--text); font-weight: 600; }}
  .dot-ok {{
    display: inline-block;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--ok);
    margin-right: 6px;
    vertical-align: middle;
  }}

  /* Modal */
  .modal-backdrop {{
    display: none;
    position: fixed;
    inset: 0;
    background: rgba(5, 8, 14, 0.58);
    backdrop-filter: blur(6px);
    -webkit-backdrop-filter: blur(6px);
    z-index: 50;
    align-items: center;
    justify-content: center;
    padding: 20px;
  }}
  .modal-backdrop.open {{ display: flex; }}
  .modal {{
    width: 100%;
    max-width: 370px;
    background: #121826;
    color: #F4F6FA;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 16px;
    padding: 22px;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.6);
  }}
  [data-theme="obsidian"] .modal {{
    background: #FFFFFF;
    color: #0F172A;
    border-color: rgba(15, 23, 42, 0.14);
  }}
  .modal h2 {{ font-size: 15.5px; font-weight: 600; margin-bottom: 16px; }}
  .field {{ margin-bottom: 12px; }}
  .field label {{ display: block; font-size: 12px; color: var(--muted); margin-bottom: 5px; }}
  .field input {{
    width: 100%;
    height: 38px;
    border-radius: 9px;
    border: 1px solid var(--border-strong);
    background: var(--surface);
    color: var(--text);
    padding: 0 12px;
    font-size: 13px;
    outline: none;
  }}
  .field input:focus {{ border-color: var(--accent); }}
  .modal-actions {{ display: flex; justify-content: flex-end; gap: 8px; margin-top: 16px; }}
  .btn-ghost {{
    height: 34px; padding: 0 14px; border-radius: 9px;
    border: 1px solid var(--border-strong); background: transparent;
    color: var(--text); font-size: 12.5px; cursor: pointer;
  }}
  .btn-save {{
    height: 34px; padding: 0 18px; border-radius: 9px; border: none;
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    color: #FFFFFF; font-size: 12.5px; font-weight: 600; cursor: pointer;
  }}

  @media (max-width: 560px) {{
    .clock {{ font-size: 46px; }}
  }}
  @media (prefers-reduced-motion: reduce) {{
    *, *::before, *::after {{ transition: none !important; }}
  }}
</style>
</head>
<body>
  <main>
    <div class="hero">
      <div class="clock" id="clock">00:00</div>
      <div class="date" id="date"></div>
    </div>

    <form class="search-box" id="searchForm">
      <svg class="search-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>
      <input id="q" type="text" placeholder="Web'de ara veya adres gir..." autofocus autocomplete="off" />
      <button class="search-btn" type="submit">Ara</button>
    </form>

    <div class="shortcuts-wrap">
      <div class="shortcuts-grid" id="shortcutsGrid"></div>
    </div>

    <div class="status-pill">
      <span><span class="dot-ok"></span>Kalkan aktif</span>
      <span><strong>{total_blocked}</strong> engellendi</span>
      <span><strong>{saved_passwords}</strong> şifre</span>
      <span id="footerVer">VELA</span>
    </div>
  </main>

  <div class="modal-backdrop" id="modal">
    <div class="modal">
      <h2>Kısayol ekle</h2>
      <form id="shortcutForm">
        <div class="field">
          <label for="scTitle">Kısayol adı</label>
          <input id="scTitle" type="text" placeholder="Örnek: Reddit" maxlength="32" required />
        </div>
        <div class="field">
          <label for="scUrl">Web adresi</label>
          <input id="scUrl" type="text" placeholder="Örnek: reddit.com" required />
        </div>
        <div class="modal-actions">
          <button type="button" class="btn-ghost" id="cancelModal">Vazgeç</button>
          <button type="submit" class="btn-save">Ekle</button>
        </div>
      </form>
    </div>
  </div>

<script>
  const INITIAL_SHORTCUTS = {shortcuts_json};
  const VERSION = {version_json};
  const INITIAL_THEME = {theme_json};

  window.setTheme = (t) => {{
    if (!t || t === 'aurora') document.documentElement.removeAttribute('data-theme');
    else document.documentElement.setAttribute('data-theme', t);
  }};
  window.setTheme(INITIAL_THEME);

  document.getElementById('footerVer').textContent = 'v' + VERSION;

  function updateClock() {{
    const now = new Date();
    document.getElementById('clock').textContent = now.toLocaleTimeString('tr-TR', {{ hour: '2-digit', minute: '2-digit' }});
    document.getElementById('date').textContent = now.toLocaleDateString('tr-TR', {{ weekday: 'long', day: 'numeric', month: 'long' }});
  }}
  updateClock();
  setInterval(updateClock, 15000);

  function post(obj) {{
    if (window.ipc && typeof window.ipc.postMessage === 'function') {{
      window.ipc.postMessage(JSON.stringify(obj));
    }}
  }}

  function renderShortcuts(items) {{
    const grid = document.getElementById('shortcutsGrid');
    grid.innerHTML = '';

    items.forEach((sc, idx) => {{
      const tile = document.createElement('div');
      tile.className = 'tile';

      const rm = document.createElement('button');
      rm.type = 'button';
      rm.className = 'tile-remove';
      rm.title = 'Kısayolu kaldır';
      rm.textContent = '×';
      rm.addEventListener('click', (e) => {{
        e.stopPropagation();
        post({{ type: 'remove_shortcut', index: idx }});
      }});

      const mono = document.createElement('div');
      mono.className = 'tile-monogram';
      mono.style.background = sc.color || '#3B82F6';
      mono.textContent = (sc.title || '?').trim().charAt(0).toUpperCase() || '?';

      const label = document.createElement('span');
      label.className = 'tile-label';
      label.textContent = sc.title || sc.url;

      tile.appendChild(rm);
      tile.appendChild(mono);
      tile.appendChild(label);
      tile.addEventListener('click', () => {{
        post({{ type: 'newtab_nav', url: sc.url }});
      }});
      grid.appendChild(tile);
    }});

    const addTile = document.createElement('div');
    addTile.className = 'tile tile-add';
    const addIcon = document.createElement('div');
    addIcon.className = 'tile-monogram';
    addIcon.textContent = '+';
    const addLabel = document.createElement('span');
    addLabel.className = 'tile-label';
    addLabel.textContent = 'Ekle';
    addTile.appendChild(addIcon);
    addTile.appendChild(addLabel);
    addTile.addEventListener('click', openModal);
    grid.appendChild(addTile);
  }}

  window.renderShortcuts = renderShortcuts;
  renderShortcuts(INITIAL_SHORTCUTS);

  const modal = document.getElementById('modal');
  function openModal() {{
    modal.classList.add('open');
    document.getElementById('scTitle').value = '';
    document.getElementById('scUrl').value = '';
    document.getElementById('scTitle').focus();
  }}
  function closeModal() {{ modal.classList.remove('open'); }}
  document.getElementById('cancelModal').addEventListener('click', closeModal);
  modal.addEventListener('click', (e) => {{ if (e.target === modal) closeModal(); }});
  document.addEventListener('keydown', (e) => {{ if (e.key === 'Escape') closeModal(); }});

  document.getElementById('shortcutForm').addEventListener('submit', (e) => {{
    e.preventDefault();
    const title = document.getElementById('scTitle').value.trim();
    const url = document.getElementById('scUrl').value.trim();
    if (!title || !url) return;
    post({{ type: 'add_shortcut', title, url }});
    closeModal();
  }});

  document.getElementById('searchForm').addEventListener('submit', (e) => {{
    e.preventDefault();
    const val = document.getElementById('q').value.trim();
    if (val) post({{ type: 'newtab_nav', url: val }});
  }});
</script>
</body>
</html>
"##
    )
}
