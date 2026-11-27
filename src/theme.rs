//! Palette, style egui et petits composants réutilisables de l'interface.

use super::icons::Icons;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Rect, Response,
    RichText, Sense, Shadow, Stroke, TextStyle, Ui, Vec2,
};

pub const BG: Color32 = Color32::from_rgb(17, 19, 22);
pub const SIDEBAR: Color32 = Color32::from_rgb(13, 15, 18);
pub const CARD: Color32 = Color32::from_rgb(23, 26, 30);
pub const RAISED: Color32 = Color32::from_rgb(30, 34, 39);
pub const HOVER: Color32 = Color32::from_rgb(36, 40, 46);
pub const SUNKEN: Color32 = Color32::from_rgb(12, 14, 16);
pub const BORDER: Color32 = Color32::from_rgb(37, 41, 47);
pub const TEXT: Color32 = Color32::from_rgb(222, 225, 230);
pub const MUTED: Color32 = Color32::from_rgb(140, 146, 155);
pub const FAINT: Color32 = Color32::from_rgb(92, 98, 107);
pub const ACCENT: Color32 = Color32::from_rgb(122, 162, 247);
pub const SUCCESS: Color32 = Color32::from_rgb(126, 196, 146);
pub const DANGER: Color32 = Color32::from_rgb(232, 112, 112);
pub const GOLD: Color32 = Color32::from_rgb(224, 192, 112);

pub fn accent_soft() -> Color32 {
    Color32::from_rgba_unmultiplied(122, 162, 247, 30)
}

pub fn apply(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (
            TextStyle::Heading,
            FontId::new(22.0, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (
            TextStyle::Button,
            FontId::new(14.0, FontFamily::Proportional),
        ),
        (
            TextStyle::Small,
            FontId::new(11.5, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        ),
    ]
    .into();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 5.0);
    style.spacing.interact_size.y = 30.0;
    style.spacing.combo_width = 150.0;
    style.spacing.scroll = egui::style::ScrollStyle::thin();

    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.window_stroke = Stroke::new(1.0f32, BORDER);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_shadow = Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    v.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    v.extreme_bg_color = SUNKEN;
    v.faint_bg_color = CARD;
    v.code_bg_color = SUNKEN;
    v.hyperlink_color = ACCENT;
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(122, 162, 247, 70);
    v.selection.stroke = Stroke::new(1.0f32, ACCENT);
    v.error_fg_color = DANGER;
    v.warn_fg_color = GOLD;

    let r = CornerRadius::same(6);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = CARD;
    w.noninteractive.weak_bg_fill = CARD;
    w.noninteractive.bg_stroke = Stroke::new(1.0f32, BORDER);
    w.noninteractive.fg_stroke = Stroke::new(1.0f32, TEXT);
    w.noninteractive.corner_radius = r;
    for (state, fill, stroke) in [
        (&mut w.inactive, RAISED, BORDER),
        (&mut w.hovered, HOVER, Color32::from_rgb(58, 64, 72)),
        (&mut w.active, Color32::from_rgb(44, 50, 58), ACCENT),
        (&mut w.open, HOVER, Color32::from_rgb(58, 64, 72)),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0f32, stroke);
        state.fg_stroke = Stroke::new(1.0f32, TEXT);
        state.corner_radius = r;
        state.expansion = 0.0;
    }
    style.visuals = v;
    ctx.set_style(style);
}

/// Carte : fond légèrement relevé, bordure fine.
pub fn card() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0f32, BORDER))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(16))
}

pub fn header(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(22.0).strong().color(TEXT));
    if !subtitle.is_empty() {
        ui.label(RichText::new(subtitle).size(13.0).color(MUTED));
    }
    ui.add_space(14.0);
}

pub fn section(ui: &mut Ui, title: &str) {
    ui.label(
        RichText::new(title.to_uppercase())
            .size(11.0)
            .color(FAINT)
            .strong(),
    );
    ui.add_space(2.0);
}

/// Petite étiquette de tier colorée.
pub fn tier_chip(ui: &mut Ui, tier: &str) -> Response {
    let color = super::tier_color(tier);
    let galley = ui
        .painter()
        .layout_no_wrap(tier.to_owned(), FontId::proportional(11.5), color);
    let size = galley.size() + egui::vec2(14.0, 6.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(255), color.gamma_multiply(0.14));
    p.galley(rect.center() - galley.size() / 2.0, galley, color);
    resp
}

/// Barre de progression fine.
pub fn progress_bar(ui: &mut Ui, ratio: f32, color: Color32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 6.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(3), SUNKEN);
    if ratio > 0.0 {
        let mut fill = rect;
        fill.set_width((rect.width() * ratio.clamp(0.0, 1.0)).max(6.0));
        p.rect_filled(fill, CornerRadius::same(3), color);
    }
}

/// Tuile statistique : libellé discret + valeur.
pub fn stat_tile(ui: &mut Ui, label: &str, value: &str, width: f32) {
    card()
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(width - 30.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(label).size(11.5).color(MUTED));
                ui.add(
                    egui::Label::new(RichText::new(value).size(18.0).strong().color(TEXT))
                        .truncate(),
                )
                .on_hover_text(value);
            });
        });
}

