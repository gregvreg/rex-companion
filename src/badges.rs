//! Badges style Discord (couches et mondes) et traitement d'avatar circulaire.

use super::theme as t;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Stroke, Ui, Vec2};

#[derive(Clone, Copy)]
pub struct ProfileTheme {
    pub id: &'static str,
    pub label: &'static str,
    pub banner_top: Color32,
    pub banner_bottom: Color32,
    pub accent: Color32,
    pub card_tint: Color32,
    pub border: Color32,
}

pub const PROFILE_THEMES: [ProfileTheme; 12] = [
    ProfileTheme {
        id: "cobalt",
        label: "Cobalt",
        banner_top: Color32::from_rgb(44, 68, 128),
        banner_bottom: Color32::from_rgb(26, 39, 74),
        accent: Color32::from_rgb(122, 162, 247),
        card_tint: Color32::from_rgb(21, 26, 36),
        border: Color32::from_rgb(64, 92, 158),
    },
    ProfileTheme {
        id: "astral",
        label: "Astral Gold",
        banner_top: Color32::from_rgb(138, 102, 34),
        banner_bottom: Color32::from_rgb(68, 48, 18),
        accent: Color32::from_rgb(232, 196, 104),
        card_tint: Color32::from_rgb(28, 25, 20),
        border: Color32::from_rgb(168, 132, 56),
    },
    ProfileTheme {
        id: "emeraude",
        label: "Emerald",
        banner_top: Color32::from_rgb(32, 108, 72),
        banner_bottom: Color32::from_rgb(18, 56, 38),
        accent: Color32::from_rgb(104, 212, 152),
        card_tint: Color32::from_rgb(19, 28, 23),
        border: Color32::from_rgb(56, 142, 98),
    },
    ProfileTheme {
        id: "amethyste",
        label: "Amethyst",
        banner_top: Color32::from_rgb(92, 54, 138),
        banner_bottom: Color32::from_rgb(46, 26, 74),
        accent: Color32::from_rgb(187, 144, 248),
        card_tint: Color32::from_rgb(25, 21, 34),
        border: Color32::from_rgb(122, 82, 178),
    },
    ProfileTheme {
        id: "rubis",
        label: "Ruby",
        banner_top: Color32::from_rgb(136, 44, 52),
        banner_bottom: Color32::from_rgb(68, 22, 28),
        accent: Color32::from_rgb(242, 112, 118),
        card_tint: Color32::from_rgb(30, 20, 22),
        border: Color32::from_rgb(166, 66, 76),
    },
    ProfileTheme {
        id: "glacier",
        label: "Glacier",
        banner_top: Color32::from_rgb(34, 104, 132),
        banner_bottom: Color32::from_rgb(18, 54, 72),
        accent: Color32::from_rgb(112, 214, 247),
        card_tint: Color32::from_rgb(18, 26, 32),
        border: Color32::from_rgb(62, 148, 182),
    },
    ProfileTheme {
        id: "obsidienne",
        label: "Obsidian",
        banner_top: Color32::from_rgb(48, 52, 60),
        banner_bottom: Color32::from_rgb(24, 26, 30),
        accent: Color32::from_rgb(196, 202, 214),
        card_tint: Color32::from_rgb(18, 19, 22),
        border: Color32::from_rgb(82, 88, 98),
    },
    ProfileTheme {
        id: "zenith",
        label: "Zenith Neon",
        banner_top: Color32::from_rgb(32, 128, 36),
        banner_bottom: Color32::from_rgb(118, 22, 118),
        accent: Color32::from_rgb(56, 255, 25),
        card_tint: Color32::from_rgb(18, 16, 24),
        border: Color32::from_rgb(180, 56, 200),
    },
    ProfileTheme {
        id: "imaginary",
        label: "Imaginary",
        banner_top: Color32::from_rgb(142, 126, 78),
        banner_bottom: Color32::from_rgb(76, 102, 138),
        accent: Color32::from_rgb(255, 232, 158),
        card_tint: Color32::from_rgb(22, 23, 30),
        border: Color32::from_rgb(196, 225, 255),
    },
    ProfileTheme {
        id: "sakura",
        label: "Sakura",
        banner_top: Color32::from_rgb(154, 68, 116),
        banner_bottom: Color32::from_rgb(74, 34, 64),
        accent: Color32::from_rgb(255, 164, 212),
        card_tint: Color32::from_rgb(28, 20, 27),
        border: Color32::from_rgb(194, 102, 152),
    },
    ProfileTheme {
        id: "solar",
        label: "Solar Flare",
        banner_top: Color32::from_rgb(168, 76, 26),
        banner_bottom: Color32::from_rgb(86, 32, 14),
        accent: Color32::from_rgb(255, 168, 72),
        card_tint: Color32::from_rgb(30, 21, 17),
        border: Color32::from_rgb(212, 114, 48),
    },
    ProfileTheme {
        id: "cyber",
        label: "Cyber Cyan",
        banner_top: Color32::from_rgb(18, 118, 138),
        banner_bottom: Color32::from_rgb(48, 22, 92),
        accent: Color32::from_rgb(0, 240, 255),
        card_tint: Color32::from_rgb(14, 15, 26),
        border: Color32::from_rgb(64, 198, 230),
    },
];

