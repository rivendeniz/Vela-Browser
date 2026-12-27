use crate::storage;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use url::Url;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const YTDLP_WIN_URL: &str =
    "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";

const BROWSER_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

pub fn is_video_site(url: &str) -> bool {
    let Ok(parsed) = Url::parse(url) else {
        return false;
    };
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let h = host.to_lowercase();
    h == "youtube.com"
        || h.ends_with(".youtube.com")
        || h == "youtu.be"
        || h == "twitch.tv"
        || h.ends_with(".twitch.tv")
        || h == "kick.com"
        || h.ends_with(".kick.com")
        || h == "vimeo.com"
        || h.ends_with(".vimeo.com")
        || h == "dailymotion.com"
        || h.ends_with(".dailymotion.com")
        || h == "x.com"
        || h == "twitter.com"
        || h == "instagram.com"
        || h.ends_with(".instagram.com")
        || h == "tiktok.com"
        || h.ends_with(".tiktok.com")
}

pub fn sanitize_filename(raw: &str, fallback: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for c in raw.chars() {
        let invalid = matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            || c.is_control();
        if invalid {
            out.push('_');
        } else {
            out.push(c);
        }
    }
    let trimmed = out
        .trim()
        .trim_matches(|c: char| c == '.' || c == '_' || c.is_whitespace());
    let limited: String = trimmed.chars().take(72).collect();
    if limited.is_empty() {
        fallback.to_string()
    } else {
        limited
    }
}

fn unique_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let candidate = dir.join(format!("{stem}.{ext}"));
    if !candidate.exists() {
        return candidate;
    }
    for i in 2..1000 {
        let p = dir.join(format!("{stem}_{i}.{ext}"));
        if !p.exists() {
            return p;
        }
    }
    dir.join(format!("{stem}_yeni.{ext}"))
}

fn inject_base_href(html: &str, base_url: &str) -> String {
    if html.to_lowercase().contains("<base ") {
        return html.to_string();
    }
    let safe_url = base_url
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let tag = format!("<base href=\"{safe_url}\">");
    let lower = html.to_lowercase();
    if let Some(pos) = lower.find("<head") {
        if let Some(rel_end) = html[pos..].find('>') {
            let insert_at = pos + rel_end + 1;
            let mut out = String::with_capacity(html.len() + tag.len() + 2);
            out.push_str(&html[..insert_at]);
            out.push_str(&tag);
            out.push_str(&html[insert_at..]);
            return out;
        }
    }
    format!("{tag}\n{html}")
}

pub fn save_webpage(url: &str, title: &str) -> Result<(String, PathBuf), String> {
    let parsed = Url::parse(url).map_err(|_| "Geçersiz web adresi.".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Yalnızca HTTP/HTTPS sayfaları indirilebilir.".to_string());
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent(BROWSER_UA)
        .build()
        .map_err(|e| format!("İstemci hatası: {e}"))?;

    let resp = client
        .get(url)
        .send()
        .map_err(|e| format!("Sayfa indirilemedi: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Sunucu hatası: HTTP {}", resp.status()));
    }

    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_lowercase();

    let dir = storage::downloads_dir();
    let _ = fs::create_dir_all(&dir);

    let host_fallback = parsed.host_str().unwrap_or("sayfa");
    let stem = sanitize_filename(
        if title.trim().is_empty() || title == "Yeni Sekme" {
            host_fallback
        } else {
            title
        },
        host_fallback,
    );

    if content_type.contains("text/html") || content_type.contains("application/xhtml") || content_type.is_empty() {
        let body = resp
            .text()
            .map_err(|e| format!("Sayfa okunamadı: {e}"))?;
        let final_html = inject_base_href(&body, url);
        let dest = unique_path(&dir, &stem, "html");
        let mut f = fs::File::create(&dest).map_err(|e| format!("Dosya yazılamadı: {e}"))?;
        f.write_all(final_html.as_bytes())
            .map_err(|e| format!("Kayıt hatası: {e}"))?;
        let fname = dest
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{stem}.html"));
        Ok((fname, dest))
    } else {
        let ext = if content_type.contains("pdf") {
            "pdf"
        } else if content_type.contains("json") {
            "json"
        } else if content_type.contains("png") {
            "png"
        } else if content_type.contains("jpeg") || content_type.contains("jpg") {
            "jpg"
        } else {
            "bin"
        };
        let bytes = resp
            .bytes()
            .map_err(|e| format!("İçerik okunamadı: {e}"))?;
        let dest = unique_path(&dir, &stem, ext);
        fs::write(&dest, &bytes).map_err(|e| format!("Dosya yazılamadı: {e}"))?;
        let fname = dest
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{stem}.{ext}"));
        Ok((fname, dest))
    }
}

