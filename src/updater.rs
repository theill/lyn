//! Lyn › Check for Updates…: asks GitHub for the newest release only when you choose
//! it, and installs it on your OK. Lyn makes no other network requests.
//!
//! An update is downloaded, unpacked and checked before anything changes: it must be
//! signed by Lyn's Developer ID team and accepted by Gatekeeper. Then it takes the
//! running copy's place and Lyn restarts. Shells live in `lyn-host`, so they keep
//! running through the restart.

use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{self, Receiver},
    thread,
};

const LATEST: &str = "https://api.github.com/repos/theill/lyn/releases/latest";
const ASSET: &str = "Lyn-macOS.zip";
/// The Developer ID team every Lyn release is signed by, and Lyn's bundle id.
const TEAM: &str = "BK5FDQ253F";
const BUNDLE_ID: &str = "dk.lyn.terminal";

/// The code-signing requirement an update must meet: anchored at Apple, Lyn's bundle
/// id, and a leaf certificate issued to Lyn's team.
fn requirement() -> String {
    format!(
        "--test-requirement==anchor apple generic and identifier \"{BUNDLE_ID}\" and certificate leaf[subject.OU] = \"{TEAM}\""
    )
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub download: String,
}

/// The newest release if it is newer than this Lyn, `None` if this is the newest.
pub fn check() -> Receiver<Result<Option<Release>, String>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ =
            tx.send(latest().map(|release| {
                newer(&release.version, env!("CARGO_PKG_VERSION")).then_some(release)
            }));
    });
    rx
}

fn latest() -> Result<Release, String> {
    let output = Command::new("/usr/bin/curl")
        .args([
            "-fsSL",
            "--max-time",
            "20",
            "-H",
            "Accept: application/vnd.github+json",
        ])
        .arg(LATEST)
        .output()
        .map_err(|e| format!("can't run curl: {e}"))?;
    if output.status.success() {
        return parse_release(&output.stdout);
    }
    // A private repository answers only someone signed in: ask through the GitHub CLI.
    if let Some(gh) = gh() {
        let output = Command::new(&gh)
            .args(["api", "repos/theill/lyn/releases/latest"])
            .output()
            .map_err(|e| format!("can't run gh: {e}"))?;
        if output.status.success() {
            return parse_release(&output.stdout);
        }
    }
    Err(lyn::i18n::t("GitHub didn't answer. Check your connection and try again.").into())
}

/// The GitHub CLI, where Homebrew or its installer puts it.
fn gh() -> Option<PathBuf> {
    ["/opt/homebrew/bin/gh", "/usr/local/bin/gh"]
        .into_iter()
        .map(PathBuf::from)
        .find(|p| p.exists())
}

fn parse_release(json: &[u8]) -> Result<Release, String> {
    let value: serde_json::Value =
        serde_json::from_slice(json).map_err(|e| format!("GitHub's answer didn't read: {e}"))?;
    let version = value["tag_name"]
        .as_str()
        .ok_or("the release has no version")?
        .trim_start_matches('v')
        .to_owned();
    let download = value["assets"]
        .as_array()
        .and_then(|assets| {
            assets
                .iter()
                .find(|a| a["name"] == ASSET)?
                .get("browser_download_url")?
                .as_str()
        })
        .ok_or("the release has no Lyn-macOS.zip")?
        .to_owned();
    if !download.starts_with("https://github.com/") {
        return Err(lyn::i18n::t("the download isn't on github.com").into());
    }
    Ok(Release { version, download })
}

/// Whether `candidate` is a later version than `current` (dotted numbers).
pub fn newer(candidate: &str, current: &str) -> bool {
    let parts = |v: &str| -> Vec<u64> {
        v.split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .map(|p| p.parse().unwrap_or(0))
            .collect()
    };
    parts(candidate) > parts(current)
}

/// Downloads and checks `release`, then puts it where this Lyn is. On success Lyn should
/// quit and the new copy opens by itself.
pub fn install(release: Release) -> Receiver<Result<(), String>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(download_and_replace(&release));
    });
    rx
}

fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("can't run {program}: {e}"))?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned()
        + &String::from_utf8_lossy(&output.stderr);
    if output.status.success() {
        Ok(text)
    } else {
        Err(format!("{program} failed: {}", text.trim()))
    }
}

