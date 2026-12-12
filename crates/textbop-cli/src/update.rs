use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::io::Read;

const RELEASE_URL: &str = "https://api.github.com/repos/maestroi/TextBop/releases/latest";

/// Release tarball name for the current platform.
fn asset_for(os: &str, arch: &str) -> Result<String> {
    match (os, arch) {
        ("linux", "x86_64") => Ok("textbop-linux-x86_64.tar.gz".to_string()),
        ("macos", "aarch64") => Ok("textbop-macos-aarch64.tar.gz".to_string()),
        _ => bail!("no release asset for {os}-{arch}"),
    }
}

fn pick_asset_url(release: &serde_json::Value, name: &str) -> Result<String> {
    let assets = release
        .get("assets")
        .and_then(|a| a.as_array())
        .context("release has no assets array")?;
    for a in assets {
        if a.get("name").and_then(|n| n.as_str()) == Some(name) {
            return a
                .get("browser_download_url")
                .and_then(|u| u.as_str())
                .context("asset missing browser_download_url")
                .map(String::from);
        }
    }
    Err(anyhow::anyhow!("asset {name} not found in release"))
}

/// Verify downloaded bytes against a `sha256sum`-format checksum file.
/// Defense against corruption/CDN tampering; a fully compromised release
/// channel could replace both files, so this is not a signature.
fn verify_checksum(bytes: &[u8], checksum_file: &str) -> Result<()> {
    let expected = checksum_file
        .split_whitespace()
        .next()
        .context("empty checksum file")?;
    let actual = format!("{:x}", Sha256::digest(bytes));
    if !actual.eq_ignore_ascii_case(expected) {
        bail!("checksum mismatch: expected {expected}, got {actual}");
    }
    Ok(())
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
    let name = asset_for(std::env::consts::OS, std::env::consts::ARCH)?;
    let url = pick_asset_url(&release, &name)?;
    let checksum_url = pick_asset_url(&release, &format!("{name}.sha256"))?;
    let tag = release
        .get("tag_name")
        .and_then(|t| t.as_str())
        .unwrap_or("unknown");
    println!("downloading {name} ({tag})");
    let bytes = client.get(&url).send()?.error_for_status()?.bytes()?;
    let checksum = client
        .get(&checksum_url)
        .send()?
        .error_for_status()?
        .text()?;
    verify_checksum(&bytes, &checksum).context("archive verification failed; aborting update")?;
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
        assert_eq!(
            pick_asset_url(&release, "textbop-linux-x86_64.tar.gz").unwrap(),
            "https://x/linux"
        );
    }

    #[test]
    fn errors_when_asset_missing() {
        let release =
            serde_json::json!({"assets": [{"name": "other.tar.gz", "browser_download_url": "u"}]});
        assert!(pick_asset_url(&release, "textbop-linux-x86_64.tar.gz").is_err());
    }

    #[test]
    fn asset_for_maps_platforms() {
        assert_eq!(
            asset_for("linux", "x86_64").unwrap(),
            "textbop-linux-x86_64.tar.gz"
        );
        assert_eq!(
            asset_for("macos", "aarch64").unwrap(),
            "textbop-macos-aarch64.tar.gz"
        );
        assert!(asset_for("windows", "x86_64").is_err());
    }

    #[test]
    fn verify_checksum_accepts_matching() {
        let digest = format!("{:x}", Sha256::digest(b"hello"));
        verify_checksum(b"hello", &format!("{digest}  textbop-linux-x86_64.tar.gz")).unwrap();
    }

    #[test]
    fn verify_checksum_rejects_mismatch() {
        let digest = format!("{:x}", Sha256::digest(b"world"));
        assert!(verify_checksum(b"hello", &digest).is_err());
    }

    #[test]
    fn verify_checksum_rejects_empty_file() {
        assert!(verify_checksum(b"hello", "").is_err());
    }
}
