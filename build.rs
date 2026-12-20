use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=native/Settings.swift");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=native/CommandPalette.swift");
    println!("cargo:rerun-if-changed=native/TabEditor.swift");
    println!("cargo:rerun-if-changed=native/OutputViewer.swift");
    println!("cargo:rerun-if-changed=native/Menu.swift");
    println!("cargo:rerun-if-changed=native/ProgramIcons.swift");
    // The Developer ID team release builds are signed by; lyn-host then accepts only
    // processes signed by it. Empty for development builds.
    println!("cargo:rerun-if-env-changed=LYN_TEAM_ID");
    println!(
        "cargo:rustc-env=LYN_TEAM_ID={}",
        env::var("LYN_TEAM_ID").unwrap_or_default()
    );
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let library = out.join("libLynSettings.dylib");
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "aarch64" => "arm64",
        "x86_64" => "x86_64",
        other => panic!("Unsupported macOS architecture: {other}"),
    };
    let compile = |library: &PathBuf, sources: &[&str], what: &str| {
        let status = Command::new("xcrun")
            .args([
                "swiftc",
                "-swift-version",
                "5",
                "-O",
                "-emit-library",
                "-module-name",
                what,
                "-target",
                &format!("{arch}-apple-macosx12.0"),
                "-Xlinker",
                "-install_name",
                "-Xlinker",
                &format!("@rpath/{}", library.file_name().unwrap().to_string_lossy()),
            ])
            .args(sources)
            .arg("-o")
            .arg(library)
            .status()
            .expect("Native Settings requires Xcode with the macOS 26 SDK or newer");
        assert!(status.success(), "{what} compilation failed");
        // A predictable build artifact for the bundler; Cargo still owns the source output.
        let profile_dir = out.ancestors().nth(3).unwrap();
        std::fs::copy(library, profile_dir.join(library.file_name().unwrap())).unwrap();
    };
    compile(
        &library,
        &[
            "native/Settings.swift",
            "native/CommandPalette.swift",
            "native/TabEditor.swift",
            "native/OutputViewer.swift",
        ],
        "LynSettings",
    );
    println!("cargo:rustc-env=LYN_SETTINGS_LIBRARY={}", library.display());
    // The menu bar loads at startup, so it is AppKit only and kept out of the SwiftUI library.
    let menu = out.join("libLynMenu.dylib");
    compile(
        &menu,
        &["native/Menu.swift", "native/ProgramIcons.swift"],
        "LynMenu",
    );
    println!("cargo:rustc-env=LYN_MENU_LIBRARY={}", menu.display());
}
