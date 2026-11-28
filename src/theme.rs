//! Palette, style egui et petits composants réutilisables de l'interface.

use super::icons::Icons;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Rect, Response,
    RichText, Sense, Shadow, Stroke, TextStyle, Ui, Vec2,
};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static IMAGES_ENABLED: AtomicBool = AtomicBool::new(true);

pub fn set_images_enabled(enabled: bool) {
    IMAGES_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn images_enabled() -> bool {
    IMAGES_ENABLED.load(Ordering::Relaxed)
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub id: &'static str,
    pub label: &'static str,
    pub light: bool,
    pub bg: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub sunken: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub success: Color32,
    pub danger: Color32,
    pub gold: Color32,
}

pub const APP_THEMES: [Palette; 17] = [
    Palette {
        id: "sombre",
        label: "Dark",
        light: false,
        bg: Color32::from_rgb(17, 19, 22),
        sidebar: Color32::from_rgb(13, 15, 18),
        card: Color32::from_rgb(23, 26, 30),
        raised: Color32::from_rgb(30, 34, 39),
        hover: Color32::from_rgb(36, 40, 46),
        sunken: Color32::from_rgb(12, 14, 16),
        border: Color32::from_rgb(37, 41, 47),
        text: Color32::from_rgb(222, 225, 230),
        muted: Color32::from_rgb(140, 146, 155),
        faint: Color32::from_rgb(92, 98, 107),
        accent: Color32::from_rgb(122, 162, 247),
        success: Color32::from_rgb(126, 196, 146),
        danger: Color32::from_rgb(232, 112, 112),
        gold: Color32::from_rgb(224, 192, 112),
    },
    Palette {
        id: "discord",
        label: "Discord",
        light: false,
        bg: Color32::from_rgb(49, 51, 56),
        sidebar: Color32::from_rgb(30, 31, 34),
        card: Color32::from_rgb(43, 45, 49),
        raised: Color32::from_rgb(56, 58, 64),
        hover: Color32::from_rgb(64, 66, 73),
        sunken: Color32::from_rgb(24, 25, 28),
        border: Color32::from_rgb(63, 66, 74),
        text: Color32::from_rgb(242, 243, 245),
        muted: Color32::from_rgb(181, 186, 193),
        faint: Color32::from_rgb(130, 136, 145),
        accent: Color32::from_rgb(88, 101, 242),
        success: Color32::from_rgb(87, 242, 135),
        danger: Color32::from_rgb(237, 66, 69),
        gold: Color32::from_rgb(254, 231, 92),
    },
    Palette {
        id: "minuit",
        label: "Midnight",
        light: false,
        bg: Color32::from_rgb(11, 14, 20),
        sidebar: Color32::from_rgb(8, 10, 15),
        card: Color32::from_rgb(16, 21, 30),
        raised: Color32::from_rgb(22, 29, 41),
        hover: Color32::from_rgb(29, 38, 53),
        sunken: Color32::from_rgb(7, 9, 13),
        border: Color32::from_rgb(34, 44, 61),
        text: Color32::from_rgb(224, 232, 244),
        muted: Color32::from_rgb(138, 154, 178),
        faint: Color32::from_rgb(86, 100, 122),
        accent: Color32::from_rgb(94, 211, 243),
        success: Color32::from_rgb(110, 212, 158),
        danger: Color32::from_rgb(240, 108, 122),
        gold: Color32::from_rgb(240, 200, 105),
    },
    Palette {
        id: "foret",
        label: "Forest",
        light: false,
        bg: Color32::from_rgb(15, 22, 18),
        sidebar: Color32::from_rgb(11, 16, 13),
        card: Color32::from_rgb(21, 30, 25),
        raised: Color32::from_rgb(28, 39, 33),
        hover: Color32::from_rgb(35, 48, 41),
        sunken: Color32::from_rgb(10, 14, 12),
        border: Color32::from_rgb(41, 56, 47),
        text: Color32::from_rgb(224, 234, 227),
        muted: Color32::from_rgb(144, 165, 152),
        faint: Color32::from_rgb(92, 112, 100),
        accent: Color32::from_rgb(114, 210, 154),
        success: Color32::from_rgb(134, 224, 156),
        danger: Color32::from_rgb(232, 118, 112),
        gold: Color32::from_rgb(228, 198, 116),
    },
    Palette {
        id: "amethyste",
        label: "Amethyst",
        light: false,
        bg: Color32::from_rgb(20, 16, 26),
        sidebar: Color32::from_rgb(15, 12, 20),
        card: Color32::from_rgb(28, 23, 36),
        raised: Color32::from_rgb(36, 30, 47),
        hover: Color32::from_rgb(45, 37, 58),
        sunken: Color32::from_rgb(13, 10, 18),
        border: Color32::from_rgb(53, 44, 69),
        text: Color32::from_rgb(232, 226, 242),
        muted: Color32::from_rgb(158, 148, 176),
        faint: Color32::from_rgb(104, 95, 122),
        accent: Color32::from_rgb(187, 146, 248),
        success: Color32::from_rgb(126, 204, 158),
        danger: Color32::from_rgb(238, 114, 134),
        gold: Color32::from_rgb(234, 198, 118),
    },
    Palette {
        id: "crimson",
        label: "Crimson",
        light: false,
        bg: Color32::from_rgb(22, 14, 16),
        sidebar: Color32::from_rgb(16, 10, 12),
        card: Color32::from_rgb(31, 20, 23),
        raised: Color32::from_rgb(41, 27, 31),
        hover: Color32::from_rgb(52, 34, 39),
        sunken: Color32::from_rgb(14, 9, 10),
        border: Color32::from_rgb(66, 40, 46),
        text: Color32::from_rgb(240, 228, 230),
        muted: Color32::from_rgb(176, 148, 154),
        faint: Color32::from_rgb(118, 94, 100),
        accent: Color32::from_rgb(244, 98, 118),
        success: Color32::from_rgb(124, 210, 152),
        danger: Color32::from_rgb(255, 92, 92),
        gold: Color32::from_rgb(245, 196, 98),
    },
    Palette {
        id: "sakura",
        label: "Sakura",
        light: false,
        bg: Color32::from_rgb(25, 19, 24),
        sidebar: Color32::from_rgb(19, 14, 19),
        card: Color32::from_rgb(34, 26, 33),
        raised: Color32::from_rgb(44, 34, 43),
        hover: Color32::from_rgb(54, 42, 53),
        sunken: Color32::from_rgb(16, 12, 16),
        border: Color32::from_rgb(68, 52, 66),
        text: Color32::from_rgb(245, 234, 242),
        muted: Color32::from_rgb(186, 158, 178),
        faint: Color32::from_rgb(124, 100, 118),
        accent: Color32::from_rgb(255, 150, 200),
        success: Color32::from_rgb(138, 220, 174),
        danger: Color32::from_rgb(244, 112, 134),
        gold: Color32::from_rgb(255, 214, 138),
    },
    Palette {
        id: "nord",
        label: "Nord",
        light: false,
        bg: Color32::from_rgb(46, 52, 64),
        sidebar: Color32::from_rgb(36, 41, 51),
        card: Color32::from_rgb(59, 66, 82),
        raised: Color32::from_rgb(67, 76, 94),
        hover: Color32::from_rgb(76, 86, 106),
        sunken: Color32::from_rgb(32, 37, 46),
        border: Color32::from_rgb(76, 86, 106),
        text: Color32::from_rgb(236, 239, 244),
        muted: Color32::from_rgb(180, 190, 208),
        faint: Color32::from_rgb(130, 142, 164),
        accent: Color32::from_rgb(136, 192, 208),
        success: Color32::from_rgb(163, 190, 140),
        danger: Color32::from_rgb(191, 97, 106),
        gold: Color32::from_rgb(235, 203, 139),
    },
    Palette {
        id: "cyberpunk",
        label: "Cyberpunk",
        light: false,
        bg: Color32::from_rgb(12, 11, 22),
        sidebar: Color32::from_rgb(8, 7, 16),
        card: Color32::from_rgb(19, 17, 34),
        raised: Color32::from_rgb(27, 24, 48),
        hover: Color32::from_rgb(36, 32, 62),
        sunken: Color32::from_rgb(7, 6, 14),
        border: Color32::from_rgb(56, 42, 92),
        text: Color32::from_rgb(236, 244, 255),
        muted: Color32::from_rgb(154, 150, 196),
        faint: Color32::from_rgb(98, 92, 140),
        accent: Color32::from_rgb(0, 240, 255),
        success: Color32::from_rgb(56, 255, 128),
        danger: Color32::from_rgb(255, 56, 136),
        gold: Color32::from_rgb(255, 224, 48),
    },
    Palette {
        id: "obsidian_gold",
        label: "Obsidian Gold",
        light: false,
        bg: Color32::from_rgb(14, 14, 16),
        sidebar: Color32::from_rgb(10, 10, 12),
        card: Color32::from_rgb(21, 20, 22),
        raised: Color32::from_rgb(29, 28, 30),
        hover: Color32::from_rgb(38, 36, 38),
        sunken: Color32::from_rgb(9, 9, 10),
        border: Color32::from_rgb(58, 50, 34),
        text: Color32::from_rgb(242, 236, 224),
        muted: Color32::from_rgb(172, 160, 138),
        faint: Color32::from_rgb(112, 102, 86),
        accent: Color32::from_rgb(238, 192, 78),
        success: Color32::from_rgb(126, 206, 148),
        danger: Color32::from_rgb(235, 102, 102),
        gold: Color32::from_rgb(255, 212, 96),
    },
    Palette {
        id: "clair",
        label: "Light",
        light: true,
        bg: Color32::from_rgb(242, 244, 248),
        sidebar: Color32::from_rgb(232, 235, 241),
        card: Color32::from_rgb(255, 255, 255),
        raised: Color32::from_rgb(238, 241, 246),
        hover: Color32::from_rgb(228, 232, 240),
        sunken: Color32::from_rgb(228, 231, 238),
        border: Color32::from_rgb(206, 212, 222),
        text: Color32::from_rgb(28, 32, 40),
        muted: Color32::from_rgb(94, 102, 116),
        faint: Color32::from_rgb(138, 146, 160),
        accent: Color32::from_rgb(66, 114, 232),
        success: Color32::from_rgb(42, 156, 92),
        danger: Color32::from_rgb(212, 66, 66),
        gold: Color32::from_rgb(186, 136, 24),
    },
    Palette {
        id: "rex_transcendent",
        label: "Transcendent",
        light: false,
        bg: Color32::from_rgb(10, 16, 28),
        sidebar: Color32::from_rgb(7, 12, 22),
        card: Color32::from_rgb(15, 24, 42),
        raised: Color32::from_rgb(20, 32, 56),
        hover: Color32::from_rgb(26, 42, 72),
        sunken: Color32::from_rgb(6, 10, 18),
        border: Color32::from_rgb(28, 72, 138),
        text: Color32::from_rgb(232, 242, 255),
        muted: Color32::from_rgb(142, 174, 218),
        faint: Color32::from_rgb(86, 114, 156),
        accent: Color32::from_rgb(0, 128, 255),
        success: Color32::from_rgb(88, 214, 168),
        danger: Color32::from_rgb(245, 96, 118),
        gold: Color32::from_rgb(245, 206, 102),
    },
    Palette {
        id: "rex_enigmatic",
        label: "Enigmatic",
        light: false,
        bg: Color32::from_rgb(15, 18, 11),
        sidebar: Color32::from_rgb(11, 13, 8),
        card: Color32::from_rgb(22, 26, 16),
        raised: Color32::from_rgb(30, 36, 22),
        hover: Color32::from_rgb(39, 47, 28),
        sunken: Color32::from_rgb(9, 11, 6),
        border: Color32::from_rgb(78, 94, 26),
        text: Color32::from_rgb(242, 248, 228),
        muted: Color32::from_rgb(174, 190, 138),
        faint: Color32::from_rgb(112, 124, 84),
        accent: Color32::from_rgb(205, 246, 0),
        success: Color32::from_rgb(122, 232, 126),
        danger: Color32::from_rgb(245, 102, 102),
        gold: Color32::from_rgb(245, 220, 88),
    },
    Palette {
        id: "rex_unfathomable",
        label: "Unfathomable",
        light: false,
        bg: Color32::from_rgb(7, 13, 28),
        sidebar: Color32::from_rgb(4, 9, 20),
        card: Color32::from_rgb(10, 20, 44),
        raised: Color32::from_rgb(14, 28, 60),
        hover: Color32::from_rgb(19, 37, 78),
        sunken: Color32::from_rgb(3, 7, 16),
        border: Color32::from_rgb(22, 58, 128),
        text: Color32::from_rgb(226, 236, 255),
        muted: Color32::from_rgb(132, 160, 212),
        faint: Color32::from_rgb(76, 102, 152),
        accent: Color32::from_rgb(72, 146, 255),
        success: Color32::from_rgb(94, 212, 178),
        danger: Color32::from_rgb(242, 98, 124),
        gold: Color32::from_rgb(236, 198, 108),
    },
    Palette {
        id: "rex_otherworldly",
        label: "Otherworldly",
        light: false,
        bg: Color32::from_rgb(22, 10, 17),
        sidebar: Color32::from_rgb(16, 7, 12),
        card: Color32::from_rgb(34, 15, 26),
        raised: Color32::from_rgb(46, 20, 35),
        hover: Color32::from_rgb(60, 26, 46),
        sunken: Color32::from_rgb(13, 5, 10),
        border: Color32::from_rgb(112, 30, 68),
        text: Color32::from_rgb(248, 232, 240),
        muted: Color32::from_rgb(196, 148, 172),
        faint: Color32::from_rgb(132, 86, 110),
        accent: Color32::from_rgb(232, 78, 148),
        success: Color32::from_rgb(122, 218, 164),
        danger: Color32::from_rgb(255, 92, 114),
        gold: Color32::from_rgb(245, 200, 112),
    },
    Palette {
        id: "rex_imaginary",
        label: "Imaginary",
        light: false,
        bg: Color32::from_rgb(18, 20, 28),
        sidebar: Color32::from_rgb(13, 15, 22),
        card: Color32::from_rgb(26, 29, 40),
        raised: Color32::from_rgb(35, 39, 54),
        hover: Color32::from_rgb(44, 50, 68),
        sunken: Color32::from_rgb(11, 13, 18),
        border: Color32::from_rgb(98, 112, 142),
        text: Color32::from_rgb(252, 246, 232),
        muted: Color32::from_rgb(196, 212, 238),
        faint: Color32::from_rgb(126, 138, 162),
        accent: Color32::from_rgb(255, 232, 158),
        success: Color32::from_rgb(154, 232, 192),
        danger: Color32::from_rgb(248, 122, 142),
        gold: Color32::from_rgb(196, 225, 255),
    },
    Palette {
        id: "rex_zenith",
        label: "Zenith",
        light: false,
        bg: Color32::from_rgb(13, 10, 18),
        sidebar: Color32::from_rgb(9, 7, 13),
        card: Color32::from_rgb(21, 16, 29),
        raised: Color32::from_rgb(30, 22, 42),
        hover: Color32::from_rgb(40, 29, 56),
        sunken: Color32::from_rgb(7, 5, 10),
        border: Color32::from_rgb(126, 36, 134),
        text: Color32::from_rgb(244, 248, 244),
        muted: Color32::from_rgb(184, 162, 198),
        faint: Color32::from_rgb(114, 96, 128),
        accent: Color32::from_rgb(56, 255, 25),
        success: Color32::from_rgb(56, 255, 25),
        danger: Color32::from_rgb(255, 25, 255),
        gold: Color32::from_rgb(255, 110, 255),
    },
];

pub fn available_system_fonts() -> Vec<(String, String)> {
    let mut out = vec![
        ("default".to_owned(), "Default".to_owned()),
        ("monospace".to_owned(), "Monospace".to_owned()),
    ];
    let candidates: &[(&str, &[&str])] = &[
        (
            "Inter",
            &[
                "/usr/share/fonts/inter/Inter-Regular.ttf",
                "/usr/share/fonts/TTF/Inter-Regular.ttf",
                "/usr/share/fonts/truetype/inter/Inter-Regular.ttf",
            ],
        ),
        (
            "Noto Sans",
            &[
                "/usr/share/fonts/noto/NotoSans-Regular.ttf",
                "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
                "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
            ],
        ),
        (
            "Roboto",
            &[
                "/usr/share/fonts/TTF/Roboto-Regular.ttf",
                "/usr/share/fonts/truetype/roboto/unhinted/RobotoTTF/Roboto-Regular.ttf",
            ],
        ),
        (
            "DejaVu Sans",
            &[
                "/usr/share/fonts/TTF/DejaVuSans.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            ],
        ),
        (
            "JetBrains Mono",
            &[
                "/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf",
                "/usr/share/fonts/jetbrains-mono/JetBrainsMono-Regular.ttf",
            ],
        ),
        ("Segoe UI", &["C:\\Windows\\Fonts\\segoeui.ttf"]),
        ("Consolas", &["C:\\Windows\\Fonts\\consola.ttf"]),
        ("Cascadia Mono", &["C:\\Windows\\Fonts\\CascadiaMono.ttf"]),
        ("Calibri", &["C:\\Windows\\Fonts\\calibri.ttf"]),
        ("Verdana", &["C:\\Windows\\Fonts\\verdana.ttf"]),
    ];
    for (label, paths) in candidates {
        if let Some(found) = paths.iter().find(|p| std::path::Path::new(p).is_file()) {
            out.push(((*found).to_owned(), (*label).to_owned()));
        }
    }
    out
}

pub fn apply_font(ctx: &egui::Context, font_spec: &str) {
    let mut fonts = egui::FontDefinitions::default();
    let spec = font_spec.trim();
    if spec == "monospace" {
        if let Some(mono) = fonts.families.get(&FontFamily::Monospace).cloned() {
            fonts.families.insert(FontFamily::Proportional, mono);
        }
    } else if !spec.is_empty() && spec != "default" {
        if let Ok(bytes) = std::fs::read(spec) {
            fonts.font_data.insert(
                "custom_ui_font".to_owned(),
                std::sync::Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "custom_ui_font".to_owned());
        }
    }
    ctx.set_fonts(fonts);
}

static ACTIVE_THEME: AtomicUsize = AtomicUsize::new(0);

#[inline]
pub fn palette() -> &'static Palette {
    &APP_THEMES[ACTIVE_THEME.load(Ordering::Relaxed).min(APP_THEMES.len() - 1)]
}

pub fn set_app_theme(id: &str) {
    let idx = APP_THEMES
        .iter()
        .position(|t| t.id == id)
        .unwrap_or(0);
    ACTIVE_THEME.store(idx, Ordering::Relaxed);
}

#[inline]
pub fn bg() -> Color32 { palette().bg }
#[inline]
pub fn sidebar() -> Color32 { palette().sidebar }
#[inline]
pub fn card_bg() -> Color32 { palette().card }
#[inline]
pub fn raised() -> Color32 { palette().raised }
#[inline]
pub fn sunken() -> Color32 { palette().sunken }
#[inline]
pub fn border() -> Color32 { palette().border }
#[inline]
pub fn text() -> Color32 { palette().text }
#[inline]
pub fn muted() -> Color32 { palette().muted }
#[inline]
pub fn faint() -> Color32 { palette().faint }
#[inline]
pub fn accent() -> Color32 { palette().accent }
#[inline]
pub fn success() -> Color32 { palette().success }
#[inline]
pub fn danger() -> Color32 { palette().danger }
#[inline]
pub fn gold() -> Color32 { palette().gold }

pub fn accent_soft() -> Color32 {
    accent().gamma_multiply(0.15)
}

pub fn apply(ctx: &egui::Context) {
    let pal = palette();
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

    let mut v = if pal.light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    v.panel_fill = pal.bg;
    v.window_fill = pal.card;
    v.window_stroke = Stroke::new(1.0f32, pal.border);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_shadow = Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(if pal.light { 45 } else { 140 }),
    };
    v.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(if pal.light { 35 } else { 120 }),
    };
    v.extreme_bg_color = pal.sunken;
    v.faint_bg_color = pal.card;
    v.code_bg_color = pal.sunken;
    v.hyperlink_color = pal.accent;
    v.selection.bg_fill = pal.accent.gamma_multiply(0.28);
    v.selection.stroke = Stroke::new(1.0f32, pal.accent);
    v.error_fg_color = pal.danger;
    v.warn_fg_color = pal.gold;

    let r = CornerRadius::same(6);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = pal.card;
    w.noninteractive.weak_bg_fill = pal.card;
    w.noninteractive.bg_stroke = Stroke::new(1.0f32, pal.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0f32, pal.text);
    w.noninteractive.corner_radius = r;
    for (state, fill, stroke) in [
        (&mut w.inactive, pal.raised, pal.border),
        (&mut w.hovered, pal.hover, pal.accent.gamma_multiply(0.45)),
        (&mut w.active, pal.hover, pal.accent),
        (&mut w.open, pal.hover, pal.accent.gamma_multiply(0.45)),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0f32, stroke);
        state.fg_stroke = Stroke::new(1.0f32, pal.text);
        state.corner_radius = r;
        state.expansion = 0.0;
    }
    style.visuals = v;
    ctx.set_style(style);
}

