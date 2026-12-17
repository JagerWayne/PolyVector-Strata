use std::process::Command;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_URL: &str = "https://github.com/JagerWayne/PolyVector-Strata/releases";
const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/JagerWayne/PolyVector-Strata/releases/latest";
const CURL_TIMEOUT_SECS: &str = "10";
const USER_AGENT: &str = "PolyVector-Strata-Update-Check";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub url: String,
    pub notes: String,
}

pub fn check_latest() -> Result<UpdateInfo, String> {
    let body = http_get(LATEST_RELEASE_API)?;
    parse_release(&body)
}

#[cfg(target_os = "windows")]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(target_os = "windows"))]
fn hide_console(_cmd: &mut Command) {}

fn http_get(url: &str) -> Result<String, String> {
    let mut curl = Command::new("curl");
    curl.args([
        "-fsSL",
        "--max-time",
        CURL_TIMEOUT_SECS,
        "-H",
        &format!("User-Agent: {USER_AGENT}"),
        "-H",
        "Accept: application/vnd.github+json",
        url,
    ]);
    hide_console(&mut curl);
    match curl.output() {
        Ok(out) if out.status.success() => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
            if err.contains("404") {
                Err("No releases have been published yet.".to_owned())
            } else if err.is_empty() {
                Err(format!("GitHub returned {}.", out.status))
            } else {
                Err(err)
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => http_get_fallback(url),
        Err(e) => Err(format!("Could not run curl: {e}")),
    }
}

#[cfg(target_os = "windows")]
fn http_get_fallback(url: &str) -> Result<String, String> {
    let script = format!(
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8; (Invoke-WebRequest -UseBasicParsing -Uri '{url}' -Headers @{{'User-Agent'='{USER_AGENT}';'Accept'='application/vnd.github+json'}} -TimeoutSec {CURL_TIMEOUT_SECS}).Content"
    );
    let mut ps = Command::new("powershell");
    ps.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
    hide_console(&mut ps);
    let out = ps.output().map_err(|e| format!("Could not run PowerShell: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
    }
}

#[cfg(not(target_os = "windows"))]
fn http_get_fallback(_url: &str) -> Result<String, String> {
    Err("curl is not installed, so updates cannot be checked.".to_owned())
}

fn parse_release(body: &str) -> Result<UpdateInfo, String> {
    if body.contains("\"message\":\"Not Found\"") || body.contains("\"message\": \"Not Found\"") {
        return Err("No releases have been published yet.".to_owned());
    }
    let tag = json_string(body, "tag_name")
        .ok_or_else(|| "GitHub returned an unexpected response.".to_owned())?;
    let url = json_string(body, "html_url").unwrap_or_else(|| RELEASES_URL.to_owned());
    let notes = json_string(body, "body").unwrap_or_default();
    let version = tag.trim_start_matches(['v', 'V']).to_owned();
    if version.is_empty() {
        return Err("The latest release has no version tag.".to_owned());
    }
    Ok(UpdateInfo {
        version,
        url,
        notes: notes.trim().to_owned(),
    })
}

fn json_string(src: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = src.find(&needle)? + needle.len();
    let rest = src[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let code = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let a = version_parts(latest);
    let b = version_parts(current);
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

fn version_parts(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()
        .unwrap_or("")
        .split('.')
        .map(|p| p.trim().parse::<u64>().unwrap_or(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("1.0.1", "1.0.0"));
        assert!(is_newer("v2.0", "1.9.9"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("0.9.9", "1.0.0"));
    }

    #[test]
    fn parses_release_json() {
        let body = r#"{"url":"x","tag_name":"v1.2.0","html_url":"https://github.com/JagerWayne/PolyVector-Strata/releases/tag/v1.2.0","body":"Fixes\nStuff"}"#;
        let info = parse_release(body).unwrap();
        assert_eq!(info.version, "1.2.0");
        assert_eq!(info.notes, "Fixes\nStuff");
        assert!(info.url.ends_with("v1.2.0"));
    }

    #[test]
    fn missing_release_is_reported() {
        assert!(parse_release(r#"{"message":"Not Found"}"#).is_err());
    }
}
