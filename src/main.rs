mod app;
mod cell_graphics;
mod documents;
mod driver;
mod layout;
mod menu;
mod native_settings;
#[cfg(debug_assertions)]
mod offscreen;
mod png;
mod render;
mod tab_style;
mod updater;
mod workspace;
mod workspace_file;
use eframe::egui;
fn main() -> eframe::Result {
    let mut cwd = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" | "-V" => {
                println!("Lyn {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" | "-h" => {
                println!(
                    "Lyn — a quiet, quick terminal for macOS\n\nUsage: lyn [--directory PATH] [FILE.lyn-workspace …]\n\n⌘T New tab    ⌘D Split    ⌘P Commands    ⌘, Preferences"
                );
                return Ok(());
            }
            path if path.ends_with(".lyn-workspace") => {
                documents::enqueue(std::path::PathBuf::from(path));
            }
            "--directory" => {
                let Some(path) = args.next() else {
                    eprintln!("Lyn: --directory requires a path");
                    std::process::exit(2);
                };
                cwd = Some(std::path::PathBuf::from(path));
            }
            // macOS's own `-Name value` arguments, such as `-AppleLanguages '(ja)'`, which
            // CoreFoundation reads by itself.
            name if name.len() > 2
                && name.starts_with('-')
                && name[1..].starts_with(|c: char| c.is_ascii_uppercase()) =>
            {
                args.next();
            }
            _ => {
                eprintln!("Lyn: unknown argument {arg:?}; use --help");
                std::process::exit(2);
            }
        }
    }
    #[allow(unused_mut)]
    let mut viewport = egui::ViewportBuilder::default();
    // Debug builds: LYN_OFFSCREEN=1 opens the window off every display, for recording demos.
    #[cfg(debug_assertions)]
    if let Some(position) = offscreen::position() {
        viewport = viewport.with_position(position);
    }
    let options = eframe::NativeOptions {
        viewport: viewport
            .with_title("Lyn")
            .with_app_id("dk.lyn.terminal")
            // Preserve the bundled Lyn.icns in the Dock and Command-Tab.
            // Leaving this unset makes eframe install its default "E" at runtime.
            .with_icon(egui::IconData::default())
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([680.0, 400.0])
            .with_fullsize_content_view(true)
            .with_title_shown(false)
            .with_titlebar_shown(false),
        renderer: eframe::Renderer::Wgpu,
        vsync: true,
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration {
            desired_maximum_frame_latency: Some(1),
            ..Default::default()
        },
        ..Default::default()
    };
    // Before the event loop: the file a Finder launch was for arrives while it starts.
    if let Err(error) = documents::listen() {
        eprintln!("Lyn: workspace files can't be opened: {error}");
    }
    eframe::run_native(
        "Lyn",
        options,
        Box::new(move |cc| Ok(Box::new(app::LynApp::new(cc, cwd)))),
    )
}