pub struct ResolvedProfileTheme {
    pub banner_top: Color32,
    pub banner_bottom: Color32,
    pub accent: Color32,
    pub card_tint: Color32,
    pub border: Color32,
    pub page_bg_tint: Option<Color32>,
    pub is_completionist: bool,
    pub pattern_seed: u64,
}

fn mix_rgb(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgb(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
    )
}

pub fn world_completion_theme(world: &str) -> ResolvedProfileTheme {
    let accent = world_accent(world);
    let gold = Color32::from_rgb(245, 206, 102);
    let dark = Color32::from_rgb(14, 16, 22);
    ResolvedProfileTheme {
        banner_top: mix_rgb(accent, gold, 0.25).gamma_multiply(0.62),
        banner_bottom: mix_rgb(dark, accent, 0.24),
        accent,
        card_tint: mix_rgb(Color32::from_rgb(18, 20, 27), accent, 0.12),
        border: mix_rgb(accent, gold, 0.35),
        page_bg_tint: Some(mix_rgb(Color32::from_rgb(12, 14, 19), accent, 0.08)),
        is_completionist: true,
        pattern_seed: hash_str(world),
    }
}

pub fn layer_completion_theme(world: &str, layer: &str) -> ResolvedProfileTheme {
    let accent = layer_accent(world, layer);
    let w_acc = world_accent(world);
    let dark = Color32::from_rgb(14, 16, 22);
    ResolvedProfileTheme {
        banner_top: mix_rgb(accent, w_acc, 0.2).gamma_multiply(0.56),
        banner_bottom: mix_rgb(dark, w_acc, 0.22),
        accent,
        card_tint: mix_rgb(Color32::from_rgb(18, 20, 27), accent, 0.10),
        border: accent.gamma_multiply(0.75),
        page_bg_tint: Some(mix_rgb(Color32::from_rgb(12, 14, 19), accent, 0.06)),
        is_completionist: true,
        pattern_seed: hash_str(&format!("{world}::{layer}")),
    }
}

pub fn resolve_profile_theme(id: &str) -> ResolvedProfileTheme {
    if let Some(world) = id.strip_prefix("world:") {
        if !world.is_empty() {
            return world_completion_theme(world);
        }
    }
    if let Some(rest) = id.strip_prefix("layer:") {
        if let Some((world, layer)) = rest.split_once("::") {
            if !world.is_empty() && !layer.is_empty() {
                return layer_completion_theme(world, layer);
            }
        }
    }
    let pt = PROFILE_THEMES
        .iter()
        .find(|pt| pt.id == id)
        .unwrap_or(&PROFILE_THEMES[0]);
    ResolvedProfileTheme {
        banner_top: pt.banner_top,
        banner_bottom: pt.banner_bottom,
        accent: pt.accent,
        card_tint: pt.card_tint,
        border: pt.border,
        page_bg_tint: None,
        is_completionist: false,
        pattern_seed: 0,
    }
}

