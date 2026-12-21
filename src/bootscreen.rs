use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

const USER_AGENT: &str = concat!("OpenPod-Patcher/", env!("CARGO_PKG_VERSION"));
const SDR_API_BASE: &str = "https://steamdeckrepo.com/api/posts";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BootResolution {
    Hd720,
    Fhd1080,
}

impl BootResolution {
    pub fn dims(self) -> (u32, u32) {
        match self {
            BootResolution::Hd720 => (1280, 720),
            BootResolution::Fhd1080 => (1920, 1080),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            BootResolution::Hd720 => "1280x720 (Recommended, fast)",
            BootResolution::Fhd1080 => "1920x1080 (Full HD, larger)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScaleMode {
    FitLetterbox,
    FillCrop,
}

impl ScaleMode {
    pub fn label(self) -> &'static str {
        match self {
            ScaleMode::FitLetterbox => "Fit (Letterbox, no crop)",
            ScaleMode::FillCrop => "Fill 16:9 (Crop edges)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BootLoopMode {
    PlayOnceHoldLast,
    LoopContinuous,
}

impl BootLoopMode {
    pub fn label(self) -> &'static str {
        match self {
            BootLoopMode::PlayOnceHoldLast => "Play once, hold last frame",
            BootLoopMode::LoopContinuous => "Loop continuously",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConvertOptions {
    pub resolution: BootResolution,
    pub scale_mode: ScaleMode,
    pub fps: u32,
    pub max_seconds: u32,
    pub loop_mode: BootLoopMode,
    pub bios_frame_pct: f32,
}

impl Default for ConvertOptions {
    fn default() -> Self {
        Self {
            resolution: BootResolution::Hd720,
            scale_mode: ScaleMode::FitLetterbox,
            fps: 24,
            max_seconds: 15,
            loop_mode: BootLoopMode::PlayOnceHoldLast,
            bios_frame_pct: 0.5,
        }
    }
}

#[derive(Clone, Debug)]
pub struct BootAnimSummary {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub frame_count: usize,
    pub size_bytes: u64,
    #[allow(dead_code)]
    pub all_stored: bool,
}

#[derive(Clone, Debug)]
pub struct ConvertResult {
    pub zip_path: PathBuf,
    pub bios_splash_png: PathBuf,
    pub frame_count: usize,
    pub zip_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

#[derive(Clone, Debug)]
pub struct SteamDeckPost {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub content: String,
    pub author: String,
    pub thumbnail: String,
    pub video: String,
    pub video_duration: u32,
    pub url: String,
    pub likes: u64,
    pub downloads: u64,
    pub post_type: String,
}

#[derive(Deserialize)]
struct SdrApiResponse {
    #[serde(default)]
    posts: Vec<SdrRawPost>,
}

#[derive(Deserialize)]
struct SdrRawUser {
    #[serde(default)]
    steam_name: String,
}

#[derive(Deserialize)]
struct SdrRawPost {
    #[serde(default)]
    id: String,
    #[serde(default)]
    slug: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    content: String,
    user: Option<SdrRawUser>,
    #[serde(default)]
    thumbnail: String,
    #[serde(default)]
    video: String,
    #[serde(default)]
    video_duration: u32,
    #[serde(default)]
    url: String,
    #[serde(default)]
    likes: u64,
    #[serde(default)]
    downloads: u64,
    #[serde(default, rename = "type")]
    post_type: String,
}

pub fn sanitize_stem(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch.to_ascii_lowercase());
        } else if ch.is_whitespace() || ch == '.' {
            if !out.ends_with('-') {
                out.push('-');
            }
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "custom-bootscreen".to_string()
    } else {
        trimmed.chars().take(64).collect()
    }
}

pub fn is_video_extension(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("webm" | "mp4" | "mkv" | "mov" | "gif")
    )
}

/// Inspect and validate an Android `bootanimation.zip`.
/// Android's `bootanimation` binary requires `desc.txt` at the root and uncompressed (`STORE`) entries.
pub fn validate_bootanimation_zip(path: &Path) -> Result<BootAnimSummary, String> {
    if !path.is_file() {
        return Err(format!("Bootscreen file not found: {}", path.display()));
    }
    let meta = fs::metadata(path).map_err(|e| format!("Cannot read {}: {}", path.display(), e))?;
    if meta.len() < 22 {
        return Err(format!(
            "Bootscreen file is too small to be a valid ZIP: {}",
            path.display()
        ));
    }

    let file = File::open(path).map_err(|e| format!("Cannot open {}: {}", path.display(), e))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| format!("Invalid ZIP archive ({}): {}", path.display(), e))?;

    let mut desc_text = None;
    let mut frame_count = 0usize;
    let mut all_stored = true;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Corrupt ZIP entry #{}: {}", i, e))?;
        let name = entry.name().to_string();
        if !entry.is_dir() && entry.compression() != CompressionMethod::Stored {
            all_stored = false;
        }
        if name == "desc.txt" {
            let mut buf = String::new();
            entry
                .read_to_string(&mut buf)
                .map_err(|e| format!("Cannot read desc.txt: {}", e))?;
            desc_text = Some(buf);
        } else if !entry.is_dir() {
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
                frame_count += 1;
            }
        }
    }

