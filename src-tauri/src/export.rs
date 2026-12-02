//! Export a cached track as an MP3 file the user can keep.
//!
//! Playback stays on AAC/m4a in the audio cache. Export re-encodes with a
//! local ffmpeg binary (system PATH, then an auto-downloaded copy under
//! `tarn/bin/`) and writes ID3-friendly title/artist/album tags.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use anyhow::{anyhow, Context, Result};
use flate2::read::GzDecoder;

use crate::models::Track;
use crate::ytdlp::{data_bin_dir, silence_std, silence_tokio};

const UA: &str = "Tarn/0.2.0 (+https://github.com/rexsystems/tarn)";
const RELEASE: &str = "https://github.com/eugeneware/ffmpeg-static/releases/download/b6.1.1";

fn ffmpeg_name() -> &'static str {
    if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    }
}

/// Asset published by eugeneware/ffmpeg-static for this compile target.
fn official_asset() -> Option<&'static str> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        Some("ffmpeg-linux-x64.gz")
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        Some("ffmpeg-linux-arm64.gz")
    }
    #[cfg(all(windows, target_arch = "x86_64"))]
    {
        Some("ffmpeg-win32-x64.gz")
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        Some("ffmpeg-darwin-x64.gz")
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        Some("ffmpeg-darwin-arm64.gz")
    }
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(windows, target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64"),
    )))]
    {
        None
    }
}

fn is_usable(p: &Path) -> bool {
    if !p.is_file() {
        return false;
    }
    match p.metadata() {
        Ok(m) if m.len() > 1_000_000 => {}
        _ => return false,
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(m) = p.metadata() {
            if m.permissions().mode() & 0o111 == 0 {
                return false;
            }
        }
    }
    true
}

fn make_executable(_p: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(m) = _p.metadata() {
            let mut perms = m.permissions();
            perms.set_mode(perms.mode() | 0o755);
            let _ = fs::set_permissions(_p, perms);
        }
    }
}

fn which_ffmpeg() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let p = dir.join(ffmpeg_name());
        if is_usable(&p) {
            return Some(p);
        }
        #[cfg(windows)]
        {
            let e = dir.join("ffmpeg.exe");
            if is_usable(&e) {
                return Some(e);
            }
        }
    }
    None
}

fn managed_path() -> PathBuf {
    data_bin_dir().join(ffmpeg_name())
}

/// Resolve ffmpeg without downloading. Prefers an already-managed copy, then PATH.
pub fn resolve() -> Option<PathBuf> {
    let managed = managed_path();
    if is_usable(&managed) {
        return Some(managed);
    }
    which_ffmpeg()
}

async fn download_official(dest: &Path) -> Result<()> {
    let asset = official_asset().ok_or_else(|| {
        anyhow!("no ffmpeg build for this platform — install ffmpeg and retry")
    })?;
    let url = format!("{RELEASE}/{asset}");
    let client = reqwest::Client::builder()
        .user_agent(UA)
        .build()
        .context("ffmpeg http client")?;
    let resp = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("download {url}"))?;
    if !resp.status().is_success() {
        return Err(anyhow!("download {url}: HTTP {}", resp.status()));
    }
    let gz = resp.bytes().await.context("ffmpeg body")?;
    if gz.len() < 1_000_000 {
        return Err(anyhow!(
            "ffmpeg download too small ({} bytes)",
            gz.len()
        ));
    }

    let dir = dest
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    fs::create_dir_all(&dir).context("create ffmpeg dir")?;
    let tmp = dest.with_file_name(format!(
        "{}.download",
        dest.file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("ffmpeg")
    ));
    {
        let mut decoder = GzDecoder::new(&gz[..]);
        let mut out = fs::File::create(&tmp).context("create ffmpeg temp")?;
        let mut buf = Vec::new();
        decoder.read_to_end(&mut buf).context("gunzip ffmpeg")?;
        if buf.len() < 1_000_000 {
            let _ = fs::remove_file(&tmp);
            return Err(anyhow!(
                "ffmpeg binary too small after gunzip ({} bytes)",
                buf.len()
            ));
        }
        out.write_all(&buf).context("write ffmpeg")?;
    }
    #[cfg(windows)]
    {
        let _ = fs::remove_file(dest);
    }
    fs::rename(&tmp, dest).with_context(|| {
        format!(
            "install ffmpeg {} → {}",
            tmp.display(),
            dest.display()
        )
    })?;
    make_executable(dest);
    Ok(())
}