fn tools_dir() -> PathBuf {
    let dir = crate::accounts::base().join("tools");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn command_works(bin: &str, arg: &str) -> bool {
    let mut cmd = Command::new(bin);
    cmd.arg(arg);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.output().map(|o| o.status.success()).unwrap_or(false)
}

fn ensure_ytdlp(on_status: impl Fn(&str)) -> Result<PathBuf, String> {
    if command_works("yt-dlp", "--version") {
        return Ok(PathBuf::from("yt-dlp"));
    }

    let local_bin = if cfg!(target_os = "windows") {
        tools_dir().join("yt-dlp.exe")
    } else {
        tools_dir().join("yt-dlp")
    };

    if local_bin.exists() {
        return Ok(local_bin);
    }

    #[cfg(target_os = "windows")]
    {
        on_status("Video indirme aracı (yt-dlp) ilk kez indiriliyor...");
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(120))
            .user_agent("VELA-Browser/2.0")
            .build()
            .map_err(|e| format!("İstemci hatası: {e}"))?;

        let resp = client
            .get(YTDLP_WIN_URL)
            .send()
            .map_err(|e| format!("yt-dlp indirilemedi: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("yt-dlp indirilemedi: HTTP {}", resp.status()));
        }

        let bytes = resp
            .bytes()
            .map_err(|e| format!("yt-dlp okunamadı: {e}"))?;

        let tmp = local_bin.with_extension("exe.part");
        fs::write(&tmp, &bytes).map_err(|e| format!("yt-dlp yazılamadı: {e}"))?;
        fs::rename(&tmp, &local_bin).map_err(|e| format!("yt-dlp kurulamadı: {e}"))?;
        Ok(local_bin)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = on_status;
        Err("yt-dlp bulunamadı. Lütfen sisteminize yt-dlp kurun.".to_string())
    }
}

/// ffmpeg (yüksek kalite birleştirme) ve deno (YouTube için) eksikse bir kez indirir.
#[cfg(target_os = "windows")]
fn ensure_zip_tool(exe: &str, url: &str, on_status: &impl Fn(&str)) -> Result<(), String> {
    let dir = tools_dir();
    if dir.join(exe).exists() {
        return Ok(());
    }
    on_status(&format!("{exe} ilk kez indiriliyor, biraz sürebilir..."));
    let zip = dir.join(format!("{exe}.zip"));
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(900))
        .user_agent(BROWSER_UA)
        .build()
        .map_err(|e| e.to_string())?;
    let bytes = client
        .get(url)
        .send()
        .and_then(|r| r.error_for_status())
        .and_then(|r| r.bytes())
        .map_err(|e| format!("{exe} indirilemedi: {e}"))?;
    fs::write(&zip, &bytes).map_err(|e| e.to_string())?;
    // Windows 10+ ile gelen tar zip açabilir. ffmpeg arşivinde dosya bin/ altındadır.
    let strip = if exe == "ffmpeg.exe" { "2" } else { "0" };
    let mut tar = Command::new("tar");
    tar.creation_flags(CREATE_NO_WINDOW);
    tar.arg("-xf").arg(&zip).arg("-C").arg(&dir).args(["--strip-components", strip]);
    let ok = tar.status().map(|s| s.success()).unwrap_or(false);
    let _ = fs::remove_file(&zip);
    if ok && dir.join(exe).exists() {
        Ok(())
    } else {
        Err(format!("{exe} arşivden çıkarılamadı."))
    }
}

pub fn download_media(
    url: &str,
    audio_only: bool,
    on_status: impl Fn(&str),
) -> Result<(String, PathBuf), String> {
    let parsed = Url::parse(url).map_err(|_| "Geçersiz video adresi.".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Yalnızca HTTP/HTTPS bağlantıları indirilebilir.".to_string());
    }

    let ytdlp = ensure_ytdlp(&on_status)?;
    #[cfg(target_os = "windows")]
    {
        ensure_zip_tool("ffmpeg.exe", "https://github.com/yt-dlp/FFmpeg-Builds/releases/latest/download/ffmpeg-master-latest-win64-gpl.zip", &on_status)?;
        ensure_zip_tool("deno.exe", "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-pc-windows-msvc.zip", &on_status)?;
        // Site değişikliklerine karşı yt-dlp'yi güncel tut (hata olursa yoksay).
        let mut up = Command::new(&ytdlp);
        up.creation_flags(CREATE_NO_WINDOW);
        let _ = up.arg("-U").output();
    }
    let has_ffmpeg = cfg!(target_os = "windows") || command_works("ffmpeg", "-version");
    let dir = storage::downloads_dir();
    let _ = fs::create_dir_all(&dir);

    let output_tmpl = dir
        .join("%(title).80s [%(id)s].%(ext)s")
        .to_string_lossy()
        .to_string();

    let mut cmd = Command::new(&ytdlp);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    #[cfg(target_os = "windows")]
    cmd.arg("--ffmpeg-location")
        .arg(tools_dir())
        .arg("--js-runtimes")
        .arg(format!("deno:{}", tools_dir().join("deno.exe").display()));

    cmd.args(["--encoding", "utf-8"])
        .arg("--no-playlist")
        .arg("--no-mtime")
        .arg("--print")
        .arg("after_move:filepath")
        .arg("-o")
        .arg(&output_tmpl);

    if audio_only {
        on_status("Ses (MP3/M4A) indiriliyor...");
        if has_ffmpeg {
            cmd.args(["-x", "--audio-format", "mp3", "--audio-quality", "0"]);
        } else {
            cmd.args(["-f", "bestaudio[ext=m4a]/bestaudio"]);
        }
    } else {
        on_status("Video indiriliyor...");
        if has_ffmpeg {
            cmd.args(["-f", "bv*+ba/b", "-S", "res,vcodec:h264,acodec:m4a", "--merge-output-format", "mp4", "--remux-video", "mp4"]);
        } else {
            cmd.args(["-f", "b[ext=mp4]/b"]);
        }
    }

    cmd.arg(url);

    let output = cmd
        .output()
        .map_err(|e| format!("yt-dlp başlatılamadı: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let first_err = stderr
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("Video indirilemedi.");
        return Err(first_err.chars().take(160).collect());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let last_line = stdout
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .map(|l| l.trim().to_string());

    let path = last_line
        .map(PathBuf::from)
        .unwrap_or_else(|| dir.clone());
    let filename = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "video".to_string());

    Ok((filename, path))
}
