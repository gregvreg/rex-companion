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

pub const PROFILE_THEMES: [ProfileTheme; 7] = [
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
        label: "Or Astral",
        banner_top: Color32::from_rgb(138, 102, 34),
        banner_bottom: Color32::from_rgb(68, 48, 18),
        accent: Color32::from_rgb(232, 196, 104),
        card_tint: Color32::from_rgb(28, 25, 20),
        border: Color32::from_rgb(168, 132, 56),
    },
    ProfileTheme {
        id: "emeraude",
        label: "Émeraude",
        banner_top: Color32::from_rgb(32, 108, 72),
        banner_bottom: Color32::from_rgb(18, 56, 38),
        accent: Color32::from_rgb(104, 212, 152),
        card_tint: Color32::from_rgb(19, 28, 23),
        border: Color32::from_rgb(56, 142, 98),
    },
    ProfileTheme {
        id: "amethyste",
        label: "Améthyste",
        banner_top: Color32::from_rgb(92, 54, 138),
        banner_bottom: Color32::from_rgb(46, 26, 74),
        accent: Color32::from_rgb(187, 144, 248),
        card_tint: Color32::from_rgb(25, 21, 34),
        border: Color32::from_rgb(122, 82, 178),
    },
    ProfileTheme {
        id: "rubis",
        label: "Rubis",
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
        label: "Obsidienne",
        banner_top: Color32::from_rgb(48, 52, 60),
        banner_bottom: Color32::from_rgb(24, 26, 30),
        accent: Color32::from_rgb(196, 202, 214),
        card_tint: Color32::from_rgb(18, 19, 22),
        border: Color32::from_rgb(82, 88, 98),
    },
];

pub fn profile_theme(id: &str) -> &'static ProfileTheme {
    PROFILE_THEMES
        .iter()
        .find(|pt| pt.id == id)
        .unwrap_or(&PROFILE_THEMES[0])
}