/// Make sure an ffmpeg binary exists, downloading one if needed.
pub async fn ensure() -> Result<PathBuf> {
    if let Some(p) = resolve() {
        return Ok(p);
    }
    let dest = managed_path();
    download_official(&dest)
        .await
        .with_context(|| format!("install ffmpeg to {}", dest.display()))?;
    if !is_usable(&dest) {
        return Err(anyhow!("ffmpeg installed but unusable at {}", dest.display()));
    }
    Ok(dest)
}

/// Safe file stem for "Artist - Title.mp3".
pub fn suggested_name(track: &Track) -> String {
    let title = sanitize_component(&track.title);
    let artist = track
        .artists
        .first()
        .map(|a| sanitize_component(a))
        .filter(|a| !a.is_empty());
    let stem = match artist {
        Some(a) if !title.is_empty() => format!("{a} - {title}"),
        _ if !title.is_empty() => title,
        Some(a) => a,
        None => track.id.clone(),
    };
    let stem = if stem.is_empty() {
        "track".into()
    } else {
        stem
    };
    // Windows MAX_PATH-ish: keep the stem short so + ".mp3" still fits.
    let mut stem = stem;
    if stem.len() > 120 {
        stem.truncate(120);
        while stem.ends_with([' ', '.', '-']) {
            stem.pop();
        }
    }
    format!("{stem}.mp3")
}

fn sanitize_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    let trimmed = out.split_whitespace().collect::<Vec<_>>().join(" ");
    trimmed.trim_matches(['.', ' ']).to_string()
}

/// Ask where to save, then return the chosen path (or `None` if cancelled).
pub fn pick_save_path(track: &Track) -> Option<PathBuf> {
    let name = suggested_name(track);
    rfd::FileDialog::new()
        .set_title("Save as MP3")
        .set_file_name(&name)
        .add_filter("MP3 audio", &["mp3"])
        .save_file()
}

/// Re-encode `src` (m4a/AAC) to `dest` (.mp3) with track tags.
pub async fn convert_mp3(ffmpeg: &Path, src: &Path, dest: &Path, track: &Track) -> Result<()> {
    if !src.is_file() {
        return Err(anyhow!("audio not on disk yet"));
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).ok();
    }
    // Write next to the destination first so a failed encode never leaves a
    // truncated .mp3 where the user asked to save.
    let tmp = dest.with_extension("mp3.part");
    let _ = fs::remove_file(&tmp);

    let title = track.title.as_str();
    let artist = track.artists.join(", ");
    let album = track.album.as_deref().unwrap_or("");

    let mut cmd = tokio::process::Command::new(ffmpeg);
    silence_tokio(&mut cmd);
    cmd.arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-y")
        .arg("-i")
        .arg(src)
        .arg("-vn")
        .arg("-codec:a")
        .arg("libmp3lame")
        .arg("-qscale:a")
        .arg("2")
        .arg("-metadata")
        .arg(format!("title={title}"))
        .arg("-metadata")
        .arg(format!("artist={artist}"))
        .arg("-metadata")
        .arg(format!("album={album}"))
        .arg(&tmp)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    let out = cmd.output().await.context("run ffmpeg")?;
    if !out.status.success() {
        let _ = fs::remove_file(&tmp);
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        return Err(anyhow!(
            "ffmpeg failed{}{}",
            if err.is_empty() { "" } else { ": " },
            err
        ));
    }
    let meta = fs::metadata(&tmp).context("read encoded mp3")?;
    if meta.len() < 1024 {
        let _ = fs::remove_file(&tmp);
        return Err(anyhow!("encoded mp3 too small"));
    }
    #[cfg(windows)]
    {
        let _ = fs::remove_file(dest);
    }
    if fs::rename(&tmp, dest).is_err() {
        // Cross-device rename can fail; fall back to copy+remove.
        fs::copy(&tmp, dest).context("copy mp3")?;
        let _ = fs::remove_file(&tmp);
    }
    Ok(())
}

/// Sync probe used by tests / diagnostics.
#[allow(dead_code)]
pub fn probe_works(ffmpeg: &Path) -> bool {
    let mut cmd = std::process::Command::new(ffmpeg);
    silence_std(&mut cmd);
    cmd.arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
