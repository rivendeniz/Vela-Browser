/// VELA v2.0 Yeni Sekme Sayfası — 4 tema destekli, özelleştirilebilir kısayollar.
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
    --bg: #060911;
    --surface: rgba(14, 21, 38, 0.72);
    --surface-strong: rgba(18, 26, 46, 0.9);
    --border: rgba(255, 255, 255, 0.09);
    --border-hover: rgba(56, 189, 248, 0.45);
    --text: #F1F5F9;
    --muted: #94A3B8;
    --accent: #38BDF8;
    --accent-2: #6366F1;
    --accent-3: #A855F7;
    --orb1: #38BDF8;
    --orb2: #A855F7;
    --orb3: #6366F1;
  }}
  [data-theme="obsidian"] {{
    --bg: #050507;
    --surface: rgba(18, 18, 22, 0.78);
    --surface-strong: rgba(28, 28, 34, 0.94);
    --border-hover: rgba(148, 163, 184, 0.45);
    --accent: #E2E8F0;
    --accent-2: #94A3B8;
    --accent-3: #64748B;
    --orb1: #334155;
    --orb2: #1E293B;
    --orb3: #0F172A;
  }}
  [data-theme="crimson"] {{
    --bg: #090509;
    --surface: rgba(28, 12, 19, 0.74);
    --surface-strong: rgba(40, 16, 26, 0.92);
    --border-hover: rgba(244, 63, 94, 0.5);
    --accent: #FB7185;
    --accent-2: #F43F5E;
    --accent-3: #F59E0B;
    --orb1: #F43F5E;
    --orb2: #F59E0B;
    --orb3: #9F1239;
  }}
  [data-theme="emerald"] {{
    --bg: #040B09;
    --surface: rgba(9, 27, 23, 0.74);
    --surface-strong: rgba(12, 38, 32, 0.92);
    --border-hover: rgba(52, 211, 153, 0.5);
    --accent: #34D399;
    --accent-2: #10B981;
    --accent-3: #06B6D4;
    --orb1: #10B981;
    --orb2: #06B6D4;
    --orb3: #047857;
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    min-height: 100vh;
    background: var(--bg);
    color: var(--text);
    font-family: 'Inter', 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif;
    overflow-x: hidden;
  }}

  .aurora {{
    position: fixed;
    inset: 0;
    z-index: 0;
    overflow: hidden;
    pointer-events: none;
    background: var(--bg);
  }}
  .aurora-orb {{
    position: absolute;
    border-radius: 50%;
    filter: blur(92px);
    opacity: 0.42;
    will-change: transform;
  }}
  .orb-1 {{
    width: 540px; height: 540px;
    top: -170px; left: -120px;
    background: radial-gradient(circle, var(--orb1), transparent 70%);
    animation: driftA 22s ease-in-out infinite alternate;
  }}
  .orb-2 {{
    width: 580px; height: 580px;
    top: -130px; right: -150px;
    background: radial-gradient(circle, var(--orb2), transparent 70%);
    animation: driftB 26s ease-in-out infinite alternate;
  }}
  .orb-3 {{
    width: 500px; height: 500px;
    bottom: -190px; left: 32%;
    background: radial-gradient(circle, var(--orb3), transparent 70%);
    animation: driftC 24s ease-in-out infinite alternate;
  }}
  .aurora-grid {{
    position: absolute;
    inset: 0;
    background-image:
      linear-gradient(rgba(255,255,255,0.025) 1px, transparent 1px),
      linear-gradient(90deg, rgba(255,255,255,0.025) 1px, transparent 1px);
    background-size: 64px 64px;
    mask-image: radial-gradient(ellipse 80% 70% at 50% 42%, #000 10%, transparent 80%);
    -webkit-mask-image: radial-gradient(ellipse 80% 70% at 50% 42%, #000 10%, transparent 80%);
  }}
  @keyframes driftA {{
    0% {{ transform: translate3d(0, 0, 0) scale(1); }}
    100% {{ transform: translate3d(90px, 55px, 0) scale(1.12); }}
  }}
  @keyframes driftB {{
    0% {{ transform: translate3d(0, 0, 0) scale(1.06); }}
    100% {{ transform: translate3d(-85px, 70px, 0) scale(0.95); }}
  }}
  @keyframes driftC {{
    0% {{ transform: translate3d(0, 0, 0) scale(1); }}
    100% {{ transform: translate3d(-60px, -65px, 0) scale(1.14); }}
  }}

  main {{
    position: relative;
    z-index: 1;
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 40px 24px 64px;
  }}

  .masthead {{
    display: flex;
    align-items: center;
    gap: 14px;
    margin-bottom: 10px;
  }}
  .masthead svg {{
    width: 52px; height: 52px;
    filter: drop-shadow(0 10px 28px rgba(0, 0, 0, 0.45));
  }}
  .brand {{
    font-size: clamp(2.4rem, 4.4vw, 3.3rem);
    font-weight: 800;
    letter-spacing: -0.04em;
    background: linear-gradient(125deg, #F8FAFC 10%, var(--accent) 52%, var(--accent-3) 94%);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    line-height: 1;
  }}

  .clock {{
    font-size: clamp(3.2rem, 6vw, 4.6rem);
    font-weight: 200;
    letter-spacing: -0.03em;
    font-variant-numeric: tabular-nums;
    color: #F8FAFC;
    line-height: 1.08;
    margin-top: 8px;
  }}
  .date {{
    font-size: 13.5px;
    color: var(--muted);
    margin-top: 4px;
    margin-bottom: 30px;
  }}

  .search-box {{
    width: 100%;
    max-width: 640px;
    height: 54px;
    background: var(--surface);
    backdrop-filter: blur(18px);
    -webkit-backdrop-filter: blur(18px);
    border: 1px solid var(--border);
    border-radius: 16px;
    display: flex;
    align-items: center;
    padding: 0 8px 0 18px;
    gap: 12px;
    box-shadow: 0 18px 48px rgba(0, 0, 0, 0.48), inset 0 1px 0 rgba(255,255,255,0.06);
    transition: border-color 180ms cubic-bezier(0.22, 1, 0.36, 1),
                box-shadow 180ms cubic-bezier(0.22, 1, 0.36, 1),
                background-color 180ms cubic-bezier(0.22, 1, 0.36, 1);
  }}
  .search-box:focus-within {{
    background: var(--surface-strong);
    border-color: var(--border-hover);
    box-shadow: 0 0 0 3px rgba(56, 189, 248, 0.14), 0 22px 52px rgba(0, 0, 0, 0.52);
  }}
  .search-icon {{
    width: 18px; height: 18px;
    color: var(--muted);
    flex-shrink: 0;
  }}
  .search-box input {{
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 15px;
  }}
  .search-box input::placeholder {{ color: #64748B; }}
  .search-btn {{
    height: 38px;
    padding: 0 20px;
    border-radius: 11px;
    border: none;
    background: linear-gradient(135deg, var(--accent-2), var(--accent-3));
    color: #FFF;
    font-weight: 600;
    font-size: 13.5px;
    cursor: pointer;
    transition: opacity 160ms ease-out, transform 160ms cubic-bezier(0.22, 1, 0.36, 1);
  }}
  .search-btn:hover {{ opacity: 0.92; transform: translateY(-1px); }}

  .shortcuts-wrap {{
    width: 100%;
    max-width: 720px;
    margin-top: 34px;
  }}
  .shortcuts-grid {{
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
    gap: 14px;
  }}
  .tile {{
    position: relative;
    background: var(--surface);
    backdrop-filter: blur(14px);
    -webkit-backdrop-filter: blur(14px);
    border: 1px solid var(--border);
    border-radius: 16px;
    padding: 18px 10px 16px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    cursor: pointer;
    transition: transform 180ms cubic-bezier(0.22, 1, 0.36, 1),
                border-color 180ms ease-out,
                background-color 180ms ease-out;
  }}
  .tile:hover {{
    transform: translateY(-3px);
    border-color: var(--border-hover);
    background: var(--surface-strong);
  }}
  .tile-remove {{
    position: absolute;
    top: 6px; right: 6px;
    width: 22px; height: 22px;
    border-radius: 7px;
    border: none;
    background: rgba(6, 9, 17, 0.72);
    color: var(--muted);
    font-size: 14px;
    line-height: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    cursor: pointer;
    transition: opacity 150ms ease-out, color 150ms ease-out, background-color 150ms ease-out;
  }}
  .tile:hover .tile-remove {{ opacity: 1; }}
  .tile-remove:hover {{ background: rgba(244, 63, 94, 0.22); color: #FB7185; }}

  .tile-monogram {{
    width: 44px; height: 44px;
    border-radius: 13px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 18px;
    font-weight: 700;
    color: #FFFFFF;
    box-shadow: 0 8px 20px rgba(0, 0, 0, 0.3);
  }}
  .tile-label {{
    max-width: 100%;
    font-size: 13px;
    font-weight: 500;
    color: #E2E8F0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .tile-add {{
    border-style: dashed;
    border-color: rgba(255, 255, 255, 0.16);
    background: rgba(14, 21, 38, 0.34);
  }}
  .tile-add .tile-monogram {{
    background: rgba(255, 255, 255, 0.06);
    color: var(--accent);
    box-shadow: none;
    font-size: 24px;
    font-weight: 400;
  }}

  .status-line {{
    margin-top: 32px;
    font-size: 13px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }}
  .status-line b {{
    color: #E2E8F0;
    font-weight: 600;
  }}
  .status-dot {{
    display: inline-block;
    width: 7px; height: 7px;
    border-radius: 50%;
    background: #22C55E;
    margin-right: 7px;
    vertical-align: middle;
    box-shadow: 0 0 10px rgba(34, 197, 94, 0.7);
  }}

  .footer {{
    position: fixed;
    bottom: 16px;
    left: 0; right: 0;
    text-align: center;
    font-size: 12px;
    color: #64748B;
    z-index: 1;
  }}

  .modal-backdrop {{
    display: none;
    position: fixed;
    inset: 0;
    background: rgba(3, 5, 10, 0.68);
    backdrop-filter: blur(8px);
    -webkit-backdrop-filter: blur(8px);
    z-index: 50;
    align-items: center;
    justify-content: center;
    padding: 20px;
  }}
  .modal-backdrop.open {{ display: flex; }}
  .modal {{
    width: 100%;
    max-width: 390px;
    background: #0F1629;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 18px;
    padding: 22px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.65);
  }}
  .modal h2 {{
    font-size: 16px;
    font-weight: 600;
    margin-bottom: 16px;
  }}
  .field {{ margin-bottom: 14px; }}
  .field label {{
    display: block;
    font-size: 12.5px;
    color: var(--muted);
    margin-bottom: 6px;
  }}
  .field input {{
    width: 100%;
    height: 40px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: #070B14;
    color: var(--text);
    padding: 0 12px;
    font-size: 13.5px;
    outline: none;
    transition: border-color 150ms ease-out;
  }}
  .field input:focus {{ border-color: var(--border-hover); }}
  .modal-actions {{
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    margin-top: 18px;
  }}
  .btn-ghost {{
    height: 36px;
    padding: 0 14px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font-size: 13px;
    cursor: pointer;
  }}
  .btn-ghost:hover {{ color: var(--text); border-color: rgba(255,255,255,0.25); }}
  .btn-save {{
    height: 36px;
    padding: 0 18px;
    border-radius: 10px;
    border: none;
    background: linear-gradient(135deg, var(--accent-2), var(--accent-3));
    color: #FFF;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }}

  @media (prefers-reduced-motion: reduce) {{
    .aurora-orb {{ animation: none !important; }}
    .tile, .search-box, .search-btn, .tile-remove {{ transition: none !important; }}
  }}
</style>
</head>
<body>
  <div class="aurora" aria-hidden="true">
    <div class="aurora-orb orb-1"></div>
    <div class="aurora-orb orb-2"></div>
    <div class="aurora-orb orb-3"></div>
    <div class="aurora-grid"></div>
  </div>

  <main>
    <div class="masthead">
      <svg viewBox="0 0 64 64" fill="none">
        <rect x="2" y="2" width="60" height="60" rx="16" fill="#0B1020" stroke="url(#vr)" stroke-width="2.5"/>
        <path d="M13 17 L24 17 L33 45 L28 50 Z" fill="url(#vl)"/>
        <path d="M51 17 L40 17 L31 45 L36 50 Z" fill="url(#vr2)"/>
        <path d="M32 27 L37 17 L41 17 L32 39 L23 17 L27 17 Z" fill="#FFFFFF" fill-opacity="0.95"/>
        <defs>
          <linearGradient id="vl" x1="0" y1="0" x2="64" y2="64">
            <stop stop-color="#38BDF8"/><stop offset="1" stop-color="#8B5CF6"/>
          </linearGradient>
          <linearGradient id="vr2" x1="0" y1="0" x2="64" y2="64">
            <stop stop-color="#A855F7"/><stop offset="1" stop-color="#22D3EE"/>
          </linearGradient>
          <linearGradient id="vr" x1="0" y1="0" x2="64" y2="64">
            <stop stop-color="#38BDF8" stop-opacity="0.75"/><stop offset="1" stop-color="#A855F7" stop-opacity="0.65"/>
          </linearGradient>
        </defs>
      </svg>
      <div class="brand">VELA</div>
    </div>

    <div class="clock" id="clock">00:00</div>
    <div class="date" id="date"></div>

    <form class="search-box" id="searchForm">
      <svg class="search-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>
      <input id="q" type="text" placeholder="Web'de ara veya bir adres yaz (Ctrl+K komut paleti)" autofocus autocomplete="off" />
      <button class="search-btn" type="submit">Ara</button>
    </form>

    <section class="shortcuts-wrap" aria-label="Ana ekran kısayolları">
      <div class="shortcuts-grid" id="shortcutsGrid"></div>
    </section>

    <p class="status-line">
      <span class="status-dot"></span>
      YouTube, Twitch ve Kick reklam kalkanı etkin · <b>{total_blocked}</b> reklam engellendi · <b>{saved_passwords}</b> kayıtlı şifre
    </p>
  </main>

  <div class="footer" id="footerVer">VELA Tarayıcı</div>

  <div class="modal-backdrop" id="modal">
    <div class="modal">
      <h2>Ana menüye kısayol ekle</h2>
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

  document.getElementById('footerVer').textContent = 'VELA Tarayıcı v' + VERSION + ' · Saf Rust ve WebView2';

  function updateClock() {{
    const now = new Date();
    document.getElementById('clock').textContent = now.toLocaleTimeString('tr-TR', {{ hour: '2-digit', minute: '2-digit' }});
    document.getElementById('date').textContent = now.toLocaleDateString('tr-TR', {{ weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }});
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
      mono.style.background = 'linear-gradient(135deg, ' + (sc.color || '#38BDF8') + ', #1E293B)';
      const letter = (sc.title || '?').trim().charAt(0).toUpperCase() || '?';
      mono.textContent = letter;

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
    addLabel.textContent = 'Kısayol ekle';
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
