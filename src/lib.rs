use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

pub const CACHE_TTL_SECS: u64 = 3600;
const GITHUB_API_BASE: &str = "https://api.github.com/repos/fauzan1125/Zover_Overlay_Zone";
const OFFICIAL_DOWNLOAD_PREFIX: &str =
    "https://github.com/fauzan1125/Zover_Overlay_Zone/releases/download/";

static VERSION_CACHE: OnceLock<Mutex<Option<VersionResponse>>> = OnceLock::new();
static DOWNLOADS_CACHE: OnceLock<Mutex<Option<DownloadsResponse>>> = OnceLock::new();
#[cfg(not(target_os = "windows"))]
static HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct VersionResponse {
    pub release_available: bool,
    pub tag_name: Option<String>,
    pub version: Option<String>,
    pub name: Option<String>,
    pub release_url: Option<String>,
    pub installer_name: Option<String>,
    pub installer_url: Option<String>,
    pub installer_size: Option<u64>,
    pub cached: bool,
    pub fetched_at: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct DownloadsResponse {
    pub available: bool,
    pub total_downloads: Option<u64>,
    pub release_count: usize,
    pub cached: bool,
    pub fetched_at: u64,
}

fn current_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::from_secs(0))
        .as_secs()
}

#[cfg(not(target_os = "windows"))]
fn http_client() -> &'static reqwest::Client {
    HTTP_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .user_agent("ZoVer-Landing/3.0")
            .timeout(Duration::from_secs(8))
            .build()
            .expect("build reqwest client")
    })
}

