use anyhow::{Context, Result};
use std::io::Read;

const RELEASE_URL: &str = "https://api.github.com/repos/maestroi/TextBop/releases/latest";
const ASSET_NAME: &str = "textbop-linux-x86_64.tar.gz";

fn pick_asset(release: &serde_json::Value) -> Result<&str> {
    let assets = release
        .get("assets")
        .and_then(|a| a.as_array())
        .context("release has no assets array")?;
    for a in assets {
        if a.get("name").and_then(|n| n.as_str()) == Some(ASSET_NAME) {
            return a
                .get("browser_download_url")
                .and_then(|u| u.as_str())
                .context("asset missing browser_download_url");
        }
    }
    Err(anyhow::anyhow!("asset {ASSET_NAME} not found in release"))
}

fn extract_binary(tarball: &[u8]) -> Result<Vec<u8>> {
    let decoder = flate2::read::GzDecoder::new(tarball);
    let mut archive = tar::Archive::new(decoder);
    for entry in archive.entries().context("failed to read tar entries")? {
        let mut entry = entry?;
        let path = entry.path()?.to_string_lossy().into_owned();
        if path.ends_with("textbop") && entry.header().entry_type().is_file() {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)?;
            return Ok(buf);
        }
    }
    Err(anyhow::anyhow!("textbop binary not found in archive"))
}

fn replace_executable(new_bytes: &[u8]) -> Result<()> {
    let exe = std::env::current_exe().context("failed to locate current executable")?;
    let bak = exe.with_extension("bak");
    let tmp = exe.with_extension("new");
    std::fs::write(&tmp, new_bytes).context("failed to write temp binary")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))?;
    }
    std::fs::rename(&exe, &bak).context("failed to back up current executable")?;
    if let Err(e) = std::fs::rename(&tmp, &exe) {
        let _ = std::fs::rename(&bak, &exe);
        return Err(e).context("failed to install new executable (rolled back)");
    }
    let _ = std::fs::remove_file(&bak);
    Ok(())
}

pub fn run() -> Result<()> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("textbop-cli")
        .build()?;
    let release: serde_json::Value = client.get(RELEASE_URL).send()?.error_for_status()?.json()?;
    let url = pick_asset(&release)?.to_string();
    let tag = release
        .get("tag_name")
        .and_then(|t| t.as_str())
        .unwrap_or("unknown");
    println!("downloading {ASSET_NAME} ({tag})");
    let bytes = client.get(&url).send()?.error_for_status()?.bytes()?;
    let binary = extract_binary(&bytes)?;
    replace_executable(&binary)?;
    println!("updated to {tag}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_linux_x86_64_asset() {
        let release = serde_json::json!({
            "tag_name": "v1.2.3",
            "assets": [
                {"name": "textbop-darwin-arm64.tar.gz", "browser_download_url": "https://x/darwin"},
                {"name": "textbop-linux-x86_64.tar.gz", "browser_download_url": "https://x/linux"}
            ]
        });
        assert_eq!(pick_asset(&release).unwrap(), "https://x/linux");
    }

    #[test]
    fn errors_when_asset_missing() {
        let release =
            serde_json::json!({"assets": [{"name": "other.tar.gz", "browser_download_url": "u"}]});
        assert!(pick_asset(&release).is_err());
    }
}
