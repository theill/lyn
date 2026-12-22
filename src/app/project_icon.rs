//! Project / site icons: discovers a project's own icon from its repository on disk
//! (`apple-touch-icon.png`, `icon.png`, `favicon.ico`, web manifests, `.lyn-icon`),
//! or fetches the favicon from its running localhost dev server in the background without
//! blocking the UI. Only with Settings › General › Icons from project websites on does it
//! also download (and cache) the favicon from the project's configured domain.

use super::*;
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, SystemTime},
};

/// How long a fetched domain favicon stays fresh in `~/Library/Caches/Lyn/favicons/`.
const CACHE_TTL: Duration = Duration::from_secs(7 * 24 * 60 * 60);
/// Maximum icon file size we read or fetch (2 MiB — plenty for 512×512 PNGs / ICOs).
const MAX_ICON_BYTES: usize = 2 * 1024 * 1024;
/// Wait before retrying a failed localhost favicon fetch while a dev server boots up.
const LOCALHOST_RETRY: Duration = Duration::from_secs(3);

/// Local icon candidates checked in each project directory, highest visual quality first.
const LOCAL_CANDIDATES: &[&str] = &[
    // Explicit Lyn override
    ".lyn/icon.png",
    ".lyn/icon.icns",
    ".lyn/icon.jpg",
    ".lyn/icon.ico",
    ".lyn-icon.png",
    ".lyn-icon.icns",
    ".lyn-icon.jpg",
    ".lyn-icon.ico",
    // High-resolution web app & Apple touch icons
    "public/apple-touch-icon.png",
    "public/apple-touch-icon-precomposed.png",
    "public/icon-512.png",
    "public/icon-192.png",
    "public/icon.png",
    "public/android-chrome-192x192.png",
    "public/android-chrome-512x512.png",
    "app/apple-icon.png",
    "app/icon.png",
    "src/app/apple-icon.png",
    "src/app/icon.png",
    "static/apple-touch-icon.png",
    "static/icon-192.png",
    "static/icon.png",
    "assets/icon.png",
    "assets/apple-touch-icon.png",
    "assets/images/apple-touch-icon.png",
    "assets/images/icon.png",
    "app/assets/images/apple-touch-icon.png",
    "app/assets/images/icon.png",
    "website/apple-touch-icon.png",
    "website/icon-192.png",
    "website/icon.png",
    "site/apple-touch-icon.png",
    "site/icon.png",
    "web/public/apple-touch-icon.png",
    "web/public/icon.png",
    "frontend/public/apple-touch-icon.png",
    "frontend/public/icon.png",
    "client/public/apple-touch-icon.png",
    "client/public/icon.png",
    "apple-touch-icon.png",
    "apple-touch-icon-precomposed.png",
    "icon-192.png",
    "icon.png",
    // Medium-res PNG favicons
    "public/favicon.png",
    "public/favicon-96x96.png",
    "public/favicon-32x32.png",
    "static/favicon.png",
    "assets/favicon.png",
    "assets/images/favicon.png",
    "app/assets/images/favicon.png",
    "website/favicon.png",
    "site/favicon.png",
    "web/public/favicon.png",
    "frontend/public/favicon.png",
    "client/public/favicon.png",
    "favicon.png",
    // Standard ICO favicons
    "public/favicon.ico",
    "app/favicon.ico",
    "src/app/favicon.ico",
    "static/favicon.ico",
    "assets/favicon.ico",
    "app/assets/images/favicon.ico",
    "website/favicon.ico",
    "site/favicon.ico",
    "web/public/favicon.ico",
    "frontend/public/favicon.ico",
    "client/public/favicon.ico",
    "favicon.ico",
];

const MANIFEST_CANDIDATES: &[&str] = &[
    "public/site.webmanifest",
    "public/manifest.json",
    "static/site.webmanifest",
    "static/manifest.json",
    "website/site.webmanifest",
    "website/manifest.json",
    "site.webmanifest",
    "manifest.json",
];

/// Files whose presence marks a directory as a project root.
const PROJECT_MARKERS: &[&str] = &[
    ".git",
    ".lyn-icon",
    ".lyn-icon.png",
    ".lyn",
    "package.json",
    "Gemfile",
    "Cargo.toml",
    "pyproject.toml",
    "go.mod",
    "CNAME",
    "favicon.ico",
    "public",
];