pub fn paint_profile_banner(
    ui: &Ui,
    rect: Rect,
    radius: u8,
    theme: &ResolvedProfileTheme,
) {
    let p = ui.painter();
    let top_rect = Rect::from_min_max(rect.min, egui::pos2(rect.right(), rect.center().y));
    let bot_rect = Rect::from_min_max(egui::pos2(rect.left(), rect.center().y), rect.max);
    p.rect_filled(
        top_rect,
        egui::CornerRadius {
            nw: radius,
            ne: radius,
            sw: 0,
            se: 0,
        },
        theme.banner_top,
    );
    p.rect_filled(bot_rect, egui::CornerRadius::ZERO, theme.banner_bottom);

    if theme.is_completionist {
        // Subtle geometric facets unique to each World/Layer completionist theme
        let clip = ui.painter().with_clip_rect(rect);
        let steps = 5usize;
        for i in 0..steps {
            let h = theme.pattern_seed.wrapping_add((i as u64).wrapping_mul(2654435761));
            let fx = ((h & 0xFFFF) as f32 / 65535.0) * rect.width();
            let fy = (((h >> 16) & 0xFFFF) as f32 / 65535.0) * rect.height();
            let rad = 14.0 + (((h >> 32) & 0xFF) as f32 / 255.0) * 24.0;
            let sides = if (h >> 40) & 1 == 0 { 6 } else { 4 };
            let pts = regular_polygon(
                egui::pos2(rect.left() + fx, rect.top() + fy),
                rad,
                sides,
                0.25 * (i as f32),
            );
            clip.add(egui::Shape::convex_polygon(
                pts,
                theme.accent.gamma_multiply(0.11),
                Stroke::new(1.0_f32, theme.accent.gamma_multiply(0.24)),
            ));
        }
    }

    p.line_segment(
        [
            egui::pos2(rect.left(), rect.bottom()),
            egui::pos2(rect.right(), rect.bottom()),
        ],
        Stroke::new(1.0_f32, theme.border.gamma_multiply(0.6)),
    );
}

/// Transforme des octets d'image (PNG/JPEG/WEBP/TIFF/GIF) en avatar carré masqué en cercle.
pub fn circular_avatar_image(bytes: &[u8]) -> Result<egui::ColorImage, String> {
    let frames = super::decode_image(bytes)?;
    let frame = frames
        .into_iter()
        .next()
        .ok_or_else(|| "Empty image".to_owned())?;
    let [w, h] = frame.size;
    let img = image::RgbaImage::from_raw(w as u32, h as u32, frame.rgba)
        .ok_or_else(|| "Invalid RGBA buffer".to_owned())?;

    let side = w.min(h) as u32;
    let x0 = (w as u32 - side) / 2;
    let y0 = (h as u32 - side) / 2;
    let cropped = image::imageops::crop_imm(&img, x0, y0, side, side).to_image();

    const TARGET: u32 = 160;
    let mut resized = image::imageops::resize(
        &cropped,
        TARGET,
        TARGET,
        image::imageops::FilterType::Triangle,
    );

    let center = (TARGET as f32 - 1.0) * 0.5;
    let radius = TARGET as f32 * 0.5 - 0.5;
    for y in 0..TARGET {
        for x in 0..TARGET {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let alpha_factor = (radius + 0.5 - dist).clamp(0.0, 1.0);
            let px = resized.get_pixel_mut(x, y);
            px[3] = ((px[3] as f32) * alpha_factor).round() as u8;
        }
    }

    Ok(egui::ColorImage::from_rgba_unmultiplied(
        [TARGET as usize, TARGET as usize],
        resized.as_raw(),
    ))
}