    let desc = desc_text.ok_or_else(|| {
        "ZIP is missing root desc.txt (not a valid Android bootanimation.zip).".to_string()
    })?;
    let (width, height, fps) = parse_desc_txt(&desc)?;

    if frame_count == 0 {
        return Err("bootanimation.zip contains no PNG/JPEG animation frames.".into());
    }
    if !all_stored {
        return Err(
            "bootanimation.zip uses compression (Deflate). Android requires uncompressed STORE (-0) ZIP entries."
                .into(),
        );
    }

    Ok(BootAnimSummary {
        width,
        height,
        fps,
        frame_count,
        size_bytes: meta.len(),
        all_stored,
    })
}

pub fn parse_desc_txt(desc: &str) -> Result<(u32, u32, u32), String> {
    let mut lines = desc
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    let header = lines
        .next()
        .ok_or_else(|| "desc.txt is empty.".to_string())?;
    let parts: Vec<&str> = header.split_whitespace().collect();
    if parts.len() < 3 {
        return Err(format!(
            "Invalid desc.txt header '{}'; expected '<width> <height> <fps>'.",
            header
        ));
    }
    let width: u32 = parts[0]
        .parse()
        .map_err(|_| format!("Invalid width '{}' in desc.txt", parts[0]))?;
    let height: u32 = parts[1]
        .parse()
        .map_err(|_| format!("Invalid height '{}' in desc.txt", parts[1]))?;
    let fps: u32 = parts[2]
        .parse()
        .map_err(|_| format!("Invalid fps '{}' in desc.txt", parts[2]))?;
    if width == 0 || height == 0 || fps == 0 {
        return Err("desc.txt width, height, and fps must all be > 0.".into());
    }
    let has_part = lines.any(|l| {
        let p: Vec<&str> = l.split_whitespace().collect();
        p.len() >= 4 && matches!(p[0], "p" | "c")
    });
    if !has_part {
        return Err("desc.txt has no valid animation part line (e.g. 'c 1 0 part0').".into());
    }
    Ok((width, height, fps))
}

