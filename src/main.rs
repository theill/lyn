mod app;
mod cell_graphics;
mod layout;
mod menu;
mod native_settings;
mod render;
mod tab_style;
mod workspace;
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
                    "Lyn — a quiet, quick terminal for macOS\n\nUsage: lyn [--directory PATH]\n\n⌘T New tab    ⌘D Split    ⌘P Commands    ⌘, Preferences"
                );
                return Ok(());
            }
            "--directory" => {
                let Some(path) = args.next() else {
                    eprintln!("Lyn: --directory requires a path");
                    std::process::exit(2);
                };
                cwd = Some(std::path::PathBuf::from(path));
            }
            _ => {
                eprintln!("Lyn: unknown argument {arg:?}; use --help");
                std::process::exit(2);
            }
        }
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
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
    eframe::run_native(
        "Lyn",
        options,
        Box::new(move |cc| Ok(Box::new(app::LynApp::new(cc, cwd)))),
    )
}