fn github_token() -> Option<String> {
    std::env::var("GITHUB_TOKEN")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[cfg(target_os = "windows")]
async fn fetch_url_text(url: &str, accept: &str) -> Option<String> {
    let mut args: Vec<String> = vec![
        "-s".into(),
        "-f".into(),
        "-L".into(),
        "--max-time".into(),
        "8".into(),
        "-H".into(),
        format!("Accept: {}", accept),
        "-H".into(),
        "User-Agent: ZoVer-Landing/3.0".into(),
    ];
    if url.starts_with("https://api.github.com/") {
        if let Some(tok) = github_token() {
            args.push("-H".into());
            args.push(format!("Authorization: Bearer {}", tok));
        }
    }
    args.push(url.to_string());

    let mut cmd = tokio::process::Command::new("curl.exe");
    cmd.args(&args);
    cmd.stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    cmd.creation_flags(CREATE_NO_WINDOW);

    match cmd.output().await {
        Ok(out) if out.status.success() && !out.stdout.is_empty() => {
            Some(String::from_utf8_lossy(&out.stdout).into_owned())
        }
        _ => None,
    }
}

#[cfg(target_os = "windows")]
async fn fetch_json_text(url: &str) -> Option<String> {
    fetch_url_text(url, "application/vnd.github+json").await
}

#[cfg(not(target_os = "windows"))]
async fn fetch_json_text(url: &str) -> Option<String> {
    let mut req = http_client()
        .get(url)
        .header("Accept", "application/vnd.github+json");
    if url.starts_with("https://api.github.com/") {
        if let Some(tok) = github_token() {
            req = req.header("Authorization", format!("Bearer {}", tok));
        }
    }
    match req.send().await {
        Ok(resp) if resp.status().is_success() => resp.text().await.ok(),
        _ => None,
    }
}

fn extract_tag_from_release_url(url: &str) -> Option<String> {
    let marker = "/releases/tag/";
    let idx = url.find(marker)?;
    let rest = &url[idx + marker.len()..];
    let raw = rest
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .trim()
        .trim_end_matches('/');
    if raw.is_empty() {
        None
    } else {
        Some(raw.to_string())
    }
}

pub fn parse_expanded_assets_html(tag: &str, html: &str, now: u64) -> Option<VersionResponse> {
    let clean_tag = tag.trim().trim_end_matches('/');
    if clean_tag.is_empty() {
        return None;
    }

    let prefix = "href=\"/fauzan1125/Zover_Overlay_Zone/releases/download/";
    let mut chosen: Option<(String, String)> = None;
    let mut offset = 0;

    while let Some(rel_idx) = html[offset..].find(prefix) {
        let path_start = offset + rel_idx + "href=\"".len();
        let Some(end_rel) = html[path_start..].find('"') else {
            break;
        };
        let href = &html[path_start..path_start + end_rel];
        offset = path_start + end_rel + 1;

        let Some(file_name) = href.rsplit('/').next().filter(|s| !s.is_empty()) else {
            continue;
        };
        let lower_name = file_name.to_ascii_lowercase();
        let full_url = format!("https://github.com{}", href);

        if lower_name.ends_with(".exe") && is_valid_installer_url(&full_url, false) {
            if lower_name.starts_with("zover_installer_") {
                chosen = Some((file_name.to_string(), full_url));
                break;
            }
            if chosen.is_none() {
                chosen = Some((file_name.to_string(), full_url));
            }
        }
    }

    let (installer_name, installer_url) = chosen?;
    let version = clean_tag.trim_start_matches(['v', 'V']).to_string();

    Some(VersionResponse {
        release_available: true,
        tag_name: Some(clean_tag.to_string()),
        version: Some(version),
        name: Some(format!("ZoVer {}", clean_tag)),
        release_url: Some(format!(
            "https://github.com/fauzan1125/Zover_Overlay_Zone/releases/tag/{}",
            clean_tag
        )),
        installer_name: Some(installer_name),
        installer_url: Some(installer_url),
        installer_size: None,
        cached: false,
        fetched_at: now,
    })
}

#[cfg(target_os = "windows")]
async fn fetch_latest_via_web_fallback(now: u64) -> Option<VersionResponse> {
    let mut cmd = tokio::process::Command::new("curl.exe");
    cmd.args([
        "-s",
        "-L",
        "--max-time",
        "8",
        "-A",
        "ZoVer-Landing/3.0",
        "-o",
        "NUL",
        "-w",
        "%{url_effective}",
        "https://github.com/fauzan1125/Zover_Overlay_Zone/releases/latest",
    ]);
    cmd.stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd.output().await.ok()?;
    if !out.status.success() {
        return None;
    }
    let effective_url = String::from_utf8_lossy(&out.stdout);
    let tag = extract_tag_from_release_url(effective_url.trim())?;
    let assets_url = format!(
        "https://github.com/fauzan1125/Zover_Overlay_Zone/releases/expanded_assets/{}",
        tag
    );
    let html = fetch_url_text(&assets_url, "text/html").await?;
    parse_expanded_assets_html(&tag, &html, now)
}

#[cfg(not(target_os = "windows"))]
async fn fetch_latest_via_web_fallback(now: u64) -> Option<VersionResponse> {
    let resp = http_client()
        .get("https://github.com/fauzan1125/Zover_Overlay_Zone/releases/latest")
        .header("Accept", "text/html")
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let tag = extract_tag_from_release_url(resp.url().as_str())?;
    let assets_url = format!(
        "https://github.com/fauzan1125/Zover_Overlay_Zone/releases/expanded_assets/{}",
        tag
    );
    let html_resp = http_client()
        .get(&assets_url)
        .header("Accept", "text/html")
        .send()
        .await
        .ok()?;
    if !html_resp.status().is_success() {
        return None;
    }
    let html = html_resp.text().await.ok()?;
    parse_expanded_assets_html(&tag, &html, now)
}

fn resolve_endpoints() -> (String, String, bool) {
    if let Ok(raw) = std::env::var("ZOVER_LANDING_GITHUB_BASE") {
        let base = raw.trim().trim_end_matches('/');
        if base.starts_with("http://127.0.0.1") || base.starts_with("http://localhost") {
            return (
                format!("{}/releases/latest", base),
                format!("{}/releases?per_page=100", base),
                true,
            );
        }
    }
    (
        format!("{}/releases/latest", GITHUB_API_BASE),
        format!("{}/releases?per_page=100", GITHUB_API_BASE),
        false,
    )
}

fn is_valid_installer_url(url: &str, allow_local_test: bool) -> bool {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("..") || !lower.ends_with(".exe") {
        return false;
    }
    if allow_local_test
        && (trimmed.starts_with("http://127.0.0.1") || trimmed.starts_with("http://localhost"))
    {
        return true;
    }
    trimmed.starts_with(OFFICIAL_DOWNLOAD_PREFIX)
}

pub fn parse_latest_release(
    body: &str,
    now: u64,
    allow_local_test: bool,
) -> Result<VersionResponse, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("Invalid JSON: {}", e))?;

    let tag_name = v
        .get("tag_name")
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from);

    let version = tag_name
        .as_deref()
        .map(|s| s.trim_start_matches(['v', 'V']).to_string());

    let name = v
        .get("name")
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from);

    let release_url = v
        .get("html_url")
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from);

    let mut chosen: Option<(String, String, Option<u64>)> = None;
    if let Some(assets) = v.get("assets").and_then(|x| x.as_array()) {
        for asset in assets {
            let asset_name = asset
                .get("name")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim();
            let dl_url = asset
                .get("browser_download_url")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim();
            let size = asset.get("size").and_then(|x| x.as_u64());
            let lower_name = asset_name.to_ascii_lowercase();

            if lower_name.ends_with(".exe") && is_valid_installer_url(dl_url, allow_local_test) {
                if lower_name.starts_with("zover_installer_") {
                    chosen = Some((asset_name.to_string(), dl_url.to_string(), size));
                    break;
                }
                if chosen.is_none() {
                    chosen = Some((asset_name.to_string(), dl_url.to_string(), size));
                }
            }
        }
    }

    let (installer_name, installer_url, installer_size, release_available) = match chosen {
        Some((iname, iurl, isize)) => (Some(iname), Some(iurl), isize, true),
        None => (None, None, None, false),
    };

    Ok(VersionResponse {
        release_available,
        tag_name,
        version,
        name,
        release_url,
        installer_name,
        installer_url,
        installer_size,
        cached: false,
        fetched_at: now,
    })
}