/// Locate an installed `ffmpeg` binary on PATH or common system locations.
pub fn find_ffmpeg() -> Option<PathBuf> {
    let bin_name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };

    // 1. Check PATH directly
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let cand = dir.join(bin_name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }

    // 2. Check sibling to executable
    if let Ok(exe) = std::env::current_exe() {
        if let Some(p) = exe.parent() {
            for sub in [p.join(bin_name), p.join("ffmpeg").join(bin_name)] {
                if sub.is_file() {
                    return Some(sub);
                }
            }
        }
    }

    // 3. Common OS install paths
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let winget_root = PathBuf::from(&local).join("Microsoft").join("WinGet").join("Packages");
            if let Ok(rd) = fs::read_dir(&winget_root) {
                for entry in rd.flatten() {
                    let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                    if name.contains("ffmpeg") {
                        if let Some(found) = find_file_recursive(&entry.path(), bin_name, 4) {
                            return Some(found);
                        }
                    }
                }
            }
        }
        for p in [
            r"C:\ffmpeg\bin\ffmpeg.exe",
            r"C:\ProgramData\chocolatey\bin\ffmpeg.exe",
        ] {
            let pb = PathBuf::from(p);
            if pb.is_file() {
                return Some(pb);
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        for p in ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "/usr/bin/ffmpeg"] {
            let pb = PathBuf::from(p);
            if pb.is_file() {
                return Some(pb);
            }
        }
    }

    None
}