enum FetchResult {
    Ready { key: String, bytes: Vec<u8> },
    Missing { key: String },
}

enum Entry {
    /// No local icon and no domain URL found for this directory.
    None,
    /// A background fetch is in flight for `fetch_key`.
    Pending { fetch_key: String },
    /// Decoded and uploaded GPU texture, ready to paint.
    Ready(CachedIcon),
}

/// Manages per-project and per-localhost site icons with zero-blocking background fetches.
pub(super) struct ProjectIcons {
    /// Cached lookup by directory path (`cwd`).
    by_dir: HashMap<String, Entry>,
    /// Cached lookup by live localhost origin (`http://localhost:3000`) when a dev server
    /// is running in a project that had no local icon on disk.
    by_origin: HashMap<String, (Instant, Entry)>,
    /// Keys currently being fetched on background threads, to avoid duplicate requests.
    in_flight: HashSet<String>,
    /// Whether a project's website may be contacted (`Settings::website_icons`).
    websites: bool,
    tx: mpsc::Sender<FetchResult>,
    rx: mpsc::Receiver<FetchResult>,
}

impl Default for ProjectIcons {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            by_dir: HashMap::new(),
            by_origin: HashMap::new(),
            in_flight: HashSet::new(),
            websites: false,
            tx,
            rx,
        }
    }
}

impl ProjectIcons {
    /// Allows or stops downloads from project websites; folders are looked up again.
    pub(super) fn set_websites(&mut self, allowed: bool) {
        if self.websites != allowed {
            self.websites = allowed;
            self.by_dir.clear();
        }
    }

    /// Drains any completed background favicon fetches and uploads their textures.
    pub(super) fn poll(&mut self, ctx: &egui::Context) {
        if !crate::menu::icons_ready() {
            return;
        }
        while let Ok(result) = self.rx.try_recv() {
            match result {
                FetchResult::Ready { key, bytes } => {
                    self.in_flight.remove(&key);
                    let decoded = decode_project_icon(ctx, &key, &bytes);
                    for entry in self.by_dir.values_mut() {
                        if matches!(entry, Entry::Pending { fetch_key } if *fetch_key == key) {
                            *entry = decoded.clone().map(Entry::Ready).unwrap_or(Entry::None);
                        }
                    }
                    if let Some((at, entry)) = self.by_origin.get_mut(&key) {
                        *at = Instant::now();
                        *entry = decoded.map(Entry::Ready).unwrap_or(Entry::None);
                    }
                }
                FetchResult::Missing { key } => {
                    self.in_flight.remove(&key);
                    for entry in self.by_dir.values_mut() {
                        if matches!(entry, Entry::Pending { fetch_key } if *fetch_key == key) {
                            *entry = Entry::None;
                        }
                    }
                    if let Some((at, entry)) = self.by_origin.get_mut(&key) {
                        *at = Instant::now();
                        *entry = Entry::None;
                    }
                }
            }
        }
    }

    /// Returns the project icon for `cwd` (and optional live `localhost` origin from a
    /// running dev server), resolving locally on first visit and kicking off a background
    /// fetch if only a remote domain or localhost URL is available.
    pub(super) fn icon_for(
        &mut self,
        ctx: &egui::Context,
        cwd: &str,
        localhost_origin: Option<&str>,
    ) -> Option<Icon> {
        if cwd.is_empty() || !crate::menu::icons_ready() {
            return None;
        }
        self.poll(ctx);

        if !self.by_dir.contains_key(cwd) {
            let entry = self.resolve_dir(ctx, Path::new(cwd));
            self.by_dir.insert(cwd.to_owned(), entry);
        }

        if let Some(Entry::Ready(cached)) = self.by_dir.get(cwd) {
            return Some(Icon {
                texture: cached.texture.id(),
                background: cached.background,
                uv: cached.uv,
            });
        }

        // If the project has no local icon and a dev server is exposing a localhost URL,
        // try fetching its live favicon (with a brief retry cooldown while the server boots).
        let origin = localhost_origin?;
        let should_fetch = match self.by_origin.get(origin) {
            None => true,
            Some((at, Entry::None)) => at.elapsed() >= LOCALHOST_RETRY,
            Some((_, Entry::Pending { .. } | Entry::Ready(_))) => false,
        };
        if should_fetch && self.in_flight.insert(origin.to_owned()) {
            self.by_origin.insert(
                origin.to_owned(),
                (
                    Instant::now(),
                    Entry::Pending {
                        fetch_key: origin.to_owned(),
                    },
                ),
            );
            self.spawn_fetch(ctx.clone(), origin.to_owned(), origin.to_owned(), false);
        }

        match self.by_origin.get(origin) {
            Some((_, Entry::Ready(cached))) => Some(Icon {
                texture: cached.texture.id(),
                background: cached.background,
                uv: cached.uv,
            }),
            _ => None,
        }
    }