fn download_and_replace(release: &Release) -> Result<(), String> {
    let current = running_bundle().ok_or(lyn::i18n::t("Lyn isn't running from an app bundle"))?;
    let work = std::env::temp_dir().join(format!("lyn-update-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let zip = work.join(ASSET);
    let zip_text = zip.to_string_lossy().into_owned();
    let downloaded = run(
        "/usr/bin/curl",
        &[
            "-fsSL",
            "--max-time",
            "300",
            "-o",
            &zip_text,
            &release.download,
        ],
    );
    if downloaded.is_err() {
        // From a private repository, through the GitHub CLI.
        let gh = gh().ok_or(lyn::i18n::t("the download failed"))?;
        run(
            &gh.to_string_lossy(),
            &[
                "release",
                "download",
                &format!("v{}", release.version),
                "--repo",
                "theill/lyn",
                "--pattern",
                ASSET,
                "--dir",
                &work.to_string_lossy(),
                "--clobber",
            ],
        )?;
    }
    let unpacked = work.join("unpacked");
    run(
        "/usr/bin/ditto",
        &["-x", "-k", &zip_text, &unpacked.to_string_lossy()],
    )?;
    let new = unpacked.join("Lyn.app");
    let new_text = new.to_string_lossy().into_owned();
    // Signed by Lyn's Developer ID team for Lyn's bundle id, intact, and notarized.
    // codesign checks the requirement itself, so nothing is read from its text output.
    run(
        "/usr/bin/codesign",
        &["--verify", "--deep", "--strict", &requirement(), &new_text],
    )
    .map_err(|_| lyn::i18n::t("the download isn't signed by Lyn's developer").to_owned())?;
    run(
        "/usr/sbin/spctl",
        &["--assess", "--type", "execute", &new_text],
    )?;
    // Swap it in beside the running copy, then out with the old one.
    let incoming = current.with_extension("app.new");
    let outgoing = current.with_extension("app.old");
    let _ = std::fs::remove_dir_all(&incoming);
    run("/usr/bin/ditto", &[&new_text, &incoming.to_string_lossy()])?;
    std::fs::rename(&current, &outgoing).map_err(|e| format!("can't move Lyn aside: {e}"))?;
    if let Err(error) = std::fs::rename(&incoming, &current) {
        let _ = std::fs::rename(&outgoing, &current);
        return Err(format!("can't put the new Lyn in place: {error}"));
    }
    let _ = std::fs::remove_dir_all(&outgoing);
    let _ = std::fs::remove_dir_all(&work);
    // Open the new copy once this one has quit.
    reopen_after_exit(&current)
}

/// Opens `bundle` once this process has exited: after an update, or to switch language.
pub fn reopen_after_exit(bundle: &Path) -> Result<(), String> {
    Command::new("/bin/sh")
        .args([
            "-c",
            &format!(
                "while kill -0 {} 2>/dev/null; do sleep 0.2; done; open {}",
                std::process::id(),
                shell_quote(bundle)
            ),
        ])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Opens this Lyn again after it quits; nothing when it isn't running from an app bundle.
pub fn restart_after_exit() {
    if let Some(bundle) = running_bundle()
        && let Err(error) = reopen_after_exit(&bundle)
    {
        eprintln!("Lyn: can't reopen after quitting: {error}");
    }
}

/// The .app this Lyn runs from, such as /Applications/Lyn.app.
fn running_bundle() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .ancestors()
        .find(|p| p.extension().is_some_and(|e| e == "app"))
        .map(Path::to_path_buf)
}

fn shell_quote(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        assert!(newer("0.4.0", "0.3.0"));
        assert!(newer("0.10.0", "0.9.9"));
        assert!(newer("1.0", "0.99.1"));
        assert!(!newer("0.3.0", "0.3.0"));
        assert!(!newer("0.2.9", "0.3.0"));
    }

    #[test]
    fn a_release_needs_its_zip_on_github() {
        let json = br#"{"tag_name":"v0.4.0","assets":[{"name":"Lyn-macOS.zip","browser_download_url":"https://github.com/theill/lyn/releases/download/v0.4.0/Lyn-macOS.zip"}]}"#;
        assert_eq!(
            parse_release(json).unwrap(),
            Release {
                version: "0.4.0".into(),
                download: "https://github.com/theill/lyn/releases/download/v0.4.0/Lyn-macOS.zip"
                    .into()
            }
        );
        assert!(parse_release(br#"{"tag_name":"v1","assets":[]}"#).is_err());
        assert!(
            parse_release(br#"{"tag_name":"v1","assets":[{"name":"Lyn-macOS.zip","browser_download_url":"https://example.com/x.zip"}]}"#)
                .is_err()
        );
    }

    #[test]
    fn updates_must_meet_a_signing_requirement_not_a_text_match() {
        assert_eq!(
            requirement(),
            "--test-requirement==anchor apple generic and identifier \"dk.lyn.terminal\" and certificate leaf[subject.OU] = \"BK5FDQ253F\""
        );
    }

    #[test]
    fn paths_are_quoted_for_the_shell() {
        assert_eq!(
            shell_quote(Path::new("/A pp/Ly'n.app")),
            "'/A pp/Ly'\\''n.app'"
        );
    }
}