/// Contrôle segmenté (onglets compacts).
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    let mut changed = false;
    Frame::new()
        .fill(SUNKEN)
        .stroke(Stroke::new(1.0f32, BORDER))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal(|ui| {
                for (option, label) in options {
                    let selected = *value == *option;
                    let text =
                        RichText::new(*label)
                            .size(13.0)
                            .color(if selected { TEXT } else { MUTED });
                    let button = egui::Button::new(text)
                        .fill(if selected {
                            RAISED
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(if selected {
                            Stroke::new(1.0f32, BORDER)
                        } else {
                            Stroke::NONE
                        })
                        .min_size(egui::vec2(0.0, 26.0));
                    if ui.add(button).clicked() && !selected {
                        *value = *option;
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// Interrupteur sous forme de pastille.
pub fn toggle_chip(ui: &mut Ui, value: &mut bool, label: &str) -> Response {
    let on = *value;
    let text = RichText::new(if on {
        format!("✔ {label}")
    } else {
        label.to_owned()
    })
    .size(13.0)
    .color(if on { ACCENT } else { MUTED });
    let resp = ui.add(
        egui::Button::new(text)
            .fill(if on {
                accent_soft()
            } else {
                Color32::TRANSPARENT
            })
            .stroke(Stroke::new(
                1.0f32,
                if on {
                    ACCENT.gamma_multiply(0.5)
                } else {
                    BORDER
                },
            ))
            .corner_radius(CornerRadius::same(255))
            .min_size(egui::vec2(0.0, 30.0)),
    );
    if resp.clicked() {
        *value = !on;
    }
    resp
}

/// Bouton principal (accent).
pub fn primary_button(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .color(Color32::from_rgb(14, 18, 26))
                .strong(),
        )
        .fill(ACCENT)
        .stroke(Stroke::NONE)
        .min_size(egui::vec2(96.0, 32.0)),
    )
}

pub fn danger_button(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(DANGER))
            .fill(DANGER.gamma_multiply(0.08))
            .stroke(Stroke::new(1.0f32, DANGER.gamma_multiply(0.35))),
    )
}

/// Dessine l'icône d'un minerai (ou une vignette neutre en attendant).
pub fn paint_icon(ui: &Ui, icons: &Icons, name: &str, rect: Rect) {
    let p = ui.painter();
    if let Some(texture) = icons.get(name) {
        let size = texture.size_vec2();
        let scale = (rect.width() / size.x).min(rect.height() / size.y);
        let draw = Rect::from_center_size(rect.center(), size * scale);
        p.image(
            texture.id(),
            draw,
            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        p.rect_filled(rect, CornerRadius::same(6), RAISED);
        let initial = name
            .chars()
            .find(|c| c.is_alphanumeric())
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default();
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            initial,
            FontId::proportional(rect.height() * 0.42),
            FAINT,
        );
    }
}

pub fn ore_icon(ui: &mut Ui, icons: &Icons, name: &str, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_icon(ui, icons, name, rect);
    resp
}

/// Ligne cliquable avec icône, titre, sous-titre et texte à droite.
pub struct Row<'a> {
    pub name: &'a str,
    pub subtitle: &'a str,
    pub right_top: &'a str,
    pub right_bottom: &'a str,
    pub right_bottom_color: Color32,
    pub selected: bool,
    pub height: f32,
}

impl Row<'_> {
    pub fn show(self, ui: &mut Ui, icons: &Icons) -> Response {
        let width = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, self.height), Sense::click());
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        if self.selected {
            p.rect_filled(rect, CornerRadius::same(7), accent_soft());
        } else if resp.hovered() {
            p.rect_filled(rect, CornerRadius::same(7), RAISED);
        }
        let icon_size = (self.height - 12.0).min(32.0);
        let icon = Rect::from_min_size(
            egui::pos2(rect.left() + 8.0, rect.center().y - icon_size / 2.0),
            Vec2::splat(icon_size),
        );
        paint_icon(ui, icons, self.name, icon);
        let x = icon.right() + 12.0;
        let right_x = rect.right() - 12.0;
        let right_w = if self.right_top.is_empty() && self.right_bottom.is_empty() {
            30.0
        } else {
            110.0
        };
        let max_w = (right_x - right_w - x - 8.0).max(40.0);
        let title = truncated(
            ui,
            self.name,
            FontId::proportional(14.0),
            if self.selected {
                TEXT
            } else {
                TEXT.gamma_multiply(0.92)
            },
            max_w,
        );
        let p = ui.painter();
        let two_lines = !self.subtitle.is_empty();
        let title_y = if two_lines {
            rect.center().y - 9.0
        } else {
            rect.center().y
        };
        let first_row = title.rows.first().map(|r| r.rect.height()).unwrap_or(16.0);
        p.galley(egui::pos2(x, title_y - first_row / 2.0), title, TEXT);
        if two_lines {
            let sub = truncated(ui, self.subtitle, FontId::proportional(11.5), MUTED, max_w);
            let h = sub.size().y;
            ui.painter()
                .galley(egui::pos2(x, rect.center().y + 9.0 - h / 2.0), sub, MUTED);
        }
        let p = ui.painter();
        if !self.right_top.is_empty() {
            p.text(
                egui::pos2(
                    right_x,
                    if two_lines {
                        rect.center().y - 9.0
                    } else {
                        rect.center().y
                    },
                ),
                Align2::RIGHT_CENTER,
                self.right_top,
                FontId::monospace(12.5),
                TEXT.gamma_multiply(0.9),
            );
        }
        if !self.right_bottom.is_empty() {
            p.text(
                egui::pos2(right_x, rect.center().y + 9.0),
                Align2::RIGHT_CENTER,
                self.right_bottom,
                FontId::proportional(11.5),
                self.right_bottom_color,
            );
        }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

/// Texte sur une ligne, tronqué avec « … » au-delà de `max_width`.
pub fn truncated(
    ui: &Ui,
    text: &str,
    font: FontId,
    color: Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_width);
    ui.painter().layout_job(job)
}
