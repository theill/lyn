//! Sizes and colors of Lyn's window chrome, and the small buttons in it.

use super::*;
use lyn::i18n::t;

pub(super) fn header_button_style(ui: &mut egui::Ui, selected: bool) {
    let widgets = &mut ui.visuals_mut().widgets;
    widgets.inactive.weak_bg_fill = if selected {
        theme::p().tab_selected
    } else {
        theme::p().header
    };
    widgets.hovered.weak_bg_fill = if selected {
        theme::p().tab_selected_hover
    } else {
        theme::p().tab_hover
    };
    widgets.active.weak_bg_fill = theme::p().tab_selected_hover;
    for state in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
    ] {
        state.bg_stroke = egui::Stroke::NONE;
        state.expansion = 0.0;
    }
}

/// Space between pane cards, and between the cards and the window's sides.
pub(super) const PANE_GAP: f32 = 6.0;
pub(super) const PANE_RADIUS: f32 = 8.0;
/// The pane header's height, and the square buttons on its right.
pub(super) const PANE_TITLE: f32 = 38.0;
pub(super) const PANE_BUTTON: f32 = 22.0;
pub(super) const PANE_BUTTON_GAP: f32 = 2.0;
/// The gap from a header button to the card's top edge, used at the right edge too.
/// With the program icon 12 points from the top and the left, the buttons' glyphs end
/// up the same distance from the top and right edges.
pub(super) const PANE_BUTTON_INSET: f32 = (PANE_TITLE - PANE_BUTTON) / 2.0;
/// The header icon's distance from the card's left edge, the same as from its top.
pub(super) const PANE_ICON_INSET: f32 = (PANE_TITLE - TAB_ICON.y) / 2.0;
pub(super) const PANE_BUTTON_RADIUS: f32 = 5.0;
/// How long panes take to slide to their new places after a split, close or zoom.
pub(super) const PANE_ANIMATION: f32 = 0.22;
/// How long a newly added tab takes to unfold into the tab track.
pub(super) const TAB_ANIMATION: f32 = 0.20;
/// How strongly a pane without focus is washed toward the background (0–255).
pub(super) const UNFOCUSED_WASH: u8 = 110;
pub(super) const TAB_ICON: Vec2 = Vec2::new(18.0, 14.0);
pub(super) const TAB_ICON_STEP: f32 = 5.0;
/// Padding inside the track the tabs sit in, and the space between two tabs.
pub(super) const TRACK_PAD: f32 = 4.0;
pub(super) const TAB_GAP: f32 = 4.0;
pub(super) const TAB_HEIGHT: f32 = 32.0;
/// Space from a tab's edge to its icon, and from the icon to the title.
pub(super) const TAB_PAD: f32 = 14.0;
pub(super) const TAB_ICON_GAP: f32 = 10.0;