pub fn parse_total_downloads(body: &str, now: u64) -> Result<DownloadsResponse, String> {
    let releases: Vec<Value> =
        serde_json::from_str(body).map_err(|e| format!("Invalid JSON: {}", e))?;

    if releases.is_empty() {
        return Ok(DownloadsResponse {
            available: false,
            total_downloads: None,
            release_count: 0,
            cached: false,
            fetched_at: now,
        });
    }

    let mut total: u64 = 0;
    for release in &releases {
        if let Some(assets) = release.get("assets").and_then(|x| x.as_array()) {
            for asset in assets {
                if let Some(count) = asset.get("download_count").and_then(|x| x.as_u64()) {
                    total = total.saturating_add(count);
                }
            }
        }
    }

    Ok(DownloadsResponse {
        available: true,
        total_downloads: Some(total),
        release_count: releases.len(),
        cached: false,
        fetched_at: now,
    })
}

fn unavailable_version(now: u64) -> VersionResponse {
    VersionResponse {
        release_available: false,
        tag_name: None,
        version: None,
        name: None,
        release_url: None,
        installer_name: None,
        installer_url: None,
        installer_size: None,
        cached: false,
        fetched_at: now,
    }
}

fn unavailable_downloads(now: u64) -> DownloadsResponse {
    DownloadsResponse {
        available: false,
        total_downloads: None,
        release_count: 0,
        cached: false,
        fetched_at: now,
    }
}

pub async fn get_latest_version() -> VersionResponse {
    let cache = VERSION_CACHE.get_or_init(|| Mutex::new(None));
    let now = current_epoch_secs();

    let stale_backup = {
        let guard = cache.lock().await;
        if let Some(cached) = guard.as_ref() {
            if now.saturating_sub(cached.fetched_at) < CACHE_TTL_SECS {
                let mut res = cached.clone();
                res.cached = true;
                return res;
            }
            Some(cached.clone())
        } else {
            None
        }
    };

    let (latest_url, _, allow_local_test) = resolve_endpoints();
    let mut fetched = fetch_json_text(&latest_url)
        .await
        .and_then(|body| parse_latest_release(&body, now, allow_local_test).ok());

    if fetched.is_none() && !allow_local_test {
        fetched = fetch_latest_via_web_fallback(now).await;
    }

    match fetched {
        Some(fresh) => {
            let mut guard = cache.lock().await;
            *guard = Some(fresh.clone());
            fresh
        }
        None => {
            if let Some(mut stale) = stale_backup {
                stale.cached = true;
                stale
            } else {
                unavailable_version(now)
            }
        }
    }
}

pub async fn get_total_downloads() -> DownloadsResponse {
    let cache = DOWNLOADS_CACHE.get_or_init(|| Mutex::new(None));
    let now = current_epoch_secs();

    let stale_backup = {
        let guard = cache.lock().await;
        if let Some(cached) = guard.as_ref() {
            if now.saturating_sub(cached.fetched_at) < CACHE_TTL_SECS {
                let mut res = cached.clone();
                res.cached = true;
                return res;
            }
            Some(cached.clone())
        } else {
            None
        }
    };

    let (_, releases_url, _) = resolve_endpoints();
    let fetched = fetch_json_text(&releases_url)
        .await
        .and_then(|body| parse_total_downloads(&body, now).ok());

    match fetched {
        Some(fresh) => {
            let mut guard = cache.lock().await;
            *guard = Some(fresh.clone());
            fresh
        }
        None => {
            if let Some(mut stale) = stale_backup {
                stale.cached = true;
                stale
            } else {
                unavailable_downloads(now)
            }
        }
    }
}