    fn resolve_dir(&mut self, ctx: &egui::Context, cwd: &Path) -> Entry {
        let Some(dirs) = project_search_dirs(cwd) else {
            return Entry::None;
        };

        // 1. Local icon files on disk (highest priority: instant, high-res, offline).
        for dir in &dirs {
            if let Some(path) = find_local_icon(dir)
                && let Ok(bytes) = read_bounded(&path)
                && let Some(cached) = decode_project_icon(ctx, &path.to_string_lossy(), &bytes)
            {
                return Entry::Ready(cached);
            }
        }

        // 2. Domain URL discovered from CNAME, package.json, Cargo.toml, or .lyn-icon,
        // only when the user turned on icons from project websites.
        if !self.websites {
            return Entry::None;
        }
        for dir in &dirs {
            if let Some(url) = find_project_url(dir) {
                if let Some(bytes) = read_cached_favicon(&url)
                    && let Some(cached) = decode_project_icon(ctx, &url, &bytes)
                {
                    return Entry::Ready(cached);
                }
                if self.in_flight.insert(url.clone()) {
                    self.spawn_fetch(ctx.clone(), url.clone(), url.clone(), true);
                }
                return Entry::Pending { fetch_key: url };
            }
        }

        Entry::None
    }

    fn spawn_fetch(&self, ctx: egui::Context, key: String, url: String, persist_cache: bool) {
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            // A dev server's redirect must not take the request off this Mac.
            let result = match fetch_favicon_bytes(&url, persist_cache) {
                Some(bytes) => {
                    if persist_cache {
                        write_cached_favicon(&url, &bytes);
                    }
                    FetchResult::Ready { key, bytes }
                }
                None => FetchResult::Missing { key },
            };
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
}

/// Whether `command` looks like a project development server whose tab/pane should wear
/// the project's own site icon instead of a generic runtime icon.
pub(super) fn is_dev_server(command: &str) -> bool {
    let tokens: Vec<&str> = command.split_whitespace().collect();
    let mut i = 0;
    while i < tokens.len() {
        let word = tokens[i];
        if word.contains('=') {
            i += 1;
            continue;
        }
        let base = word.rsplit('/').next().unwrap_or(word);
        if matches!(
            base,
            "sudo" | "exec" | "env" | "command" | "time" | "nohup" | "nice" | "caffeinate"
        ) {
            i += 1;
            while i < tokens.len() && tokens[i].starts_with('-') {
                let flag = tokens[i];
                i += 1;
                if flag == "--" {
                    break;
                }
                if matches!(flag, "-u" | "-g" | "-C" | "-n" | "-t" | "-s") && i < tokens.len() {
                    i += 1;
                }
            }
            continue;
        }
        break;
    }
    let Some(&raw_cmd) = tokens.get(i) else {
        return false;
    };
    let rest = &tokens[i + 1..];
    let cmd = raw_cmd.rsplit('/').next().unwrap_or(raw_cmd);

    // Unwrap `bundle exec ...`, `uv run ...`, `poetry run ...`, `npx ...`, `bunx ...`, etc.
    let (cmd, rest) = match (cmd, rest.first().copied()) {
        ("bundle" | "bundler" | "rbenv" | "mise", Some("exec"))
        | ("uv" | "poetry" | "pipx" | "pipenv", Some("run"))
        | ("rvm", Some("do")) => match rest.get(1) {
            Some(&sub) => (sub.rsplit('/').next().unwrap_or(sub), &rest[2..]),
            None => (cmd, rest),
        },
        ("npx" | "pnpx" | "bunx" | "uvx", Some(sub)) if !sub.starts_with('-') => {
            (sub.rsplit('/').next().unwrap_or(sub), &rest[1..])
        }
        _ => (cmd, rest),
    };

    let sub1 = rest.first().copied().unwrap_or("");
    let sub2 = rest.get(1).copied().unwrap_or("");

    // Explicit local dev scripts (`bin/dev`, `./dev`, `scripts/dev`).
    if (raw_cmd.contains('/') && matches!(cmd, "dev" | "serve" | "server" | "start"))
        || matches!(
            cmd,
            "foreman"
                | "overmind"
                | "puma"
                | "rackup"
                | "shotgun"
                | "uvicorn"
                | "gunicorn"
                | "vite"
                | "air"
                | "live-server"
                | "browser-sync"
                | "parcel"
        )
    {
        return true;
    }

    match cmd {
        "rails" => matches!(sub1, "s" | "server"),
        "npm" | "pnpm" | "yarn" | "bun" => {
            matches!(sub1, "dev" | "start" | "serve" | "preview")
                || (sub1 == "run" && matches!(sub2, "dev" | "start" | "serve" | "preview"))
        }
        "next" | "astro" | "nuxt" | "svelte-kit" | "wrangler" | "fastapi" => {
            matches!(sub1, "dev" | "start" | "preview")
        }
        "hugo" | "jekyll" | "mkdocs" | "trunk" | "middleman" | "zola" | "mdbook" | "webpack" => {
            matches!(sub1, "s" | "serve" | "server")
        }
        "gatsby" => matches!(sub1, "develop" | "serve"),
        "flask" => sub1 == "run",
        "mix" => matches!(sub1, "phx.server" | "phoenix.server"),
        "php" => (sub1 == "artisan" && sub2 == "serve") || sub1 == "-S",
        "caddy" => matches!(sub1, "run" | "file-server"),
        "dotnet" => sub1 == "watch",
        "make" | "just" => matches!(sub1, "dev" | "serve" | "server" | "start"),
        c if c.starts_with("python") => {
            rest.iter().any(|&a| a == "runserver" || a == "http.server")
        }
        _ => false,
    }
}

/// Extracts the first `http://localhost:<port>` or `http://127.0.0.1:<port>` origin from
/// a dev server's captured output (stripping ANSI styling first, e.g. Vite's bold port).
pub(super) fn detect_localhost_origin(output: &[u8]) -> Option<String> {
    let clean = strip_ansi(output);
    for prefix in ["http://localhost:", "http://127.0.0.1:", "http://[::1]:"] {
        if let Some(pos) = clean.find(prefix) {
            let after = &clean[pos + prefix.len()..];
            let port: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            if !port.is_empty() && port.len() <= 5 {
                let host = if prefix.contains("localhost") {
                    "localhost"
                } else {
                    "127.0.0.1"
                };
                return Some(format!("http://{host}:{port}"));
            }
        }
    }
    None
}

fn strip_ansi(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().min(4096));
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && bytes.get(i + 1) == Some(&b'[') {
            i += 2;
            while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

/// Ancestor directories to search for a project's icon, from `cwd` up to the nearest
/// `.git` root (or project marker). Never searches `$HOME` or `/`.
pub(super) fn project_search_dirs(cwd: &Path) -> Option<Vec<PathBuf>> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if cwd == Path::new("/") || home.as_deref() == Some(cwd) {
        return None;
    }

    let mut chain = Vec::new();
    let mut found_git = false;
    let mut found_marker = false;
    for dir in cwd.ancestors() {
        if dir == Path::new("/") || home.as_deref() == Some(dir) {
            break;
        }
        chain.push(dir.to_path_buf());
        if dir.join(".git").exists() {
            found_git = true;
            break;
        }
        if PROJECT_MARKERS.iter().any(|m| dir.join(m).exists()) {
            found_marker = true;
        }
        if chain.len() >= 6 {
            break;
        }
    }

    if !found_git && !found_marker {
        return None;
    }
    Some(chain)
}

/// Looks for a local icon file inside `dir`, preferring high-resolution PNGs over ICOs.
pub(super) fn find_local_icon(dir: &Path) -> Option<PathBuf> {
    for rel in LOCAL_CANDIDATES {
        let candidate = dir.join(rel);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    if let Some(manifest_icon) = find_manifest_icon(dir) {
        return Some(manifest_icon);
    }
    find_appiconset_png(dir)
}

/// Parses a standard web manifest (`site.webmanifest` / `manifest.json`) and returns the
/// largest locally existing PNG icon referenced in `icons[]`.
fn find_manifest_icon(dir: &Path) -> Option<PathBuf> {
    for rel in MANIFEST_CANDIDATES {
        let manifest_path = dir.join(rel);
        let Ok(text) = std::fs::read_to_string(&manifest_path) else {
            continue;
        };
        let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        let Some(icons) = json.get("icons").and_then(|v| v.as_array()) else {
            continue;
        };
        let base_dir = manifest_path.parent().unwrap_or(dir);
        let mut best: Option<(u32, PathBuf)> = None;
        for item in icons {
            let Some(src) = item.get("src").and_then(|v| v.as_str()) else {
                continue;
            };
            let trimmed = src.trim_start_matches('/');
            let lower = trimmed.to_ascii_lowercase();
            if !(lower.ends_with(".png")
                || lower.ends_with(".ico")
                || lower.ends_with(".jpg")
                || lower.ends_with(".jpeg"))
            {
                continue;
            }
            let path = [base_dir.join(trimmed), dir.join(trimmed)]
                .into_iter()
                .find(|p| p.is_file());
            let Some(path) = path else {
                continue;
            };
            let size = item
                .get("sizes")
                .and_then(|v| v.as_str())
                .and_then(|s| s.split('x').next())
                .and_then(|n| n.parse::<u32>().ok())
                .unwrap_or(64);
            if best.as_ref().is_none_or(|(b, _)| size > *b) {
                best = Some((size, path));
            }
        }
        if let Some((_, path)) = best {
            return Some(path);
        }
    }
    None
}

/// Checks common Xcode `AppIcon.appiconset` folders for a PNG icon.
fn find_appiconset_png(dir: &Path) -> Option<PathBuf> {
    for rel in [
        "Assets.xcassets/AppIcon.appiconset",
        "Resources/Assets.xcassets/AppIcon.appiconset",
        "Sources/Assets.xcassets/AppIcon.appiconset",
    ] {
        let folder = dir.join(rel);
        let Ok(entries) = std::fs::read_dir(folder) else {
            continue;
        };
        let mut best: Option<(u64, PathBuf)> = None;
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("png"))
                && let Ok(meta) = entry.metadata()
            {
                let len = meta.len();
                if best.as_ref().is_none_or(|(b, _)| len > *b) {
                    best = Some((len, path));
                }
            }
        }
        if let Some((_, path)) = best {
            return Some(path);
        }
    }
    None
}