/// Couleur principale associée à un monde.
pub fn world_accent(world: &str) -> Color32 {
    let lower = world.to_lowercase();
    if lower.contains("earth") || lower.contains("overworld") || lower.contains("terra") {
        Color32::from_rgb(102, 204, 138)
    } else if lower.contains("nether") || lower.contains("inferno") || lower.contains("hell") {
        Color32::from_rgb(235, 108, 92)
    } else if lower.contains("end") || lower.contains("void") || lower.contains("abyss") {
        Color32::from_rgb(179, 136, 255)
    } else if lower.contains("frost") || lower.contains("ice") || lower.contains("glaci") {
        Color32::from_rgb(112, 214, 247)
    } else if lower.contains("solar") || lower.contains("sun") || lower.contains("star") {
        Color32::from_rgb(245, 194, 92)
    } else if lower.contains("azure") || lower.contains("ocean") || lower.contains("aqua") {
        Color32::from_rgb(96, 168, 247)
    } else {
        const PALETTE: [Color32; 8] = [
            Color32::from_rgb(122, 162, 247),
            Color32::from_rgb(126, 196, 146),
            Color32::from_rgb(224, 192, 112),
            Color32::from_rgb(187, 154, 247),
            Color32::from_rgb(125, 207, 255),
            Color32::from_rgb(247, 118, 142),
            Color32::from_rgb(255, 158, 100),
            Color32::from_rgb(115, 218, 202),
        ];
        PALETTE[(hash_str(world) as usize) % PALETTE.len()]
    }
}

/// Couleur d'un badge de couche dérivée du monde et du nom de couche.
pub fn layer_accent(world: &str, layer: &str) -> Color32 {
    let base = world_accent(world);
    let h = hash_str(layer);
    let shift = ((h % 5) as i16 - 2) * 14;
    Color32::from_rgb(
        (base.r() as i16 + shift).clamp(70, 250) as u8,
        (base.g() as i16 - shift / 2).clamp(70, 250) as u8,
        (base.b() as i16 + (shift / 2)).clamp(70, 250) as u8,
    )
}

fn hash_str(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn regular_polygon(center: Pos2, radius: f32, sides: usize, rotation_rad: f32) -> Vec<Pos2> {
    (0..sides)
        .map(|i| {
            let angle = rotation_rad + (i as f32) * std::f32::consts::TAU / (sides as f32);
            Pos2::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            )
        })
        .collect()
}

fn star_points(center: Pos2, outer_r: f32, inner_r: f32, points: usize, rot: f32) -> Vec<Pos2> {
    let mut pts = Vec::with_capacity(points * 2);
    for i in 0..(points * 2) {
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        let angle = rot + (i as f32) * std::f32::consts::PI / (points as f32);
        pts.push(Pos2::new(
            center.x + r * angle.cos(),
            center.y + r * angle.sin(),
        ));
    }
    pts
}

fn monogram(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    if words.len() >= 2 {
        let a = words[0].chars().find(|c| c.is_alphanumeric());
        let b = words[1].chars().find(|c| c.is_alphanumeric());
        if let (Some(ca), Some(cb)) = (a, b) {
            return format!("{}{}", ca.to_uppercase(), cb.to_uppercase());
        }
    }
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_owned())
}