pub async fn resolve_download_redirect() -> Option<String> {
    let info = get_latest_version().await;
    if info.release_available {
        info.installer_url
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_latest_release_picks_exe_and_ignores_zip() {
        let payload = r#"{
            "tag_name": "v3.0.0",
            "name": "ZoVer v3.0.0",
            "html_url": "https://github.com/fauzan1125/Zover_Overlay_Zone/releases/tag/v3.0.0",
            "assets": [
                {
                    "name": "ZoVer_Portable_v3.0.0.zip",
                    "browser_download_url": "https://github.com/fauzan1125/Zover_Overlay_Zone/releases/download/v3.0.0/ZoVer_Portable_v3.0.0.zip",
                    "size": 19000000
                },
                {
                    "name": "ZoVer_Installer_v3.0.0.exe",
                    "browser_download_url": "https://github.com/fauzan1125/Zover_Overlay_Zone/releases/download/v3.0.0/ZoVer_Installer_v3.0.0.exe",
                    "size": 50209636
                }
            ]
        }"#;

        let res = parse_latest_release(payload, 1700000000, false).unwrap();
        assert!(res.release_available);
        assert_eq!(res.version.as_deref(), Some("3.0.0"));
        assert_eq!(res.installer_name.as_deref(), Some("ZoVer_Installer_v3.0.0.exe"));
        assert_eq!(res.installer_size, Some(50209636));
    }

    #[test]
    fn parse_latest_release_without_exe_marks_unavailable() {
        let payload = r#"{
            "tag_name": "v3.0.0",
            "name": "ZoVer v3.0.0",
            "assets": [
                {
                    "name": "ZoVer_Portable_v3.0.0.zip",
                    "browser_download_url": "https://github.com/fauzan1125/Zover_Overlay_Zone/releases/download/v3.0.0/ZoVer_Portable_v3.0.0.zip",
                    "size": 19000000
                }
            ]
        }"#;

        let res = parse_latest_release(payload, 1700000000, false).unwrap();
        assert!(!res.release_available);
        assert!(res.installer_url.is_none());
    }

    #[test]
    fn parse_total_downloads_sums_all_releases_and_assets() {
        let payload = r#"[
            {
                "tag_name": "v3.0.1",
                "assets": [
                    { "name": "ZoVer_Installer_v3.0.1.exe", "download_count": 42 },
                    { "name": "checksums.txt", "download_count": 5 }
                ]
            },
            {
                "tag_name": "v3.0.0",
                "assets": [
                    { "name": "ZoVer_Installer_v3.0.0.exe", "download_count": 100 }
                ]
            }
        ]"#;

        let res = parse_total_downloads(payload, 1700000000).unwrap();
        assert!(res.available);
        assert_eq!(res.total_downloads, Some(147));
        assert_eq!(res.release_count, 2);
    }

    #[test]
    fn parse_total_downloads_empty_list_hides_count() {
        let res = parse_total_downloads("[]", 1700000000).unwrap();
        assert!(!res.available);
        assert_eq!(res.total_downloads, None);
        assert_eq!(res.release_count, 0);
    }

    #[test]
    fn parse_expanded_assets_html_finds_exe_fallback() {
        let html = r#"
        <ul>
          <li><a href="/fauzan1125/Zover_Overlay_Zone/releases/download/v3.0.0/ZoVer_Installer_v3.0.0.exe" rel="nofollow"><span>ZoVer_Installer_v3.0.0.exe</span></a></li>
          <li><a href="/fauzan1125/Zover_Overlay_Zone/archive/refs/tags/v3.0.0.zip">Source code</a></li>
        </ul>
        "#;

        let res = parse_expanded_assets_html("v3.0.0", html, 1700000000).unwrap();
        assert!(res.release_available);
        assert_eq!(res.tag_name.as_deref(), Some("v3.0.0"));
        assert_eq!(res.version.as_deref(), Some("3.0.0"));
        assert_eq!(res.installer_name.as_deref(), Some("ZoVer_Installer_v3.0.0.exe"));
        assert_eq!(
            res.installer_url.as_deref(),
            Some("https://github.com/fauzan1125/Zover_Overlay_Zone/releases/download/v3.0.0/ZoVer_Installer_v3.0.0.exe")
        );
    }
}