/// Discovers a project's live website URL from `.lyn-icon`, `CNAME`, `package.json`, or
/// `Cargo.toml`. Filters out code-hosting URLs (GitHub, GitLab, npm, crates.io).
pub(super) fn find_project_url(dir: &Path) -> Option<String> {
    // 1. Explicit `.lyn-icon` file containing a domain or direct icon URL.
    if let Ok(text) = std::fs::read_to_string(dir.join(".lyn-icon"))
        && let Some(url) = normalize_site_url(&text, true)
    {
        return Some(url);
    }

    // 2. GitHub Pages / Cloudflare Pages `CNAME` file.
    for rel in ["CNAME", "public/CNAME", "docs/CNAME", "website/CNAME"] {
        if let Ok(text) = std::fs::read_to_string(dir.join(rel))
            && let Some(url) = normalize_site_url(&text, false)
        {
            return Some(url);
        }
    }

    // 3. `package.json` `"homepage"`.
    if let Ok(text) = std::fs::read_to_string(dir.join("package.json"))
        && let Ok(json) = serde_json::from_str::<serde_json::Value>(&text)
        && let Some(home) = json.get("homepage").and_then(|v| v.as_str())
        && let Some(url) = normalize_site_url(home, false)
    {
        return Some(url);
    }

    // 4. `Cargo.toml` `homepage`.
    if let Ok(text) = std::fs::read_to_string(dir.join("Cargo.toml"))
        && let Ok(val) = text.parse::<toml::Value>()
        && let Some(home) = val
            .get("package")
            .and_then(|p| p.get("homepage"))
            .and_then(|v| v.as_str())
        && let Some(url) = normalize_site_url(home, false)
    {
        return Some(url);
    }

    None
}

