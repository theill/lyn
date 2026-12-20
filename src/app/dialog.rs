//! Native macOS alert sheets (via `native/Menu.swift`), with an egui fallback if the
//! native library isn't available.

use super::*;

pub(super) struct AlertSpec<'a> {
    pub(super) id: &'a str,
    pub(super) title: &'a str,
    pub(super) message: &'a str,
    pub(super) preview: Option<&'a str>,
    pub(super) cancel: &'a str,
    pub(super) confirm: &'a str,
    pub(super) warning: bool,
    pub(super) progress: bool,
}

/// Presents a native macOS `NSAlert` sheet. Returns `true` if scheduled.
pub(super) fn show_native_alert(ctx: &egui::Context, spec: &AlertSpec<'_>) -> bool {
    let payload = serde_json::json!({
        "id": spec.id,
        "title": spec.title,
        "message": spec.message,
        "confirm": spec.confirm,
        "cancel": (!spec.cancel.is_empty()).then_some(spec.cancel),
        "preview": spec.preview,
        "style": if spec.warning { "warning" } else { "informational" },
        "progress": spec.progress,
    });
    crate::menu::show_dialog(&payload.to_string(), ctx)
}

/// Fallback confirmation dialog used only if the native macOS library failed to load.
pub(super) fn dialog(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    message: &str,
    preview: Option<&str>,
    cancel: &str,
    confirm: &str,
) -> Option<bool> {
    let p = theme::p();
    let mut answer = None;
    let response = egui::Modal::new(egui::Id::new(("dialog", id)))
        .backdrop_color(egui::Color32::from_black_alpha(if theme::is_dark() {
            110
        } else {
            46
        }))
        .frame(
            egui::Frame::new()
                .fill(p.background)
                .stroke(egui::Stroke::new(1.0_f32, p.line))
                .corner_radius(14.0)
                .inner_margin(egui::Margin::same(22))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 10],
                    blur: 32,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(if theme::is_dark() { 120 } else { 40 }),
                }),
        )
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            ui.label(RichText::new(title).size(15.0).strong().color(p.text));
            ui.add_space(6.0);
            ui.label(RichText::new(message).size(12.5).color(p.muted));
            if let Some(preview) = preview {
                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(p.panel)
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(preview).monospace().size(11.5).color(p.text));
                    });
            }
            ui.add_space(20.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if dialog_button(ui, confirm, true).clicked() {
                    answer = Some(true);
                }
                // A notice has one button: an empty `cancel` leaves the other out.
                if !cancel.is_empty() && dialog_button(ui, cancel, false).clicked() {
                    answer = Some(false);
                }
            });
        });
    if ctx.input(|i| i.key_pressed(Key::Enter)) {
        answer = Some(true);
    } else if response.should_close() {
        answer.get_or_insert(false);
    }
    answer
}
/// A pill button for `dialog`: filled with the accent when it confirms, quiet otherwise.
pub(super) fn dialog_button(ui: &mut egui::Ui, text: &str, primary: bool) -> egui::Response {
    let p = theme::p();
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::proportional(13.0),
        if primary {
            egui::Color32::WHITE
        } else {
            p.text
        },
    );
    let size = Vec2::new((galley.size().x + 28.0).max(84.0), 30.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let hovered = response.hovered();
    let fill = match (primary, hovered) {
        (true, false) => p.accent,
        (true, true) => mix(p.accent, egui::Color32::BLACK, 0.12),
        (false, false) => p.raised,
        (false, true) => p.tab_hover,
    };
    ui.painter().rect_filled(rect, 8.0, fill);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, p.text);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
