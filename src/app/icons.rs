//! Program icons: what a pane is called, its real icon, and the stacks of tiles
//! drawn in tabs and pane headers.

use super::*;

/// How a pane names itself in its header and its tab: the program in the foreground,
/// or the shell and its folder while it waits at the prompt.
pub(super) struct PaneLabel {
    pub(super) name: String,
    pub(super) detail: String,
    /// The program whose real icon to show; `None` at the shell prompt.
    pub(super) program: Option<String>,
    /// The pane's current working directory, used for project/site icon lookup.
    pub(super) cwd: String,
    /// Whether the running command is a project dev server (prefers the project's icon).
    pub(super) dev_server: bool,
    /// Live `http://localhost:<port>` origin observed in a running dev server's output.
    pub(super) localhost: Option<String>,
}
/// Icons are rasterised at this many pixels a side and drawn at 18 points.
pub(super) const ICON_PIXELS: usize = 64;
/// A program's real icon, ready to draw: its texture, the color around its artwork
/// (which fills the rest of the wide tile so the whole icon shows uncropped), and the
/// UV region to sample (cropped inside macOS margins for app icons, full for vector badges).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Icon {
    pub(super) texture: egui::TextureId,
    pub(super) background: egui::Color32,
    pub(super) uv: egui::Rect,
}
/// Cached texture handle and metadata for a resolved program icon.
#[derive(Clone)]
pub(super) struct CachedIcon {
    pub(super) texture: egui::TextureHandle,
    pub(super) background: egui::Color32,
    pub(super) uv: egui::Rect,
}
/// The color an icon's artwork sits on, read from just inside the left and top edges of
/// its body (macOS icons keep about a tenth of their size as margin).
pub(super) fn icon_background(pixels: &[u8], side: usize) -> egui::Color32 {
    let at = |x: f32, y: f32| {
        let (x, y) = ((x * side as f32) as usize, (y * side as f32) as usize);
        let i = (y * side + x) * 4;
        (pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3])
    };
    [at(0.14, 0.5), at(0.5, 0.14), at(0.86, 0.5)]
        .into_iter()
        .max_by_key(|&(_, _, _, a)| a)
        .filter(|&(_, _, _, a)| a > 200)
        .map(|(r, g, b, _)| egui::Color32::from_rgb(r, g, b))
        .unwrap_or(egui::Color32::from_gray(40))
}
/// The icon to draw for `pane`:
/// - At the shell prompt: the project's own site/app icon (or `>_` outside projects).
/// - Running a dev server (`rails s`, `bin/dev`, `npm run dev`, `vite`, …): the project's
///   site icon first, falling back to the runtime's icon.
/// - Running any other command: the program's real/built-in icon first, falling back to
///   the project's icon for unknown local scripts, then `>_`.
pub(super) fn icon_texture(
    icons: &mut HashMap<String, Option<CachedIcon>>,
    project_icons: &mut project_icon::ProjectIcons,
    ctx: &egui::Context,
    pane: &Pane,
    label: &PaneLabel,
) -> Option<Icon> {
    // Before the native library loads, ask again next frame instead of remembering
    // that this program has no icon.
    if !crate::menu::icons_ready() {
        return None;
    }

    let Some(program) = label.program.as_ref() else {
        return project_icons.icon_for(ctx, &label.cwd, None);
    };

    if label.dev_server
        && let Some(project) =
            project_icons.icon_for(ctx, &label.cwd, label.localhost.as_deref())
    {
        return Some(project);
    }

    let found = icons
        .entry(program.clone())
        .or_insert_with(|| {
            let path = pane
                .session
                .foreground_executable()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            let (pixels, background, uv) =
                match crate::menu::program_icon(program, &path, ICON_PIXELS)? {
                    crate::menu::ProgramIconData::Image(pixels) => {
                        let bg = icon_background(&pixels, ICON_PIXELS);
                        (pixels, bg, ICON_BODY_UV)
                    }
                    crate::menu::ProgramIconData::Badge { pixels, background } => (
                        pixels,
                        egui::Color32::from_rgb(background[0], background[1], background[2]),
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    ),
                };
            Some(CachedIcon {
                texture: ctx.load_texture(
                    format!("program-icon-{program}"),
                    egui::ColorImage::from_rgba_premultiplied([ICON_PIXELS; 2], &pixels),
                    egui::TextureOptions::LINEAR,
                ),
                background,
                uv,
            })
        })
        .as_ref()
        .map(|cached| Icon {
            texture: cached.texture.id(),
            background: cached.background,
            uv: cached.uv,
        });

    found.or_else(|| project_icons.icon_for(ctx, &label.cwd, None))
}
/// The program a command line runs: `FOO=1 sudo /usr/bin/vim x` is `vim`,
/// `bundle exec rails s` is `rails`, and `uv run pytest` is `pytest`.
pub(super) fn program(command: &str) -> Option<&str> {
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
            "sudo"
                | "doas"
                | "exec"
                | "env"
                | "command"
                | "time"
                | "nohup"
                | "nice"
                | "caffeinate"
                | "rlwrap"
        ) {
            i += 1;
            // Skip wrapper flags like `sudo -E` or `env -u FOO` before the real command.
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
    let first = *tokens.get(i)?;
    let name = first.rsplit('/').next().unwrap_or(first);
    if name.is_empty() {
        return None;
    }
    // Unwrap runner subcommands (`bundle exec rails`, `uv run pytest`, `npx vite`, etc.)
    // when a concrete target program follows; otherwise keep the runner itself.
    let target_start = match (name, tokens.get(i + 1).copied()) {
        ("bundle" | "bundler" | "rbenv" | "mise", Some("exec"))
        | ("uv" | "poetry" | "pipx" | "pipenv" | "pdm" | "hatch", Some("run"))
        | ("rvm", Some("do")) => Some(i + 2),
        ("npx" | "pnpx" | "bunx" | "uvx", Some(_)) => Some(i + 1),
        _ => None,
    };
    if let Some(mut j) = target_start {
        while j < tokens.len() {
            let tok = tokens[j];
            if tok == "--" {
                j += 1;
                break;
            }
            if tok.starts_with('-') {
                j += 1;
                continue;
            }
            break;
        }
        if let Some(sub) = tokens.get(j) {
            let sub_name = sub.rsplit('/').next().unwrap_or(sub);
            if !sub_name.is_empty() && !sub_name.starts_with('-') {
                return Some(sub_name);
            }
        }
    }
    Some(name)
}
pub(super) fn pane_label(pane: &Pane, shell: &str) -> PaneLabel {
    let meta = pane.session.metadata.lock();
    let cwd = meta.cwd.clone();
    if pane.git_repo.is_some() {
        return PaneLabel {
            name: "git".into(),
            detail: folder(&cwd),
            program: Some("git".into()),
            cwd,
            dev_server: false,
            localhost: None,
        };
    }
    let active_cmd = meta.commands.back().filter(|c| c.duration.is_none());
    let running = active_cmd.and_then(|c| {
        program(&c.command).map(str::to_owned).or_else(|| {
            // A shell that marks commands without their text (OSC 133 from fish,
            // say): the kernel knows which program is in the foreground.
            pane.session
                .foreground_executable()
                .and_then(|path| path.file_name().map(|n| n.to_string_lossy().into_owned()))
                .filter(|name| name != shell)
        })
    });
    match running {
        Some(name) => {
            let dev_server = active_cmd.is_some_and(|c| project_icon::is_dev_server(&c.command));
            let localhost = if dev_server {
                active_cmd.and_then(|c| project_icon::detect_localhost_origin(&c.output))
            } else {
                None
            };
            PaneLabel {
                name: if name == "claude" {
                    "Claude Code".into()
                } else {
                    name.clone()
                },
                detail: String::new(),
                program: Some(name),
                cwd,
                dev_server,
                localhost,
            }
        }
        None => PaneLabel {
            name: shell.into(),
            detail: short_path(&cwd),
            program: None,
            cwd,
            dev_server: false,
            localhost: None,
        },
    }
}
/// The body of a macOS app icon, inside the margin of about a tenth it keeps around
/// its artwork.
pub(super) const ICON_BODY_UV: egui::Rect = egui::Rect {
    min: egui::pos2(0.1, 0.1),
    max: egui::pos2(0.9, 0.9),
};
/// One card of an icon stack as it is drawn this frame.
#[derive(Clone, Copy, Debug)]
pub(super) struct Card {
    pub(super) icon: Option<Icon>,
    /// 0 in front, 1 behind it, and so on; fractional while the card moves.
    pub(super) depth: f32,
    /// Raised a little while it travels, like a card being picked up.
    pub(super) lift: f32,
    pub(super) alpha: f32,
}
/// A tab's icon stack between frames: where each pane's card is drawn.
#[derive(Default)]
pub(super) struct Stack {
    pub(super) depths: HashMap<u64, f32>,
}
/// One rounded tile as an anti-aliased mesh that can be rotated, shaded top to bottom
/// and filled with a texture: the building block of the icon stack.
pub(super) struct Tile {
    pub(super) center: egui::Pos2,
    pub(super) size: Vec2,
    pub(super) radius: f32,
    pub(super) angle: f32,
    /// Vertex colors at the top and bottom edge; multiplied with the texture, if any.
    pub(super) top: egui::Color32,
    pub(super) bottom: egui::Color32,
    /// How far the edge fades out, in points: a hairline for crisp edges, a few points
    /// for a soft shadow.
    pub(super) feather: f32,
    pub(super) texture: Option<(egui::TextureId, egui::Rect)>,
}
impl Tile {
    pub(super) fn paint(&self, painter: &egui::Painter) {
        let segments = 6;
        let (w, h) = (self.size.x / 2.0, self.size.y / 2.0);
        let r = self.radius.min(w).min(h).max(0.0);
        let rot = egui::emath::Rot2::from_angle(self.angle);
        // The outline, corner by corner, with each point's outward normal.
        let mut outline: Vec<(Vec2, Vec2)> = Vec::with_capacity(4 * (segments + 1));
        for (corner, start) in [
            (Vec2::new(w - r, -h + r), -std::f32::consts::FRAC_PI_2),
            (Vec2::new(w - r, h - r), 0.0),
            (Vec2::new(-w + r, h - r), std::f32::consts::FRAC_PI_2),
            (Vec2::new(-w + r, -h + r), std::f32::consts::PI),
        ] {
            for step in 0..=segments {
                let normal = Vec2::angled(
                    start + std::f32::consts::FRAC_PI_2 * step as f32 / segments as f32,
                );
                outline.push((corner + normal * r, normal));
            }
        }
        let (texture, uv) = self.texture.unwrap_or((
            egui::TextureId::default(),
            egui::Rect::from_min_size(egui::epaint::WHITE_UV, Vec2::ZERO),
        ));
        let shade = |local: Vec2| {
            let t = ((local.y + h) / self.size.y).clamp(0.0, 1.0);
            self.top.lerp_to_gamma(self.bottom, t)
        };
        let uv_at = |local: Vec2| uv.min + ((local + Vec2::new(w, h)) / self.size) * uv.size();
        let place = |local: Vec2| self.center + rot * local;
        let mut mesh = egui::Mesh::with_texture(texture);
        mesh.vertices.push(egui::epaint::Vertex {
            pos: self.center,
            uv: uv_at(Vec2::ZERO),
            color: shade(Vec2::ZERO),
        });
        let half = self.feather / 2.0;
        for (point, normal) in &outline {
            let inner = *point - *normal * half;
            let outer = *point + *normal * half;
            mesh.vertices.push(egui::epaint::Vertex {
                pos: place(inner),
                uv: uv_at(inner),
                color: shade(inner),
            });
            mesh.vertices.push(egui::epaint::Vertex {
                pos: place(outer),
                uv: uv_at(outer),
                color: egui::Color32::TRANSPARENT,
            });
        }
        let n = outline.len() as u32;
        for i in 0..n {
            let j = (i + 1) % n;
            let (inner_i, outer_i, inner_j, outer_j) = (1 + 2 * i, 2 + 2 * i, 1 + 2 * j, 2 + 2 * j);
            mesh.add_triangle(0, inner_i, inner_j);
            mesh.add_triangle(inner_i, outer_i, inner_j);
            mesh.add_triangle(outer_i, outer_j, inner_j);
        }
        painter.add(mesh);
    }
}
/// A stack of tiles, one per pane: depth 0 is the focused pane, in front, and each
/// following card is the next pane to the right. A card is the program's real icon,
/// whole, on its own background color, or a terminal tile when it has none.
///
/// Each tile sits on a light rim with a soft shadow under it and a gloss over its top
/// half. The cards behind fan out to the right: each a little smaller, turned a little
/// further and a little darker than the one in front, so the stack reads as depth.
/// `spread` widens that fan for a moment when the tab is selected; `pop` swells the
/// front card (1.0 leaves it as it is).
pub(super) fn program_icon(
    painter: &egui::Painter,
    left_center: egui::Pos2,
    cards: &[Card],
    spread: f32,
    pop: f32,
    ink: egui::Color32,
    paper: egui::Color32,
) {
    let front = egui::Rect::from_min_size(left_center - Vec2::new(0.0, TAB_ICON.y / 2.0), TAB_ICON);
    let dark_paper = {
        let [r, g, b, _] = paper.to_array();
        0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32 <= 140.0
    };
    let rim = if dark_paper {
        mix(paper, egui::Color32::WHITE, 0.13)
    } else {
        egui::Color32::WHITE
    };
    let stacked = cards.len() > 1;
    let mut order: Vec<&Card> = cards.iter().collect();
    order.sort_by(|a, b| b.depth.total_cmp(&a.depth));
    for card in order {
        let depth = card.depth.max(0.0);
        let fade = |color: egui::Color32| color.gamma_multiply(card.alpha);
        let swell = 1.0 + (pop - 1.0) * (1.0 - depth).clamp(0.0, 1.0);
        let scale = (1.0 - 0.09 * depth) * swell;
        let size = TAB_ICON * scale;
        // Right edges step out by TAB_ICON_STEP, so each card behind shows a sliver.
        let center = egui::pos2(
            front.right() - (TAB_ICON.x * (swell - 1.0)) / 2.0 + TAB_ICON_STEP * depth * spread
                - size.x / 2.0,
            front.center().y + 0.4 * depth + card.lift,
        );
        // A slight lean in front, falling further away card by card.
        let angle = if stacked {
            (-2.5 + (5.5 * depth + 1.5 * depth * depth) * spread).to_radians()
        } else {
            0.0
        };
        let dim = 1.0 - 0.16 * depth;
        let darken = |color: egui::Color32| mix(color, egui::Color32::BLACK, 1.0 - dim);
        let radius = 4.0 * scale;
        let rim_width = if dark_paper { 0.8 } else { 1.1 };
        // Shadow: the tile's shape, a little lower, blurred by a wide feather.
        Tile {
            center: center + Vec2::new(0.0, 1.0 + card.lift.abs() * 0.5),
            size: size + Vec2::splat(1.0),
            radius: radius + 0.5,
            angle,
            top: fade(egui::Color32::from_black_alpha(if dark_paper {
                90
            } else {
                46
            })),
            bottom: fade(egui::Color32::from_black_alpha(if dark_paper {
                110
            } else {
                64
            })),
            feather: 3.0 + card.lift.abs(),
            texture: None,
        }
        .paint(painter);
        // Rim.
        Tile {
            center,
            size: size + Vec2::splat(2.0 * rim_width),
            radius: radius + rim_width,
            angle,
            top: fade(rim),
            bottom: fade(mix(rim, egui::Color32::BLACK, 0.06)),
            feather: 0.6,
            texture: None,
        }
        .paint(painter);
        // Body, lit from above: the icon's own background, or the terminal tile.
        let base = darken(card.icon.map_or(ink, |icon| icon.background));
        Tile {
            center,
            size,
            radius,
            angle,
            top: fade(mix(base, egui::Color32::WHITE, 0.12)),
            bottom: fade(base),
            feather: 0.6,
            texture: None,
        }
        .paint(painter);
        // The whole icon, scaled to the tile's height so nothing is cut off.
        if let Some(icon) = card.icon {
            Tile {
                center,
                size: Vec2::splat(size.y),
                radius: radius * 0.8,
                angle,
                top: fade(egui::Color32::from_gray((255.0 * dim) as u8)),
                bottom: fade(egui::Color32::from_gray((236.0 * dim) as u8)),
                feather: 0.4,
                texture: Some((icon.texture, icon.uv)),
            }
            .paint(painter);
        }
        // Gloss: a soft highlight over the top half.
        Tile {
            center: center - egui::emath::Rot2::from_angle(angle) * Vec2::new(0.0, size.y * 0.22),
            size: Vec2::new(size.x - 1.5, size.y * 0.5),
            radius: radius - 0.5,
            angle,
            top: fade(egui::Color32::from_white_alpha(46)),
            bottom: egui::Color32::TRANSPARENT,
            feather: 0.6,
            texture: None,
        }
        .paint(painter);
        if card.icon.is_none() {
            let rot = egui::emath::Rot2::from_angle(angle);
            let at = |x: f32, y: f32| center + rot * (Vec2::new(x - 9.0, y - 7.0) * scale);
            let stroke = egui::Stroke::new(1.3_f32 * scale, fade(paper));
            painter.line(vec![at(4.5, 4.5), at(7.0, 7.0), at(4.5, 9.5)], stroke);
            painter.line_segment([at(9.0, 9.8), at(13.0, 9.8)], stroke);
        }
    }
}