/// Carte : fond légèrement relevé, bordure fine.
pub fn card() -> Frame {
    Frame::new()
        .fill(card_bg())
        .stroke(Stroke::new(1.0f32, border()))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(16))
}

pub fn header(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(22.0).strong().color(text()));
    if !subtitle.is_empty() {
        ui.label(RichText::new(subtitle).size(13.0).color(muted()));
    }
    ui.add_space(14.0);
}

pub fn section(ui: &mut Ui, title: &str) {
    ui.label(
        RichText::new(title.to_uppercase())
            .size(11.0)
            .color(faint())
            .strong(),
    );
    ui.add_space(2.0);
}

/// Barre de progression fine.
pub fn progress_bar(ui: &mut Ui, ratio: f32, color: Color32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 6.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(3), sunken());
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
                ui.label(RichText::new(label).size(11.5).color(muted()));
                ui.add(
                    egui::Label::new(RichText::new(value).size(18.0).strong().color(text()))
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
        .fill(sunken())
        .stroke(Stroke::new(1.0f32, border()))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal(|ui| {
                for (option, label) in options {
                    let selected = *value == *option;
                    let label_text =
                        RichText::new(*label)
                            .size(13.0)
                            .color(if selected { text() } else { muted() });
                    let button = egui::Button::new(label_text)
                        .fill(if selected {
                            raised()
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(if selected {
                            Stroke::new(1.0f32, border())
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
    let chip_text = RichText::new(if on {
        format!("✔ {label}")
    } else {
        label.to_owned()
    })
    .size(13.0)
    .color(if on { accent() } else { muted() });
    let resp = ui.add(
        egui::Button::new(chip_text)
            .fill(if on {
                accent_soft()
            } else {
                Color32::TRANSPARENT
            })
            .stroke(Stroke::new(
                1.0f32,
                if on {
                    accent().gamma_multiply(0.5)
                } else {
                    border()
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
        .fill(accent())
        .stroke(Stroke::NONE)
        .min_size(egui::vec2(96.0, 32.0)),
    )
}

pub fn danger_button(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(danger()))
            .fill(danger().gamma_multiply(0.08))
            .stroke(Stroke::new(1.0f32, danger().gamma_multiply(0.35))),
    )
}

/// Dessine l'icône d'un minerai (ou une vignette neutre en attendant).
pub fn paint_icon(ui: &Ui, icons: &Icons, name: &str, rect: Rect) {
    paint_icon_with_force(ui, icons, name, rect, false);
}

pub fn paint_icon_with_force(ui: &Ui, icons: &Icons, name: &str, rect: Rect, force_images: bool) {
    let p = ui.painter();
    let allow = force_images || images_enabled();
    if let Some(texture) = allow.then(|| icons.get(name)).flatten() {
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
        p.rect_filled(rect, CornerRadius::same(6), raised());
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
            faint(),
        );
    }
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

pub fn tier_gradient(tier: &str) -> Option<(Color32, Color32)> {
    match tier {
        "Imaginary" => Some((
            Color32::from_rgb(0xFF, 0xE8, 0x9E),
            Color32::from_rgb(0xC4, 0xE1, 0xFF),
        )),
        "Zenith" => Some((
            Color32::from_rgb(0x38, 0xFF, 0x19),
            Color32::from_rgb(0xFF, 0x19, 0xFF),
        )),
        _ => None,
    }
}

pub fn gradient_layout_job(
    text_str: &str,
    font: FontId,
    c1: Color32,
    c2: Color32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let chars: Vec<char> = text_str.chars().collect();
    let denom = chars.len().saturating_sub(1).max(1) as f32;
    for (i, ch) in chars.into_iter().enumerate() {
        let color = lerp_color(c1, c2, i as f32 / denom);
        let mut buf = [0u8; 4];
        job.append(
            ch.encode_utf8(&mut buf),
            0.0,
            egui::TextFormat::simple(font.clone(), color),
        );
    }
    job
}

pub fn paint_gradient_bar(ui: &Ui, rect: Rect, c1: Color32, c2: Color32, vertical: bool) {
    let p = ui.painter();
    let steps = 16usize;
    for i in 0..steps {
        let t0 = i as f32 / steps as f32;
        let t1 = (i + 1) as f32 / steps as f32;
        let color = lerp_color(c1, c2, (t0 + t1) * 0.5);
        let seg = if vertical {
            Rect::from_min_max(
                egui::pos2(rect.left(), rect.top() + rect.height() * t0),
                egui::pos2(rect.right(), rect.top() + rect.height() * t1 + 0.5),
            )
        } else {
            Rect::from_min_max(
                egui::pos2(rect.left() + rect.width() * t0, rect.top()),
                egui::pos2(rect.left() + rect.width() * t1 + 0.5, rect.bottom()),
            )
        };
        p.rect_filled(seg, CornerRadius::ZERO, color);
    }
}

pub fn tier_badge(ui: &mut Ui, tier: &str, color: Color32) {
    let font = FontId::proportional(11.5);
    let (galley, fill, border) = if let Some((c1, c2)) = tier_gradient(tier) {
        let mid = lerp_color(c1, c2, 0.5);
        let job = gradient_layout_job(tier, font, c1, c2);
        let galley = ui.fonts(|f| f.layout_job(job));
        (galley, mid.gamma_multiply(0.14), mid.gamma_multiply(0.55))
    } else {
        let lum = 0.299 * color.r() as f32 + 0.587 * color.g() as f32 + 0.114 * color.b() as f32;
        let (fill, fg, border) = if lum < 65.0 {
            (
                color,
                Color32::from_rgb(240, 244, 252),
                lerp_color(color, Color32::WHITE, 0.35),
            )
        } else {
            (
                color.gamma_multiply(0.14),
                color,
                color.gamma_multiply(0.45),
            )
        };
        let galley = ui.fonts(|f| f.layout_no_wrap(tier.to_owned(), font, fg));
        (galley, fill, border)
    };
    let text_size = galley.size();
    let pad = egui::vec2(16.0, 6.0);
    let (rect, _) = ui.allocate_exact_size(text_size + pad, Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(6), fill);
    p.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0f32, border),
        egui::StrokeKind::Inside,
    );
    p.galley(rect.center() - text_size / 2.0, galley, Color32::WHITE);
}

pub fn variant_color(variant: crate::discord::Variant) -> Color32 {
    match variant {
        crate::discord::Variant::Ionized => Color32::from_rgb(56, 214, 112),
        crate::discord::Variant::Spectral => Color32::from_rgb(72, 165, 255),
        crate::discord::Variant::Normal => accent(),
    }
}

pub fn variant_badge(ui: &mut Ui, variant: crate::discord::Variant) {
    if variant == crate::discord::Variant::Normal {
        return;
    }
    let color = variant_color(variant);
    let font = FontId::proportional(11.5);
    let galley = ui.fonts(|f| f.layout_no_wrap(variant.badge().to_owned(), font, color));
    let text_size = galley.size();
    let pad = egui::vec2(16.0, 6.0);
    let (rect, _) = ui.allocate_exact_size(text_size + pad, Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(6), color.gamma_multiply(0.14));
    p.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0f32, color.gamma_multiply(0.45)),
        egui::StrokeKind::Inside,
    );
    p.galley(rect.center() - text_size / 2.0, galley, Color32::WHITE);
}

pub fn ore_icon(ui: &mut Ui, icons: &Icons, name: &str, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_icon(ui, icons, name, rect);
    resp
}

pub fn ore_icon_force(ui: &mut Ui, icons: &Icons, name: &str, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_icon_with_force(ui, icons, name, rect, true);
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
        let width = ui.available_width().min(ui.max_rect().width()).max(80.0);
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, self.height), Sense::click());
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        if self.selected {
            p.rect_filled(rect, CornerRadius::same(7), accent_soft());
        } else if resp.hovered() {
            p.rect_filled(rect, CornerRadius::same(7), raised());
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
                text()
            } else {
                text().gamma_multiply(0.92)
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
        p.galley(egui::pos2(x, title_y - first_row / 2.0), title, text());
        if two_lines {
            let sub = truncated(ui, self.subtitle, FontId::proportional(11.5), muted(), max_w);
            let h = sub.size().y;
            ui.painter()
                .galley(egui::pos2(x, rect.center().y + 9.0 - h / 2.0), sub, muted());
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
                text().gamma_multiply(0.9),
            );
        }
        if !self.right_bottom.is_empty() {
            if let Some((c1, c2)) = tier_gradient(self.right_bottom) {
                let job = gradient_layout_job(
                    self.right_bottom,
                    FontId::proportional(11.5),
                    c1,
                    c2,
                );
                let galley = ui.fonts(|f| f.layout_job(job));
                let pos = egui::pos2(
                    right_x - galley.size().x,
                    rect.center().y + 9.0 - galley.size().y / 2.0,
                );
                ui.painter().galley(pos, galley, text());
            } else {
                let c = self.right_bottom_color;
                let lum = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
                if lum < 65.0 {
                    let galley = ui.fonts(|f| {
                        f.layout_no_wrap(
                            self.right_bottom.to_owned(),
                            FontId::proportional(10.5),
                            Color32::from_rgb(240, 244, 252),
                        )
                    });
                    let sz = galley.size();
                    let pill = Rect::from_min_size(
                        egui::pos2(
                            right_x - sz.x - 10.0,
                            rect.center().y + 9.0 - sz.y / 2.0 - 1.5,
                        ),
                        egui::vec2(sz.x + 10.0, sz.y + 3.0),
                    );
                    let p = ui.painter();
                    p.rect_filled(pill, CornerRadius::same(4), c);
                    p.rect_stroke(
                        pill,
                        CornerRadius::same(4),
                        Stroke::new(0.8f32, lerp_color(c, Color32::WHITE, 0.3)),
                        egui::StrokeKind::Inside,
                    );
                    p.galley(
                        egui::pos2(pill.left() + 5.0, pill.center().y - sz.y / 2.0),
                        galley,
                        Color32::WHITE,
                    );
                } else {
                    p.text(
                        egui::pos2(right_x, rect.center().y + 9.0),
                        Align2::RIGHT_CENTER,
                        self.right_bottom,
                        FontId::proportional(11.5),
                        c,
                    );
                }
            }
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
