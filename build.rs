use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=native/Settings.swift");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=native/CommandPalette.swift");
    println!("cargo:rerun-if-changed=native/TabEditor.swift");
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
    let status = Command::new("xcrun")
        .args([
            "swiftc",
            "-swift-version",
            "5",
            "-O",
            "-emit-library",
            "-module-name",
            "LynSettings",
            "-target",
            &format!("{arch}-apple-macosx12.0"),
            "-Xlinker",
            "-install_name",
            "-Xlinker",
            "@rpath/libLynSettings.dylib",
            "native/Settings.swift",
            "native/CommandPalette.swift",
            "native/TabEditor.swift",
            "-o",
        ])
        .arg(&library)
        .status()
        .expect("Native Settings requires Xcode with the macOS 26 SDK or newer");
    assert!(status.success(), "SwiftUI Settings compilation failed");
    // A predictable build artifact for the bundler; Cargo still owns the source output.
    let profile_dir = out.ancestors().nth(3).unwrap();
    std::fs::copy(&library, profile_dir.join("libLynSettings.dylib")).unwrap();
    println!("cargo:rustc-env=LYN_SETTINGS_LIBRARY={}", library.display());
}