/// Draws a polished crystalline/medallion layer badge (with special styling for Cave Exclusive).
pub fn paint_layer_badge(ui: &Ui, rect: Rect, world: &str, layer: &str, unlocked: bool) {
    let p = ui.painter();
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.47;
    let is_cave_excl = layer.eq_ignore_ascii_case("cave exclusive");
    let accent = if is_cave_excl {
        t::lerp_color(world_accent(world), Color32::from_rgb(188, 128, 255), 0.55)
    } else {
        layer_accent(world, layer)
    };
    let highlight = t::lerp_color(accent, Color32::WHITE, 0.45);
    let deep = t::lerp_color(accent, Color32::from_rgb(10, 12, 18), 0.55);
    let shape_kind = if is_cave_excl { 1 } else { hash_str(layer) % 4 };

    let poly = |rad: f32| -> Vec<Pos2> {
        match shape_kind {
            0 => regular_polygon(c, rad, 6, -std::f32::consts::FRAC_PI_2),
            1 => vec![
                Pos2::new(c.x, c.y - rad),
                Pos2::new(c.x + rad * 0.80, c.y),
                Pos2::new(c.x, c.y + rad),
                Pos2::new(c.x - rad * 0.80, c.y),
            ],
            2 => vec![
                Pos2::new(c.x - rad * 0.82, c.y - rad * 0.72),
                Pos2::new(c.x + rad * 0.82, c.y - rad * 0.72),
                Pos2::new(c.x + rad * 0.82, c.y + rad * 0.14),
                Pos2::new(c.x, c.y + rad * 0.96),
                Pos2::new(c.x - rad * 0.82, c.y + rad * 0.14),
            ],
            _ => regular_polygon(c, rad, 8, std::f32::consts::FRAC_PI_8),
        }
    };

    if unlocked {
        p.circle_filled(c, r * 1.15, accent.gamma_multiply(0.10));
        p.circle_filled(c, r * 0.92, accent.gamma_multiply(0.16));
    }

    let stroke_w = (r * 0.12).clamp(1.2, 2.4);
    p.add(egui::Shape::convex_polygon(
        poly(r),
        if unlocked { deep } else { t::sunken() },
        Stroke::new(
            stroke_w,
            if unlocked {
                highlight
            } else {
                t::border().gamma_multiply(1.2)
            },
        ),
    ));

    // Inner beveled rim
    p.add(egui::Shape::convex_polygon(
        poly(r * 0.78),
        if unlocked {
            accent.gamma_multiply(0.92)
        } else {
            t::raised()
        },
        Stroke::new(
            (r * 0.06).clamp(0.8, 1.4),
            if unlocked {
                highlight.gamma_multiply(0.65)
            } else {
                Color32::TRANSPARENT
            },
        ),
    ));

    // Top-left crystal facet shine
    if unlocked {
        let top_facet = vec![
            Pos2::new(c.x, c.y - r * 0.70),
            Pos2::new(c.x + r * 0.42, c.y - r * 0.18),
            Pos2::new(c.x - r * 0.42, c.y - r * 0.18),
        ];
        p.add(egui::Shape::convex_polygon(
            top_facet,
            Color32::WHITE.gamma_multiply(0.22),
            Stroke::NONE,
        ));
    }

    let glyph = if is_cave_excl {
        "CE".to_owned()
    } else {
        monogram(layer)
    };
    let font_size = (r * (if glyph.len() > 1 { 0.54 } else { 0.68 })).max(8.5);
    if unlocked {
        p.text(
            c + Vec2::new(0.0, 1.4),
            Align2::CENTER_CENTER,
            &glyph,
            FontId::proportional(font_size),
            Color32::from_black_alpha(110),
        );
    }
    p.text(
        c + Vec2::new(0.0, 0.5),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(font_size),
        if unlocked {
            Color32::from_rgb(248, 250, 255)
        } else {
            t::faint()
        },
    );
}

