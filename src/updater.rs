use semver::Version;
use serde::{Deserialize, Serialize};
use std::fs;
use std::process::Command;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub version: String,
    pub notes: String,
    pub download_url: String,
    pub release_url: String,
    pub current_version: String,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    body: Option<String>,
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

pub fn check_for_updates(repo: &str) -> Result<Option<UpdateInfo>, String> {
    let api_url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let client = reqwest::blocking::Client::builder()
        .user_agent(format!("VELA-Browser/{CURRENT_VERSION}"))
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| format!("İstemci oluşturulamadı: {e}"))?;

    let resp = client
        .get(&api_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|e| format!("Bağlantı hatası: {e}"))?;

    if resp.status().as_u16() == 404 {
        return Ok(None);
    }
    if !resp.status().is_success() {
        return Err(format!("GitHub API yanıtı: {}", resp.status()));
    }

    let release: GithubRelease = resp
        .json()
        .map_err(|e| format!("Sürüm verisi okunamadı: {e}"))?;

    let remote_str = release.tag_name.trim_start_matches(['v', 'V']);
    let remote_ver = Version::parse(remote_str)
        .map_err(|e| format!("Geçersiz sürüm etiketi ({remote_str}): {e}"))?;
    let current_ver = Version::parse(CURRENT_VERSION)
        .map_err(|e| format!("Geçersiz mevcut sürüm ({CURRENT_VERSION}): {e}"))?;

    if remote_ver <= current_ver {
        return Ok(None);
    }

    let exe_asset = release
        .assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"));

    let download_url = match exe_asset {
        Some(a) => a.browser_download_url.clone(),
        None => return Ok(None),
    };

    Ok(Some(UpdateInfo {
        version: release.tag_name,
        notes: release
            .body
            .unwrap_or_else(|| "Yeni performans ve güvenlik iyileştirmeleri.".to_string()),
        download_url,
        release_url: release.html_url,
        current_version: format!("v{CURRENT_VERSION}"),
    }))
}

pub fn download_and_install(download_url: &str) -> Result<(), String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(format!("VELA-Browser/{CURRENT_VERSION}"))
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("İndirme istemcisi hatası: {e}"))?;

    let bytes = client
        .get(download_url)
        .send()
        .map_err(|e| format!("Güncelleme indirilemedi: {e}"))?
        .error_for_status()
        .map_err(|e| format!("İndirme başarısız: {e}"))?
        .bytes()
        .map_err(|e| format!("Veri okunamadı: {e}"))?;

    if bytes.len() < 100_000 {
        return Err("İndirilen güncelleme dosyası geçersiz veya eksik.".to_string());
    }

    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Çalışan dosya yolu bulunamadı: {e}"))?;
    let temp_dir = std::env::temp_dir();
    let new_exe = temp_dir.join("VELA_update.exe");
    let helper_ps1 = temp_dir.join("vela_apply_update.ps1");

    fs::write(&new_exe, &bytes)
        .map_err(|e| format!("Güncelleme dosyası kaydedilemedi: {e}"))?;

    let pid = std::process::id();
    let target_str = current_exe.to_string_lossy().replace('\'', "''");
    let source_str = new_exe.to_string_lossy().replace('\'', "''");

    let script = format!(
        r#"
$ErrorActionPreference = 'SilentlyContinue'
$pidToWait = {pid}
for ($i = 0; $i -lt 40; $i++) {{
    if (-not (Get-Process -Id $pidToWait -ErrorAction SilentlyContinue)) {{ break }}
    Start-Sleep -Milliseconds 250
}}
Start-Sleep -Milliseconds 300
Copy-Item -LiteralPath '{source_str}' -Destination '{target_str}' -Force
Remove-Item -LiteralPath '{source_str}' -Force
Start-Process -FilePath '{target_str}'
Remove-Item -LiteralPath $MyInvocation.MyCommand.Path -Force
"#
    );

    fs::write(&helper_ps1, script)
        .map_err(|e| format!("Güncelleyici betiği yazılamadı: {e}"))?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-File",
                &helper_ps1.to_string_lossy(),
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Güncelleyici başlatılamadı: {e}"))?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = helper_ps1;
        return Err("Otomatik değiştirme yalnızca Windows'ta desteklenir.".to_string());
    }

    Ok(())
}
