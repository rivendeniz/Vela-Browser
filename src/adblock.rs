/// VELA v2.0 Yerleşik Reklam, Çerez ve Gizlilik Kalkanı
/// YouTube, Twitch, Kick, genel reklam ağları, çerez bildirimleri ve site bazlı istisnalar.

pub fn build_init_script(
    enabled: bool,
    youtube_enabled: bool,
    twitch_enabled: bool,
    kick_enabled: bool,
    block_cookies: bool,
    anti_fingerprint: bool,
    allowlist: &[String],
) -> String {
    if !enabled && !block_cookies && !anti_fingerprint {
        return String::new();
    }

    let ad_on = if enabled { "true" } else { "false" };
    let yt = if youtube_enabled { "true" } else { "false" };
    let tw = if twitch_enabled { "true" } else { "false" };
    let kk = if kick_enabled { "true" } else { "false" };
    let ck = if block_cookies { "true" } else { "false" };
    let af = if anti_fingerprint { "true" } else { "false" };
    let allow_json = serde_json::to_string(allowlist).unwrap_or_else(|_| "[]".to_string());

    format!(
        r#"
(function() {{
  'use strict';
  if (window.__VELA_SHIELD_ACTIVE__) return;
  window.__VELA_SHIELD_ACTIVE__ = true;

  const CFG = {{
    ad: {ad_on},
    yt: {yt},
    tw: {tw},
    kk: {kk},
    ck: {ck},
    af: {af},
    allowlist: {allow_json},
  }};

  const HOST = (location.hostname || '').toLowerCase();

  // Site bazlı istisna kontrolü
  if (HOST && Array.isArray(CFG.allowlist)) {{
    for (const item of CFG.allowlist) {{
      const entry = String(item || '').toLowerCase().trim();
      if (entry && (HOST === entry || HOST.endsWith('.' + entry))) {{
        return;
      }}
    }}
  }}

  // Gizlilik / Do Not Track koruması
  if (CFG.af) {{
    try {{
      Object.defineProperty(navigator, 'doNotTrack', {{ get: () => '1', configurable: true }});
      Object.defineProperty(window, 'doNotTrack', {{ get: () => '1', configurable: true }});
      Object.defineProperty(navigator, 'globalPrivacyControl', {{ get: () => true, configurable: true }});
    }} catch (_) {{}}
  }}

  function injectCSS(css) {{
    const apply = () => {{
      if (!document.head && !document.documentElement) return;
      const style = document.createElement('style');
      style.setAttribute('data-vela-shield', '1');
      style.textContent = css;
      (document.head || document.documentElement).appendChild(style);
    }};
    if (document.head || document.documentElement) apply();
    else document.addEventListener('DOMContentLoaded', apply, {{ once: true }});
  }}

  // Çerez bildirimi otomatik gizleme
  if (CFG.ck) {{
    injectCSS(`
      #onetrust-banner-sdk,
      #onetrust-consent-sdk,
      #CybotCookiebotDialog,
      #CybotCookiebotDialogBodyUnderlay,
      .qc-cmp2-container,
      .fc-consent-root,
      .cc-window,
      .cookie-banner,
      .cookie-consent,
      .cookie-notice,
      [id*="cookie-banner" i],
      [id*="cookie-consent" i],
      [class*="cookie-banner" i],
      [class*="cookie-consent" i],
      [aria-label*="cookie consent" i] {{
        display: none !important;
        visibility: hidden !important;
        opacity: 0 !important;
        pointer-events: none !important;
      }}
    `);
  }}

  if (!CFG.ad) return;

  const IS_YT = HOST.includes('youtube') || HOST.endsWith('youtu.be');
  const IS_TW = HOST.includes('twitch');
  const IS_KK = HOST.includes('kick');

  let pendingCount = 0;
  let flushTimer = null;

  function reportBlocked(n) {{
    pendingCount += (n || 1);
    if (flushTimer) return;
    flushTimer = setTimeout(() => {{
      const batch = pendingCount;
      pendingCount = 0;
      flushTimer = null;
      if (batch > 0 && window.ipc && typeof window.ipc.postMessage === 'function') {{
        try {{
          window.ipc.postMessage(JSON.stringify({{ type: 'ad_blocked', count: batch }}));
        }} catch (_) {{}}
      }}
    }}, 350);
  }}

  const AD_KEYWORDS = [
    '/pagead/',
    '/api/stats/ads',
    '/ptracking',
    '/get_midroll_info',
    '/api/v1/ads',
    'doubleclick',
    'googlesyndication',
    'googleadservices',
    'adservice.google',
    'imasdk',
    'amazon-adsystem',
    'video-edge-ads',
    'adserver',
    'taboola',
    'outbrain',
    'criteo',
    'scorecardresearch',
    'quantserve',
    'rubiconproject',
    'pubmatic',
    'moatads',
    'adsafeprotected',
    'adnxs',
    'casalemedia',
    'smartadserver',
    'adsrvr',
    'yieldmo',
    'sharethrough',
    'bidswitch',
    'adform',
    'google-analytics',
    'googletagmanager',
  ];

  function isAdUrl(url) {{
    if (!url || typeof url !== 'string') return false;
    const u = url.toLowerCase();
    for (let i = 0; i < AD_KEYWORDS.length; i++) {{
      if (u.includes(AD_KEYWORDS[i])) return true;
    }}
    return false;
  }}

  const origFetch = window.fetch;
  if (typeof origFetch === 'function') {{
    window.fetch = async function(input, init) {{
      const url = typeof input === 'string' ? input : (input && input.url ? input.url : '');

      if (isAdUrl(url)) {{
        reportBlocked(1);
        return new Response('', {{ status: 204, statusText: 'Blocked by VELA' }});
      }}

      if (CFG.tw && IS_TW && url.includes('/gql')) {{
        try {{
          const bodyStr = init && init.body ? String(init.body) : '';
          if (
            bodyStr.includes('RecordAdEvent') ||
            bodyStr.includes('ClientSideAdEventHandling') ||
            bodyStr.includes('VideoAdBannerQuery') ||
            bodyStr.includes('AdProperties')
          ) {{
            reportBlocked(1);
            return new Response(JSON.stringify({{ data: {{}} }}), {{
              status: 200,
              headers: {{ 'Content-Type': 'application/json' }},
            }});
          }}
        }} catch (_) {{}}
      }}

      const response = await origFetch.apply(this, arguments);

      if (CFG.yt && IS_YT && (
        url.includes('/youtubei/v1/player') ||
        url.includes('/youtubei/v1/browse') ||
        url.includes('/youtubei/v1/next') ||
        url.includes('/youtubei/v1/reel/reel_watch_sequence')
      )) {{
        try {{
          const cloned = response.clone();
          const data = await cloned.json();
          if (stripYouTubeAds(data)) {{
            reportBlocked(1);
            return new Response(JSON.stringify(data), {{
              status: response.status,
              statusText: response.statusText,
              headers: response.headers,
            }});
          }}
        }} catch (_) {{}}
      }}

      if (CFG.tw && IS_TW && url.includes('.m3u8')) {{
        try {{
          const cloned = response.clone();
          const text = await cloned.text();
          if (text.includes('stitched-ad') || text.includes('twitch-ad') || text.includes('amazon-adsystem')) {{
            const cleaned = stripTwitchM3u8Ads(text);
            if (cleaned.removed > 0) {{
              reportBlocked(cleaned.removed);
              return new Response(cleaned.text, {{
                status: response.status,
                statusText: response.statusText,
                headers: response.headers,
              }});
            }}
          }}
        }} catch (_) {{}}
      }}

      return response;
    }};
  }}

  const origXhrOpen = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function(method, url) {{
    if (isAdUrl(String(url || ''))) {{
      this.__velaBlocked = true;
      reportBlocked(1);
    }}
    return origXhrOpen.apply(this, arguments);
  }};
  const origXhrSend = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.send = function() {{
    if (this.__velaBlocked) {{
      try {{
        Object.defineProperty(this, 'readyState', {{ value: 4 }});
        Object.defineProperty(this, 'status', {{ value: 204 }});
        Object.defineProperty(this, 'responseText', {{ value: '' }});
      }} catch (_) {{}}
      return;
    }}
    return origXhrSend.apply(this, arguments);
  }};

  function stripYouTubeAds(obj) {{
    if (!obj || typeof obj !== 'object') return false;
    let changed = false;
    const keys = [
      'adPlacements',
      'playerAds',
      'adSlots',
      'adBreakHeartbeatParams',
      'adBreakParams',
      'paidContentOverlay',
    ];
    for (const k of keys) {{
      if (k in obj) {{
        delete obj[k];
        changed = true;
      }}
    }}
    if (obj.playerResponse && typeof obj.playerResponse === 'object') {{
      if (stripYouTubeAds(obj.playerResponse)) changed = true;
    }}
    return changed;
  }}

  if (CFG.yt && IS_YT) {{
    const origJsonParse = JSON.parse;
    JSON.parse = function(text, reviver) {{
      const parsed = origJsonParse.call(this, text, reviver);
      if (parsed && typeof parsed === 'object') {{
        if (stripYouTubeAds(parsed)) {{
          reportBlocked(1);
        }}
      }}
      return parsed;
    }};

    try {{
      let _ytInit = window.ytInitialPlayerResponse;
      Object.defineProperty(window, 'ytInitialPlayerResponse', {{
        configurable: true,
        get() {{ return _ytInit; }},
        set(val) {{
          if (val && typeof val === 'object' && stripYouTubeAds(val)) {{
            reportBlocked(1);
          }}
          _ytInit = val;
        }},
      }});
    }} catch (_) {{}}

    injectCSS(`
      ytd-display-ad-renderer,
      ytd-promoted-sparkles-web-renderer,
      ytd-promoted-sparkles-text-search-renderer,
      ytd-compact-promoted-video-renderer,
      ytd-ad-slot-renderer,
      ytd-in-feed-ad-layout-renderer,
      ytd-banner-promo-renderer,
      ytd-statement-banner-renderer,
      #masthead-ad,
      #player-ads,
      .ytp-ad-module,
      .ytp-ad-overlay-container,
      .ytp-ad-message-container,
      ytd-reel-video-renderer:has(ytd-ad-slot-renderer),
      tp-yt-paper-dialog:has(ytd-enforcement-message-view-model),
      ytd-enforcement-message-view-model {{
        display: none !important;
        visibility: hidden !important;
        height: 0 !important;
        overflow: hidden !important;
      }}
    `);

    let ytLastSkip = 0;
    function tickYouTube() {{
      const player = document.querySelector('#movie_player');
      const video = document.querySelector('video.html5-main-video');

      if (player && (player.classList.contains('ad-showing') || player.classList.contains('ad-interrupting'))) {{
        if (video) {{
          video.muted = true;
          if (isFinite(video.duration) && video.duration > 0) {{
            video.currentTime = video.duration;
          }}
          video.playbackRate = 16;
        }}
        const skipBtn = document.querySelector(
          '.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern, button[id^="skip-button"]'
        );
        if (skipBtn) {{
          try {{ skipBtn.click(); }} catch (_) {{}}
        }}
        const now = Date.now();
        if (now - ytLastSkip > 800) {{
          ytLastSkip = now;
          reportBlocked(1);
        }}
      }} else if (video && video.playbackRate === 16) {{
        video.playbackRate = 1;
        video.muted = false;
      }}

      const enforcement = document.querySelector('ytd-enforcement-message-view-model');
      if (enforcement) {{
        const dialog = enforcement.closest('tp-yt-paper-dialog');
        if (dialog) dialog.remove();
        document.querySelectorAll('tp-yt-iron-overlay-backdrop').forEach(b => b.remove());
        if (video && video.paused) {{
          video.play().catch(() => {{}});
        }}
        reportBlocked(1);
      }}
    }}

    setInterval(tickYouTube, 220);
  }}

  function stripTwitchM3u8Ads(text) {{
    const lines = text.split('\n');
    const out = [];
    let skippingAd = false;
    let removed = 0;
    for (let i = 0; i < lines.length; i++) {{
      const line = lines[i];
      if (
        line.includes('CLASS="twitch-stitched-ad"') ||
        line.includes('twitch-ad') ||
        line.includes('stitched-ad') ||
        line.includes('amazon-adsystem')
      ) {{
        skippingAd = true;
        removed++;
        continue;
      }}
      if (skippingAd) {{
        if (line.startsWith('#EXT-X-DATERANGE') || line.startsWith('#EXT-X-PROGRAM-DATE-TIME') || line.includes('live')) {{
          if (!line.includes('ad')) skippingAd = false;
        }}
        if (line.startsWith('http') || line.startsWith('#EXTINF')) {{
          continue;
        }}
      }}
      out.push(line);
    }}
    return {{ text: out.join('\n'), removed }};
  }}

  if (CFG.tw && IS_TW) {{
    injectCSS(`
      [data-a-target="video-ad-label"],
      [data-a-target="video-ad-countdown"],
      [data-test-selector="ad-banner-default-text"],
      .stream-display-ad__wrapper,
      .stream-display-ad__container,
      .tw-ad-banner,
      .video-player__overlay [class*="ad-"],
      .commercial-break-overlay,
      [aria-label*="Reklam"],
      [aria-label*="Ad in progress"] {{
        display: none !important;
        visibility: hidden !important;
        opacity: 0 !important;
      }}
    `);

    let twMutedByUs = false;
    let twLastCount = 0;
    setInterval(() => {{
      const adLabel = document.querySelector(
        '[data-a-target="video-ad-label"], [data-a-target="video-ad-countdown"], [data-test-selector="ad-banner-default-text"]'
      );
      const video = document.querySelector('video');
      if (adLabel) {{
        if (video && !video.muted) {{
          video.muted = true;
          twMutedByUs = true;
        }}
        if (video && isFinite(video.duration) && video.duration > 0 && video.duration < 95) {{
          try {{ video.currentTime = video.duration; }} catch (_) {{}}
        }}
        const now = Date.now();
        if (now - twLastCount > 2500) {{
          twLastCount = now;
          reportBlocked(1);
        }}
      }} else if (twMutedByUs && video) {{
        video.muted = false;
        twMutedByUs = false;
      }}
    }}, 350);
  }}

  if (CFG.kk && IS_KK) {{
    injectCSS(`
      [class*="ad-banner"],
      [class*="ad-container"],
      [class*="ad-wrapper"],
      [id*="google_ads"],
      [id*="div-gpt-ad"],
      iframe[src*="doubleclick"],
      iframe[src*="googlesyndication"],
      iframe[src*="imasdk"],
      .sponsored-banner,
      [data-ad-slot] {{
        display: none !important;
        visibility: hidden !important;
        height: 0 !important;
      }}
    `);

    let kkLastCount = 0;
    setInterval(() => {{
      const adOverlays = document.querySelectorAll(
        '[class*="video-ad"], [class*="preroll-ad"], [class*="midroll-ad"]'
      );
      adOverlays.forEach(el => {{
        el.remove();
        const now = Date.now();
        if (now - kkLastCount > 1200) {{
          kkLastCount = now;
          reportBlocked(1);
        }}
      }});

      const skipBtn = document.querySelector(
        'button[class*="skip-ad"], button[aria-label*="Skip"], button[aria-label*="Atla"]'
      );
      if (skipBtn) {{
        try {{ skipBtn.click(); reportBlocked(1); }} catch (_) {{}}
      }}
    }}, 350);
  }}

  if (!IS_YT && !IS_TW && !IS_KK) {{
    injectCSS(`
      ins.adsbygoogle,
      iframe[src*="doubleclick"],
      iframe[src*="googlesyndication"],
      iframe[src*="adnxs"],
      iframe[src*="criteo"],
      iframe[src*="taboola"],
      iframe[src*="outbrain"],
      [id^="google_ads_iframe"],
      [id^="div-gpt-ad"],
      .adsbygoogle,
      .taboola-widget,
      .outbrain-widget {{
        display: none !important;
        visibility: hidden !important;
        height: 0 !important;
      }}
    `);
  }}
}})();
"#
    )
}