/// A quiet square button in the title bar; the caller draws its glyph in the returned
/// color.
pub(super) fn header_icon_button(
    ui: &mut egui::Ui,
    label: &str,
) -> (egui::Response, egui::Color32) {
    let response = ui
        .scope(|ui| {
            header_button_style(ui, false);
            ui.add_sized([26.0, 26.0], egui::Button::new("").corner_radius(5.0))
        })
        .inner
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let color = if response.hovered() || response.has_focus() {
        theme::p().text
    } else {
        theme::p().muted
    };
    (response, color)
}
/// Right to left in the pane header.
/// The pane header's buttons, right to left. A zoomed pane only offers restore and
/// close; zoom and cross-pane send need a second pane to make sense.
pub(super) fn pane_buttons(
    panes: usize,
    zoomed: bool,
    can_send: bool,
) -> Vec<(Action, &'static str)> {
    let mut buttons = vec![(Action::ClosePane, t("Close pane · ⌘W"))];
    if zoomed {
        buttons.push((Action::ZoomPane, t("Restore pane · ⌘⇧↩")));
        return buttons;
    }
    if panes > 1 {
        buttons.push((Action::ZoomPane, t("Zoom pane · ⌘⇧↩")));
    }
    if can_send {
        buttons.push((Action::SendOutput, t("Send answer to other pane · ⌘⇧E")));
    }
    buttons.push((Action::SplitBelow, t("Split below · ⌘⇧D")));
    buttons.push((Action::SplitRight, t("Split right · ⌘D")));
    buttons
}
/// Sync-panes icon drawn on the same 16-point grid as the pane buttons: two small
/// panes linked by a horizontal bridge.
pub(super) fn sync_panes_icon(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    let at = |x: f32, y: f32| center + Vec2::new(x - 8.0, y - 8.0);
    let stroke = egui::Stroke::new(1.3_f32, color);
    let left = egui::Rect::from_min_max(at(1.5, 4.0), at(6.5, 12.0));
    let right = egui::Rect::from_min_max(at(9.5, 4.0), at(14.5, 12.0));
    painter.rect_stroke(left, 1.5, stroke, egui::StrokeKind::Middle);
    painter.rect_stroke(right, 1.5, stroke, egui::StrokeKind::Middle);
    painter.line_segment([at(6.5, 8.0), at(9.5, 8.0)], stroke);
}
pub(super) fn pane_button_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    action: Action,
    zoomed: bool,
    copied: bool,
    color: egui::Color32,
) {
    // Drawn on a 16-point grid centred on the button, like the design they come from.
    let at = |x: f32, y: f32| center + Vec2::new(x - 8.0, y - 8.0);
    let stroke = egui::Stroke::new(1.3_f32, color);
    let line = |points: &[(f32, f32)]| {
        painter.add(egui::Shape::line(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            stroke,
        ));
    };
    match action {
        Action::ClosePane => {
            line(&[(4.5, 4.5), (11.5, 11.5)]);
            line(&[(11.5, 4.5), (4.5, 11.5)]);
        }
        Action::SendOutput if copied => {
            line(&[(3.8, 8.2), (6.8, 11.2), (12.2, 4.8)]);
        }
        Action::SendOutput => {
            line(&[(4.5, 11.5), (11.5, 4.5)]);
            line(&[(6.5, 4.5), (11.5, 4.5), (11.5, 9.5)]);
        }
        // Four corner brackets, pointing out to zoom and in to restore.
        Action::ZoomPane if zoomed => {
            line(&[(6.0, 2.5), (6.0, 6.0), (2.5, 6.0)]);
            line(&[(10.0, 2.5), (10.0, 6.0), (13.5, 6.0)]);
            line(&[(13.5, 10.0), (10.0, 10.0), (10.0, 13.5)]);
            line(&[(2.5, 10.0), (6.0, 10.0), (6.0, 13.5)]);
        }
        Action::ZoomPane => {
            line(&[(2.5, 6.0), (2.5, 2.5), (6.0, 2.5)]);
            line(&[(10.0, 2.5), (13.5, 2.5), (13.5, 6.0)]);
            line(&[(13.5, 10.0), (13.5, 13.5), (10.0, 13.5)]);
            line(&[(6.0, 13.5), (2.5, 13.5), (2.5, 10.0)]);
        }
        // A pane with the half that becomes the new pane tinted.
        _ => {
            let frame = egui::Rect::from_min_max(at(2.0, 3.0), at(14.0, 13.0));
            let radius = 2.5;
            let tint = color.gamma_multiply(0.38);
            if action == Action::SplitRight {
                let half = egui::Rect::from_min_max(at(8.0, 3.0), frame.max);
                painter.rect_filled(
                    half,
                    egui::CornerRadius {
                        nw: 0,
                        ne: radius as u8,
                        sw: 0,
                        se: radius as u8,
                    },
                    tint,
                );
                painter.vline(center.x, frame.y_range(), stroke);
            } else {
                let half = egui::Rect::from_min_max(at(2.0, 8.0), frame.max);
                painter.rect_filled(
                    half,
                    egui::CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: radius as u8,
                        se: radius as u8,
                    },
                    tint,
                );
                painter.hline(frame.x_range(), center.y, stroke);
            }
            painter.rect_stroke(frame, radius, stroke, egui::StrokeKind::Middle);
        }
    }
}

/// The colors of a pane's card and header, worked out from the background the program
/// in it paints, so the header stays readable on a dark program in the light theme.
pub(super) struct PaneColors {
    pub(super) background: egui::Color32,
    pub(super) text: egui::Color32,
    pub(super) muted: egui::Color32,
    /// The header buttons at rest: lighter than `muted`, so they step back until
    /// you reach for them.
    pub(super) button: egui::Color32,
    pub(super) hover: egui::Color32,
    pub(super) line: egui::Color32,
}
impl PaneColors {
    pub(super) fn on(background: egui::Color32) -> Self {
        let p = theme::p();
        if background == p.background {
            return Self {
                background,
                text: p.text,
                muted: p.muted,
                button: if theme::is_dark() {
                    egui::Color32::from_rgb(94, 107, 125)
                } else {
                    egui::Color32::from_rgb(156, 165, 178)
                },
                hover: p.tab_hover,
                line: p.line,
            };
        }
        let [r, g, b, _] = background.to_array();
        let luma = 0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32;
        let text = if luma > 140.0 {
            egui::Color32::from_rgb(33, 40, 51)
        } else {
            egui::Color32::from_rgb(232, 235, 240)
        };
        Self {
            background,
            text,
            muted: mix(text, background, 0.4),
            button: mix(text, background, 0.55),
            hover: mix(background, text, 0.12),
            line: mix(background, text, 0.14),
        }
    }
}
/// Records a native tooltip candidate when `response` is hovered (and not pressed).
pub(super) fn record_tooltip(
    slot: &mut Option<(String, egui::Rect)>,
    response: &egui::Response,
    text: impl Into<String>,
) {
    if response.hovered() && !response.is_pointer_button_down_on() {
        *slot = Some((text.into(), response.rect));
    }
}

/// `a` moved `t` of the way toward `b`.
pub(super) fn mix(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let channel = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    egui::Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}