/// Draws a prestigious crowned world medallion badge.
pub fn paint_world_badge(ui: &Ui, rect: Rect, world: &str, unlocked: bool) {
    let p = ui.painter();
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.47;
    let accent = world_accent(world);
    let highlight = t::lerp_color(accent, Color32::WHITE, 0.45);
    let deep = t::lerp_color(accent, Color32::from_rgb(10, 12, 18), 0.55);
    let gold = Color32::from_rgb(248, 206, 88);
    let gold_hi = Color32::from_rgb(255, 240, 178);
    let rim_col = if unlocked { gold } else { t::border() };

    if unlocked {
        p.circle_filled(c, r * 1.18, gold.gamma_multiply(0.10));
        p.circle_filled(c, r * 1.00, accent.gamma_multiply(0.18));
    }

    // 8-point starburst behind medallion
    let rays = star_points(c, r * 1.04, r * 0.78, 8, -std::f32::consts::FRAC_PI_2);
    for i in 0..8 {
        let a = rays[i * 2];
        let prev = rays[(i * 2 + 15) % 16];
        let next = rays[i * 2 + 1];
        p.add(egui::Shape::convex_polygon(
            vec![prev, a, next, c],
            if unlocked {
                if i % 2 == 0 {
                    gold.gamma_multiply(0.88)
                } else {
                    t::lerp_color(gold, accent, 0.35).gamma_multiply(0.75)
                }
            } else {
                t::raised()
            },
            Stroke::new(
                (r * 0.045).clamp(0.7, 1.4),
                if unlocked { gold_hi } else { t::border() },
            ),
        ));
    }

    // Outer metallic ring
    p.circle_filled(c, r * 0.80, if unlocked { deep } else { t::raised() });
    p.circle_stroke(
        c,
        r * 0.80,
        Stroke::new((r * 0.11).clamp(1.6, 3.2), rim_col),
    );
    if unlocked {
        p.circle_stroke(
            c,
            r * 0.70,
            Stroke::new((r * 0.045).clamp(0.8, 1.4), highlight.gamma_multiply(0.65)),
        );
    }

    // Inner gemstone core
    p.circle_filled(
        c,
        r * 0.64,
        if unlocked {
            accent
        } else {
            t::sunken()
        },
    );
    if unlocked {
        // Upper glossy highlight arc
        let gloss_c = Pos2::new(c.x - r * 0.12, c.y - r * 0.22);
        p.circle_filled(gloss_c, r * 0.32, Color32::WHITE.gamma_multiply(0.20));
    }

    // Top crown star
    if unlocked {
        let top = Pos2::new(c.x, c.y - r * 0.88);
        let crown_r = (r * 0.23).max(3.5);
        let star = star_points(top, crown_r, crown_r * 0.44, 4, -std::f32::consts::FRAC_PI_2);
        p.add(egui::Shape::convex_polygon(
            star,
            gold_hi,
            Stroke::new(1.0_f32, gold),
        ));
    }

    let glyph = monogram(world);
    let font_size = (r * (if glyph.len() > 1 { 0.56 } else { 0.68 })).max(10.0);
    if unlocked {
        p.text(
            c + Vec2::new(0.0, 1.5),
            Align2::CENTER_CENTER,
            &glyph,
            FontId::proportional(font_size),
            Color32::from_black_alpha(120),
        );
    }
    p.text(
        c + Vec2::new(0.0, 0.5),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(font_size),
        if unlocked {
            Color32::from_rgb(250, 252, 255)
        } else {
            t::muted().gamma_multiply(0.6)
        },
    );
}

/// Dessine l'avatar utilisateur (texture circulaire ou initiales par défaut) avec bordure Discord.
pub fn paint_avatar(
    ui: &Ui,
    rect: Rect,
    texture: Option<&egui::TextureHandle>,
    pseudo: &str,
    border_color: Color32,
) {
    let p = ui.painter();
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;

    if let Some(tex) = texture {
        p.circle_filled(c, r, t::sunken());
        p.image(
            tex.id(),
            rect,
            Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        p.circle_filled(c, r, t::accent().gamma_multiply(0.28));
        let label = monogram(if pseudo.trim().is_empty() {
            "RE"
        } else {
            pseudo.trim()
        });
        p.text(
            c,
            Align2::CENTER_CENTER,
            label,
            FontId::proportional((r * 0.72).max(12.0)),
            t::text(),
        );
    }
    p.circle_stroke(c, r, Stroke::new(3.0_f32, border_color));
}