fn normalize_site_url(raw: &str, allow_direct_file: bool) -> Option<String> {
    let line = raw
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))?;
    let url = if line.starts_with("https://") || line.starts_with("http://") {
        line.to_owned()
    } else if line.contains('.') && !line.contains(' ') && !line.contains('/') {
        format!("https://{line}")
    } else {
        return None;
    };
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let host = rest
        .split('/')
        .next()?
        .split(':')
        .next()?
        .to_ascii_lowercase();
    if host.is_empty() || !host.contains('.') {
        return None;
    }
    if !allow_direct_file
        && matches!(
            host.as_str(),
            "github.com"
                | "www.github.com"
                | "gitlab.com"
                | "bitbucket.org"
                | "npmjs.com"
                | "www.npmjs.com"
                | "crates.io"
                | "pypi.org"
                | "rubygems.org"
                | "example.com"
                | "localhost"
        )
    {
        return None;
    }
    let lower = url.to_ascii_lowercase();
    if allow_direct_file
        && (lower.ends_with(".png")
            || lower.ends_with(".ico")
            || lower.ends_with(".jpg")
            || lower.ends_with(".jpeg")
            || lower.ends_with(".icns"))
    {
        return Some(url);
    }
    // Keep only the origin (`https://domain.tld`) so we can probe standard icon paths.
    let scheme_end = url.find("://")? + 3;
    let origin_end = url[scheme_end..]
        .find('/')
        .map_or(url.len(), |i| scheme_end + i);
    Some(url[..origin_end].to_owned())
}