#[cfg(target_os = "windows")]
fn find_file_recursive(dir: &Path, filename: &str, max_depth: usize) -> Option<PathBuf> {
    if max_depth == 0 {
        return None;
    }
    let rd = fs::read_dir(dir).ok()?;
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_file()
            && p.file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.eq_ignore_ascii_case(filename))
                .unwrap_or(false)
        {
            return Some(p);
        }
        if p.is_dir() {
            if let Some(found) = find_file_recursive(&p, filename, max_depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

fn new_cmd(program: &Path) -> Command {
    let mut c = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        c.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    c
}

/// Build the ffmpeg `-vf` filter string for scaling to target WxH.
pub fn build_ffmpeg_vf(width: u32, height: u32, fps: u32, scale_mode: ScaleMode) -> String {
    match scale_mode {
        ScaleMode::FitLetterbox => format!(
            "fps={},scale={}:{}:force_original_aspect_ratio=decrease,pad={}:{}:(ow-iw)/2:(oh-ih)/2:color=black",
            fps, width, height, width, height
        ),
        ScaleMode::FillCrop => format!(
            "fps={},scale={}:{}:force_original_aspect_ratio=increase,crop={}:{}",
            fps, width, height, width, height
        ),
    }
}

/// Convert a video (`.webm`, `.mp4`, `.gif`, etc.) into an uncompressed Android `bootanimation.zip`
/// plus a 1920x1080 static PNG poster frame for BIOS/bootloader splash preview.
pub fn convert_video_to_bootanimation(
    ffmpeg: &Path,
    input_video: &Path,
    out_dir: &Path,
    stem: &str,
    opts: &ConvertOptions,
) -> Result<ConvertResult, String> {
    if !input_video.is_file() {
        return Err(format!("Input video not found: {}", input_video.display()));
    }
    fs::create_dir_all(out_dir).map_err(|e| format!("Cannot create output dir: {}", e))?;

    let (width, height) = opts.resolution.dims();
    let fps = opts.fps.clamp(10, 60);
    let max_secs = opts.max_seconds.clamp(2, 30);
    let safe_stem = sanitize_stem(stem);

    let work_dir = std::env::temp_dir().join(format!(
        "openpod-bootconv-{}-{}",
        std::process::id(),
        safe_stem
    ));
    let _ = fs::remove_dir_all(&work_dir);
    fs::create_dir_all(&work_dir).map_err(|e| format!("Cannot create temp dir: {}", e))?;

    let vf = build_ffmpeg_vf(width, height, fps, opts.scale_mode);
    let frame_pattern = work_dir.join("%05d.jpg");

    let out = new_cmd(ffmpeg)
        .args([
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            &input_video.to_string_lossy(),
            "-t",
            &max_secs.to_string(),
            "-an",
            "-vf",
            &vf,
            "-q:v",
            "4",
            &frame_pattern.to_string_lossy(),
        ])
        .output()
        .map_err(|e| format!("Failed running ffmpeg: {}", e))?;

    if !out.status.success() {
        let _ = fs::remove_dir_all(&work_dir);
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("ffmpeg frame extraction failed: {}", err.trim()));
    }

    let mut frames: Vec<PathBuf> = fs::read_dir(&work_dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("jpg"))
        .collect();
    frames.sort();

    if frames.is_empty() {
        let _ = fs::remove_dir_all(&work_dir);
        return Err("ffmpeg produced 0 frames from the input video.".into());
    }

    let zip_path = out_dir.join(format!("{}-bootanimation.zip", safe_stem));
    pack_bootanimation_zip(&zip_path, &frames, width, height, fps, opts.loop_mode)?;

    // Also extract a 1920x1080 static PNG for the BIOS / bootloader splash preview
    let bios_splash_png = out_dir.join(format!("{}-bios-splash.png", safe_stem));
    let pick_idx = (((frames.len() - 1) as f32) * opts.bios_frame_pct.clamp(0.0, 1.0)).round()
        as usize;
    let pick_frame = &frames[pick_idx.min(frames.len() - 1)];
    let _ = generate_bios_splash_png(ffmpeg, pick_frame, &bios_splash_png, opts.scale_mode);

    let _ = fs::remove_dir_all(&work_dir);

    let zip_bytes = fs::metadata(&zip_path).map(|m| m.len()).unwrap_or(0);
    Ok(ConvertResult {
        zip_path,
        bios_splash_png,
        frame_count: frames.len(),
        zip_bytes,
        width,
        height,
        fps,
    })
}

/// Generate a 1920x1080 static PNG frame suitable for BIOS / bootloader splash preview & future packing.
pub fn generate_bios_splash_png(
    ffmpeg: &Path,
    input_media: &Path,
    out_png: &Path,
    scale_mode: ScaleMode,
) -> Result<(), String> {
    if let Some(parent) = out_png.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let vf = match scale_mode {
        ScaleMode::FitLetterbox => {
            "scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2:color=black"
        }
        ScaleMode::FillCrop => {
            "scale=1920:1080:force_original_aspect_ratio=increase,crop=1920:1080"
        }
    };
    let out = new_cmd(ffmpeg)
        .args([
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            &input_media.to_string_lossy(),
            "-vframes",
            "1",
            "-vf",
            vf,
            &out_png.to_string_lossy(),
        ])
        .output()
        .map_err(|e| format!("Failed running ffmpeg for BIOS splash frame: {}", e))?;
    if !out.status.success() {
        return Err(format!(
            "ffmpeg BIOS splash extraction failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

/// Pack extracted JPEG/PNG frames into an uncompressed (`STORE`) Android `bootanimation.zip`.
pub fn pack_bootanimation_zip(
    zip_path: &Path,
    frames: &[PathBuf],
    width: u32,
    height: u32,
    fps: u32,
    loop_mode: BootLoopMode,
) -> Result<(), String> {
    if frames.is_empty() {
        return Err("Cannot pack empty frame list.".into());
    }
    let file = File::create(zip_path)
        .map_err(|e| format!("Cannot create {}: {}", zip_path.display(), e))?;
    let mut writer = ZipWriter::new(file);
    let stored = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .unix_permissions(0o644);

    let desc = match loop_mode {
        BootLoopMode::PlayOnceHoldLast => {
            format!("{} {} {}\nc 1 0 part0\np 0 0 part1\n", width, height, fps)
        }
        BootLoopMode::LoopContinuous => {
            format!("{} {} {}\np 0 0 part0\n", width, height, fps)
        }
    };

    writer
        .start_file("desc.txt", stored)
        .map_err(|e| e.to_string())?;
    writer
        .write_all(desc.as_bytes())
        .map_err(|e| e.to_string())?;

    let mut buf = Vec::new();
    for (idx, frame_path) in frames.iter().enumerate() {
        let ext = frame_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("jpg");
        let entry_name = format!("part0/{:05}.{}", idx + 1, ext);
        buf.clear();
        File::open(frame_path)
            .and_then(|mut f| f.read_to_end(&mut buf))
            .map_err(|e| format!("Failed reading frame {}: {}", frame_path.display(), e))?;
        writer
            .start_file(entry_name, stored)
            .map_err(|e| e.to_string())?;
        writer.write_all(&buf).map_err(|e| e.to_string())?;
    }

    if loop_mode == BootLoopMode::PlayOnceHoldLast {
        let last = frames.last().unwrap();
        let ext = last.extension().and_then(|s| s.to_str()).unwrap_or("jpg");
        buf.clear();
        File::open(last)
            .and_then(|mut f| f.read_to_end(&mut buf))
            .map_err(|e| e.to_string())?;
        writer
            .start_file(format!("part1/00001.{}", ext), stored)
            .map_err(|e| e.to_string())?;
        writer.write_all(&buf).map_err(|e| e.to_string())?;
    }

    writer.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// Fetch a page of community boot animations from `https://steamdeckrepo.com/api/posts`.
pub fn fetch_steamdeckrepo_posts(
    page: u32,
    sort: &str,
    search: &str,
) -> Result<Vec<SteamDeckPost>, String> {
    let mut url = format!("{}?page={}&sort={}", SDR_API_BASE, page.max(1), urlencode(sort));
    let q = search.trim();
    if !q.is_empty() {
        url.push_str("&search=");
        url.push_str(&urlencode(q));
    }

    let resp: SdrApiResponse = ureq::get(&url)
        .set("User-Agent", USER_AGENT)
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format!("Steam Deck Repo request failed: {}", e))?
        .into_json()
        .map_err(|e| format!("Failed parsing Steam Deck Repo JSON: {}", e))?;

    Ok(resp
        .posts
        .into_iter()
        .filter(|p| !p.video.is_empty())
        .map(|p| SteamDeckPost {
            id: p.id,
            slug: p.slug,
            title: p.title,
            content: p.content,
            author: p.user.map(|u| u.steam_name).unwrap_or_default(),
            thumbnail: p.thumbnail,
            video: p.video,
            video_duration: p.video_duration,
            url: p.url,
            likes: p.likes,
            downloads: p.downloads,
            post_type: p.post_type,
        })
        .collect())
}

/// Extract a direct `.webm` video URL and filename stem from either a `steamdeckrepo.com/post/...`
/// page link or a direct `.webm` / `.mp4` / `.gif` URL.
pub fn resolve_steamdeckrepo_url(input_url: &str) -> Result<(String, String), String> {
    let trimmed = input_url.trim();
    if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
        return Err("Enter a valid https://steamdeckrepo.com/post/... or direct .webm URL.".into());
    }

    let path_part = trimmed.split('?').next().unwrap_or(trimmed);
    let lower = path_part.to_ascii_lowercase();
    if lower.ends_with(".webm") || lower.ends_with(".mp4") || lower.ends_with(".gif") {
        let stem = path_part
            .rsplit('/')
            .next()
            .and_then(|f| f.split('.').next())
            .unwrap_or("steamdeck-boot");
        return Ok((trimmed.to_string(), sanitize_stem(stem)));
    }

    if !lower.contains("steamdeckrepo.com/") {
        return Err(
            "URL must be a steamdeckrepo.com post link or a direct .webm/.mp4/.gif link.".into(),
        );
    }

    let html = ureq::get(trimmed)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("Failed fetching Steam Deck Repo page: {}", e))?
        .into_string()
        .map_err(|e| format!("Failed reading Steam Deck Repo page: {}", e))?;

    let video_url = extract_sdr_video_from_html(&html).ok_or_else(|| {
        "Could not find a .webm video URL on that Steam Deck Repo page.".to_string()
    })?;

    let slug = path_part
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("steamdeck-boot");
    Ok((video_url, sanitize_stem(slug)))
}

pub fn extract_sdr_video_from_html(html: &str) -> Option<String> {
    let unescaped = html.replace(r"\/", "/");
    let rx = Regex::new(r#"https://cdn\.steamdeckrepo\.com/videos/[A-Za-z0-9_\-]+\.webm"#).ok()?;
    rx.find(&unescaped).map(|m| m.as_str().to_string())
}

pub fn download_bytes(url: &str) -> Result<Vec<u8>, String> {
    let resp = ureq::get(url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("Download failed ({}): {}", url, e))?;
    let mut reader = resp.into_reader().take(25 * 1024 * 1024);
    let mut buf = Vec::new();
    reader
        .read_to_end(&mut buf)
        .map_err(|e| format!("Read failed: {}", e))?;
    Ok(buf)
}

pub fn download_media_file(url: &str, dest: &Path) -> Result<u64, String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let resp = ureq::get(url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("Download failed ({}): {}", url, e))?;
    let mut reader = resp.into_reader();
    let tmp = dest.with_extension("part");
    let mut out = File::create(&tmp).map_err(|e| e.to_string())?;
    let written = io::copy(&mut reader, &mut out).map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())?;
    drop(out);
    fs::rename(&tmp, dest).map_err(|e| e.to_string())?;
    Ok(written)
}

/// Encode RGB888 image rows into Qualcomm Little Kernel RLE24 BGR888 format.
/// Format per run: bit 7 (`0x80`) = repeat flag, bits 0..6 = `count - 1` (1..=128), followed by B, G, R.
/// Verified byte-for-byte against live SP8096 Pod `762c2c10` (`440` black px -> `ff 00 00 00 ... b7 00 00 00`).
pub fn encode_rle24_bgr888(width: u32, height: u32, rgb: &[u8]) -> Result<Vec<u8>, String> {
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(3))
        .ok_or_else(|| "Image dimensions overflow.".to_string())?;
    if rgb.len() != expected {
        return Err(format!(
            "RGB buffer size mismatch: got {} bytes, expected {}.",
            rgb.len(),
            expected
        ));
    }

    let mut out = Vec::with_capacity(expected / 2);
    let row_bytes = width as usize * 3;
    for y in 0..height as usize {
        let row = &rgb[y * row_bytes..(y + 1) * row_bytes];
        let mut x = 0usize;
        while x < width as usize {
            let base = x * 3;
            let (r, g, b) = (row[base], row[base + 1], row[base + 2]);
            let mut run = 1usize;
            while x + run < width as usize && run < 128 {
                let nb = (x + run) * 3;
                if row[nb] == r && row[nb + 1] == g && row[nb + 2] == b {
                    run += 1;
                } else {
                    break;
                }
            }
            if run > 1 {
                out.push(0x80 | ((run - 1) as u8));
            } else {
                out.push(0x00);
            }
            out.push(b);
            out.push(g);
            out.push(r);
            x += run;
        }
    }
    Ok(out)
}

/// Pack a PNG/JPEG image into a Qualcomm Little Kernel `SPLASH!!` RLE24 image for SP8096 (`mmcblk0p31`).
/// Verified against live Pod `762c2c10`: 512-byte header (`SPLASH!!`, width, height, type=1, blocks).
pub fn pack_qcom_splash_img(image_path: &Path, out_img: &Path) -> Result<(u32, u32, u64), String> {
    if !image_path.is_file() {
        return Err(format!("Splash image not found: {}", image_path.display()));
    }
    let img = image::open(image_path)
        .map_err(|e| format!("Failed opening splash image {}: {}", image_path.display(), e))?
        .to_rgb8();
    let (width, height) = img.dimensions();
    if width == 0 || height == 0 || width > 1920 || height > 1080 {
        return Err(format!(
            "Splash image dimensions {}x{} out of supported range (1..=1920 x 1..=1080).",
            width, height
        ));
    }

    let rle = encode_rle24_bgr888(width, height, img.as_raw())?;
    let payload_len = rle.len();
    let blocks = (payload_len + 511) / 512;
    let total_bytes = 512u64 + (blocks as u64) * 512u64;
    if total_bytes > 30 * 1024 * 1024 {
        return Err(format!(
            "Packed splash.img ({:.1} MiB) exceeds safe SP8096 splash partition limit (30 MiB).",
            total_bytes as f64 / (1024.0 * 1024.0)
        ));
    }

    let mut header = [0u8; 512];
    header[0..8].copy_from_slice(b"SPLASH!!");
    header[8..12].copy_from_slice(&width.to_le_bytes());
    header[12..16].copy_from_slice(&height.to_le_bytes());
    header[16..20].copy_from_slice(&1u32.to_le_bytes()); // type 1 = RLE24 BGR888
    header[20..24].copy_from_slice(&(blocks as u32).to_le_bytes());

    if let Some(parent) = out_img.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut f = File::create(out_img)
        .map_err(|e| format!("Cannot create {}: {}", out_img.display(), e))?;
    f.write_all(&header).map_err(|e| e.to_string())?;
    f.write_all(&rle).map_err(|e| e.to_string())?;
    let pad = blocks * 512 - payload_len;
    if pad > 0 {
        f.write_all(&vec![0u8; pad]).map_err(|e| e.to_string())?;
    }
    f.flush().map_err(|e| e.to_string())?;
    Ok((width, height, total_bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_desc_txt_validates_header_and_parts() {
        let ok = "1280 720 24\nc 1 0 part0\np 0 0 part1\n";
        assert_eq!(parse_desc_txt(ok).unwrap(), (1280, 720, 24));
        assert!(parse_desc_txt("1280 720 24\n").is_err());
        assert!(parse_desc_txt("bad header\np 0 0 part0\n").is_err());
    }

    #[test]
    fn pack_and_validate_stored_bootanimation_zip() {
        let tmp = std::env::temp_dir().join(format!("openpod-test-anim-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let f1 = tmp.join("00001.jpg");
        let f2 = tmp.join("00002.jpg");
        fs::write(&f1, b"\xFF\xD8\xFF\xE0fakejpg1").unwrap();
        fs::write(&f2, b"\xFF\xD8\xFF\xE0fakejpg2").unwrap();

        let zip_path = tmp.join("test-bootanimation.zip");
        pack_bootanimation_zip(
            &zip_path,
            &[f1, f2],
            1280,
            720,
            24,
            BootLoopMode::PlayOnceHoldLast,
        )
        .unwrap();

        let summary = validate_bootanimation_zip(&zip_path).unwrap();
        assert_eq!(summary.width, 1280);
        assert_eq!(summary.height, 720);
        assert_eq!(summary.fps, 24);
        assert_eq!(summary.frame_count, 3); // 2 in part0 + 1 hold frame in part1
        assert!(summary.all_stored);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn validate_rejects_deflate_compressed_bootanimation_zip() {
        let tmp = std::env::temp_dir().join(format!("openpod-test-deflate-{}.zip", std::process::id()));
        let file = File::create(&tmp).unwrap();
        let mut w = ZipWriter::new(file);
        let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        w.start_file("desc.txt", deflated).unwrap();
        w.write_all(b"1280 720 24\np 0 0 part0\n").unwrap();
        w.start_file("part0/00001.jpg", deflated).unwrap();
        w.write_all(b"\xFF\xD8\xFF\xE0fake").unwrap();
        w.finish().unwrap();

        let err = validate_bootanimation_zip(&tmp).unwrap_err();
        assert!(err.contains("STORE"), "unexpected error: {}", err);
        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn extract_sdr_video_handles_inertia_escaped_slashes() {
        let html = r#"<div data-page="{&quot;video&quot;:&quot;https:\/\/cdn.steamdeckrepo.com\/videos\/x7UTCGQraXbEvoJ3SOAJAtoQ5fNMDdP2xQJr8aoY.webm&quot;}"></div>"#;
        assert_eq!(
            extract_sdr_video_from_html(html).as_deref(),
            Some("https://cdn.steamdeckrepo.com/videos/x7UTCGQraXbEvoJ3SOAJAtoQ5fNMDdP2xQJr8aoY.webm")
        );
    }

    #[test]
    fn sanitize_stem_cleans_filenames() {
        assert_eq!(
            sanitize_stem("Wii Steam OS (4K)!"),
            "wii-steam-os-4k"
        );
    }

    #[test]
    fn end_to_end_webm_conversion_produces_valid_stored_zip_and_bios_png() {
        let Some(ff) = find_ffmpeg() else {
            return; // Skip gracefully on CI hosts without ffmpeg
        };
        let tmp = std::env::temp_dir().join(format!("openpod-e2e-webm-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let webm = tmp.join("sample.webm");
        let gen = new_cmd(&ff)
            .args([
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=c=0x2e8b61:s=1280x800:r=24:d=1",
                "-c:v",
                "libvpx",
                &webm.to_string_lossy(),
            ])
            .output()
            .unwrap();
        assert!(
            gen.status.success(),
            "ffmpeg failed to synthesize sample.webm: {}",
            String::from_utf8_lossy(&gen.stderr)
        );

        let opts = ConvertOptions::default();
        let res = convert_video_to_bootanimation(&ff, &webm, &tmp, "sample-deck", &opts).unwrap();
        assert!(res.zip_path.is_file());
        assert!(res.bios_splash_png.is_file());
        assert_eq!(res.width, 1280);
        assert_eq!(res.height, 720);
        assert_eq!(res.fps, 24);
        assert!(res.frame_count >= 20);

        let summary = validate_bootanimation_zip(&res.zip_path).unwrap();
        assert!(summary.all_stored);
        assert_eq!(summary.width, 1280);
        assert_eq!(summary.height, 720);

        let img = image::open(&res.bios_splash_png).unwrap();
        assert_eq!(img.width(), 1920);
        assert_eq!(img.height(), 1080);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn encode_rle24_matches_sp8096_stock_splash_bytes() {
        let rgb = vec![0u8; 440 * 3];
        let rle = encode_rle24_bgr888(440, 1, &rgb).unwrap();
        assert_eq!(
            rle,
            vec![
                0xff, 0x00, 0x00, 0x00, // 128 black px
                0xff, 0x00, 0x00, 0x00, // 128 black px
                0xff, 0x00, 0x00, 0x00, // 128 black px
                0xb7, 0x00, 0x00, 0x00, //  56 black px
            ]
        );
    }

    #[test]
    fn pack_qcom_splash_writes_valid_header_and_blocks() {
        let tmp = std::env::temp_dir().join(format!("openpod-splash-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let src_png = tmp.join("frame.png");
        let img = image::RgbImage::from_pixel(440, 440, image::Rgb([0, 0, 0]));
        img.save(&src_png).unwrap();

        let out_img = tmp.join("splash.img");
        let (w, h, total) = pack_qcom_splash_img(&src_png, &out_img).unwrap();
        assert_eq!((w, h), (440, 440));
        let data = fs::read(&out_img).unwrap();
        assert_eq!(data.len() as u64, total);
        assert_eq!(&data[0..8], b"SPLASH!!");
        assert_eq!(u32::from_le_bytes(data[8..12].try_into().unwrap()), 440);
        assert_eq!(u32::from_le_bytes(data[12..16].try_into().unwrap()), 440);
        assert_eq!(u32::from_le_bytes(data[16..20].try_into().unwrap()), 1);
        let blocks = u32::from_le_bytes(data[20..24].try_into().unwrap());
        assert_eq!(total, 512 + (blocks as u64) * 512);
        assert_eq!(&data[512..528], &[0xff, 0, 0, 0, 0xff, 0, 0, 0, 0xff, 0, 0, 0, 0xb7, 0, 0, 0]);
        let _ = fs::remove_dir_all(&tmp);
    }
}