/// Transforme des octets d'image (PNG/JPEG/WEBP/TIFF/GIF) en avatar carré masqué en cercle.
pub fn circular_avatar_image(bytes: &[u8]) -> Result<egui::ColorImage, String> {
    let frames = super::decode_image(bytes)?;
    let frame = frames
        .into_iter()
        .next()
        .ok_or_else(|| "Image vide".to_owned())?;
    let [w, h] = frame.size;
    let img = image::RgbaImage::from_raw(w as u32, h as u32, frame.rgba)
        .ok_or_else(|| "Tampon RGBA invalide".to_owned())?;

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

/// Dessine un badge de couche style Discord (écusson / hexagone / cristal).
pub fn paint_layer_badge(ui: &Ui, rect: Rect, world: &str, layer: &str, unlocked: bool) {
    let p = ui.painter();
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.46;
    let accent = layer_accent(world, layer);
    let shape_kind = hash_str(layer) % 4;

    let fill = if unlocked {
        accent.gamma_multiply(0.22)
    } else {
        t::sunken()
    };
    let core_fill = if unlocked {
        accent.gamma_multiply(0.85)
    } else {
        t::raised()
    };
    let stroke_col = if unlocked {
        accent
    } else {
        t::border().gamma_multiply(1.2)
    };
    let stroke_w = (r * 0.13).clamp(1.2, 2.4);

    let pts = match shape_kind {
        // Hexagone vertical
        0 => regular_polygon(c, r, 6, -std::f32::consts::FRAC_PI_2),
        // Losange / cristal
        1 => vec![
            Pos2::new(c.x, c.y - r),
            Pos2::new(c.x + r * 0.82, c.y),
            Pos2::new(c.x, c.y + r),
            Pos2::new(c.x - r * 0.82, c.y),
        ],
        // Écusson
        2 => vec![
            Pos2::new(c.x - r * 0.82, c.y - r * 0.72),
            Pos2::new(c.x + r * 0.82, c.y - r * 0.72),
            Pos2::new(c.x + r * 0.82, c.y + r * 0.12),
            Pos2::new(c.x, c.y + r * 0.96),
            Pos2::new(c.x - r * 0.82, c.y + r * 0.12),
        ],
        // Octogone
        _ => regular_polygon(c, r, 8, std::f32::consts::FRAC_PI_8),
    };

    if unlocked {
        // Halo discret style badge Discord
        p.circle_filled(c, r * 1.05, accent.gamma_multiply(0.12));
    }
    p.add(egui::Shape::convex_polygon(
        pts.clone(),
        fill,
        Stroke::new(stroke_w, stroke_col),
    ));

    // Coeur interne
    let inner_r = r * 0.64;
    let inner_pts = match shape_kind {
        0 => regular_polygon(c, inner_r, 6, -std::f32::consts::FRAC_PI_2),
        1 => vec![
            Pos2::new(c.x, c.y - inner_r),
            Pos2::new(c.x + inner_r * 0.82, c.y),
            Pos2::new(c.x, c.y + inner_r),
            Pos2::new(c.x - inner_r * 0.82, c.y),
        ],
        2 => vec![
            Pos2::new(c.x - inner_r * 0.82, c.y - inner_r * 0.72),
            Pos2::new(c.x + inner_r * 0.82, c.y - inner_r * 0.72),
            Pos2::new(c.x + inner_r * 0.82, c.y + inner_r * 0.12),
            Pos2::new(c.x, c.y + inner_r * 0.96),
            Pos2::new(c.x - inner_r * 0.82, c.y + inner_r * 0.12),
        ],
        _ => regular_polygon(c, inner_r, 8, std::f32::consts::FRAC_PI_8),
    };
    p.add(egui::Shape::convex_polygon(
        inner_pts,
        core_fill,
        Stroke::NONE,
    ));

    // Reflet / symbole central
    if unlocked {
        let shine = Pos2::new(c.x - r * 0.24, c.y - r * 0.28);
        p.circle_filled(shine, (r * 0.16).max(1.5), Color32::WHITE.gamma_multiply(0.45));
    }

    let glyph = monogram(layer);
    let font_size = (r * (if glyph.len() > 1 { 0.56 } else { 0.70 })).max(8.5);
    p.text(
        c + Vec2::new(0.0, 0.5),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(font_size),
        if unlocked {
            Color32::from_rgb(16, 19, 24)
        } else {
            t::faint()
        },
    );
}

/// Dessine un grand badge de monde style Discord (médaillon couronné / étoilé, plus imposant).
pub fn paint_world_badge(ui: &Ui, rect: Rect, world: &str, unlocked: bool) {
    let p = ui.painter();
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.46;
    let accent = world_accent(world);
    let rim_col = if unlocked { t::gold() } else { t::border() };

    if unlocked {
        p.circle_filled(c, r * 1.12, t::gold().gamma_multiply(0.12));
        p.circle_filled(c, r * 0.98, accent.gamma_multiply(0.18));
    }

    // Couronne / rayons extérieurs (étoile à 8 branches derrière le médaillon)
    let rays = star_points(c, r * 1.02, r * 0.78, 8, -std::f32::consts::FRAC_PI_2);
    for i in 0..8 {
        let a = rays[i * 2];
        let prev = rays[(i * 2 + 15) % 16];
        let next = rays[i * 2 + 1];
        p.add(egui::Shape::convex_polygon(
            vec![prev, a, next, c],
            if unlocked {
                t::gold().gamma_multiply(0.75)
            } else {
                t::raised()
            },
            Stroke::new(
                (r * 0.05).clamp(0.8, 1.5),
                if unlocked { t::gold() } else { t::border() },
            ),
        ));
    }

    // Anneau principal
    p.circle_filled(c, r * 0.78, if unlocked { t::sunken() } else { t::raised() });
    p.circle_stroke(
        c,
        r * 0.78,
        Stroke::new((r * 0.11).clamp(1.5, 3.2), rim_col),
    );

    // Coeur coloré du monde
    p.circle_filled(
        c,
        r * 0.62,
        if unlocked {
            accent
        } else {
            t::sunken()
        },
    );

    // Petite couronne / étoile au sommet du médaillon
    if unlocked {
        let top = Pos2::new(c.x, c.y - r * 0.86);
        let crown_r = (r * 0.22).max(3.5);
        let star = star_points(top, crown_r, crown_r * 0.45, 4, -std::f32::consts::FRAC_PI_2);
        p.add(egui::Shape::convex_polygon(
            star,
            t::gold(),
            Stroke::new(1.0_f32, Color32::from_rgb(255, 240, 185)),
        ));
    }

    // Monogramme du monde au centre
    let glyph = monogram(world);
    let font_size = (r * (if glyph.len() > 1 { 0.56 } else { 0.68 })).max(10.0);
    p.text(
        c + Vec2::new(0.0, 0.5),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(font_size),
        if unlocked {
            Color32::from_rgb(14, 17, 22)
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