fn fetch_favicon_bytes(url: &str, follow_redirects: bool) -> Option<Vec<u8>> {
    let lower = url.to_ascii_lowercase();
    let candidates: Vec<String> = if lower.ends_with(".png")
        || lower.ends_with(".ico")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
    {
        vec![url.to_owned()]
    } else {
        let base = url.trim_end_matches('/');
        vec![
            format!("{base}/apple-touch-icon.png"),
            format!("{base}/favicon.png"),
            format!("{base}/favicon.ico"),
        ]
    };

    for target in candidates {
        let output = std::process::Command::new("/usr/bin/curl")
            .args([
                if follow_redirects { "-fsSL" } else { "-fsS" },
                "--max-time",
                "3",
                "--max-filesize",
                &MAX_ICON_BYTES.to_string(),
                "-A",
                "Lyn/1.0",
                &target,
            ])
            .output()
            .ok()?;
        if output.status.success() && looks_like_raster_image(&output.stdout) {
            return Some(output.stdout);
        }
    }
    None
}

/// Quick magic-byte check so an HTML 200 error page is never mistaken for an icon.
pub(super) fn looks_like_raster_image(bytes: &[u8]) -> bool {
    if bytes.len() < 12 || bytes.len() > MAX_ICON_BYTES {
        return false;
    }
    // PNG
    bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A])
        // ICO / CUR
        || bytes.starts_with(&[0x00, 0x00, 0x01, 0x00])
        // JPEG
        || bytes.starts_with(&[0xFF, 0xD8, 0xFF])
        // GIF
        || bytes.starts_with(b"GIF8")
        // WEBP
        || (bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"))
        // ICNS
        || bytes.starts_with(b"icns")
}

fn cache_path_for(url: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in url.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    Some(
        PathBuf::from(home)
            .join("Library/Caches/Lyn/favicons")
            .join(format!("{hash:016x}.img")),
    )
}

fn read_cached_favicon(url: &str) -> Option<Vec<u8>> {
    let path = cache_path_for(url)?;
    let meta = std::fs::metadata(&path).ok()?;
    let modified = meta.modified().ok()?;
    if SystemTime::now().duration_since(modified).ok()? > CACHE_TTL {
        return None;
    }
    let bytes = read_bounded(&path).ok()?;
    looks_like_raster_image(&bytes).then_some(bytes)
}

fn write_cached_favicon(url: &str, bytes: &[u8]) {
    let Some(path) = cache_path_for(url) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, bytes);
}

fn read_bounded(path: &Path) -> std::io::Result<Vec<u8>> {
    let meta = std::fs::metadata(path)?;
    if meta.len() as usize > MAX_ICON_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "icon too large",
        ));
    }
    std::fs::read(path)
}

/// Decodes raw icon bytes via macOS and picks the right UV crop + tile background:
/// - Full-bleed square favicons (`apple-touch-icon.png`, opaque `favicon.ico`): full UV
///   and edge-sampled background.
/// - macOS-style squircle icons (`assets/icon.png` with transparent outer margin):
///   `ICON_BODY_UV` crop and inner-edge background.
/// - Transparent cutout emblems: full UV on a contrasting dark or light backdrop computed
///   from the emblem's average luminance.
fn decode_project_icon(ctx: &egui::Context, id: &str, bytes: &[u8]) -> Option<CachedIcon> {
    if !looks_like_raster_image(bytes) {
        return None;
    }
    let pixels = crate::menu::decode_image(bytes, ICON_PIXELS, ICON_PIXELS)?;
    let (background, uv) = classify_project_icon(&pixels, ICON_PIXELS);
    Some(CachedIcon {
        texture: ctx.load_texture(
            format!("project-icon-{id}"),
            egui::ColorImage::from_rgba_premultiplied([ICON_PIXELS; 2], &pixels),
            egui::TextureOptions::LINEAR,
        ),
        background,
        uv,
    })
}

pub(super) fn classify_project_icon(pixels: &[u8], side: usize) -> (egui::Color32, egui::Rect) {
    let at = |x: f32, y: f32| {
        let (x, y) = ((x * side as f32) as usize, (y * side as f32) as usize);
        let i = (y.min(side - 1) * side + x.min(side - 1)) * 4;
        (pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3])
    };
    let full_uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));

    // 1. Full-bleed square icon: all four outer edges and corners are opaque.
    let outer_edges = [at(0.04, 0.5), at(0.5, 0.04), at(0.96, 0.5), at(0.5, 0.96)];
    let outer_corners = [
        at(0.06, 0.06),
        at(0.94, 0.06),
        at(0.06, 0.94),
        at(0.94, 0.94),
    ];
    if outer_edges.iter().all(|&(_, _, _, a)| a > 200)
        && outer_corners.iter().all(|&(_, _, _, a)| a > 200)
    {
        let (r, g, b, _) = outer_edges[0];
        return (egui::Color32::from_rgb(r, g, b), full_uv);
    }

    // 2. macOS squircle icon with ~10% transparent outer margin: all four inner edges
    //    AND all four inner corners are opaque (shaped cutout logos like a camera or
    //    wordmark have transparent corners and fall through to #3).
    let inner_edges = [at(0.16, 0.5), at(0.5, 0.16), at(0.84, 0.5), at(0.5, 0.84)];
    let inner_corners = [
        at(0.20, 0.20),
        at(0.80, 0.20),
        at(0.20, 0.80),
        at(0.80, 0.80),
    ];
    if inner_edges.iter().all(|&(_, _, _, a)| a > 200)
        && inner_corners.iter().all(|&(_, _, _, a)| a > 200)
    {
        let (r, g, b, _) = inner_edges[0];
        return (egui::Color32::from_rgb(r, g, b), ICON_BODY_UV);
    }

    // 3. Transparent cutout emblem: sit on a clean white tile for dark or saturated
    //    brand marks (matching browser tabs), or a dark slate tile for very bright/white
    //    marks so they stay high-contrast.
    let mut luma_sum = 0.0_f64;
    let mut weight_sum = 0.0_f64;
    for chunk in pixels.as_chunks::<4>().0 {
        let a = chunk[3];
        if a > 64 {
            let af = a as f64 / 255.0;
            let r = (chunk[0] as f64 / af).min(255.0);
            let g = (chunk[1] as f64 / af).min(255.0);
            let b = (chunk[2] as f64 / af).min(255.0);
            luma_sum += (0.2126 * r + 0.7152 * g + 0.0722 * b) * af;
            weight_sum += af;
        }
    }
    let avg_luma = if weight_sum > 0.0 {
        luma_sum / weight_sum
    } else {
        128.0
    };
    let bg = if avg_luma > 185.0 {
        egui::Color32::from_rgb(30, 34, 42)
    } else {
        egui::Color32::from_rgb(248, 250, 252)
    };
    (bg, full_uv)
}
