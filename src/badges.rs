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

pub fn profile_theme(id: &str) -> &'static ProfileTheme {
    PROFILE_THEMES
        .iter()
        .find(|pt| pt.id == id)
        .unwrap_or(&PROFILE_THEMES[0])
}

pub fn paint_profile_banner(ui: &Ui, rect: Rect, radius: u8, theme: &ProfileTheme) {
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

/// Encodes a local image file as a compact 80×80 JPEG `data:image/jpeg;base64,...` URI
/// so avatars picked from disk sync to Supabase and display for all players in Chat & Profiles.
pub fn encode_avatar_data_uri(path: &str) -> Option<String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("data:image/")
    {
        return Some(trimmed.to_owned());
    }
    let bytes = std::fs::read(trimmed).ok()?;
    let frames = super::decode_image(&bytes).ok()?;
    let frame = frames.into_iter().next()?;
    let [w, h] = frame.size;
    let img = image::RgbaImage::from_raw(w as u32, h as u32, frame.rgba)?;
    let side = w.min(h) as u32;
    let x0 = (w as u32 - side) / 2;
    let y0 = (h as u32 - side) / 2;
    let cropped = image::imageops::crop_imm(&img, x0, y0, side, side).to_image();
    let resized = image::imageops::resize(
        &cropped,
        80,
        80,
        image::imageops::FilterType::Triangle,
    );
    let rgb = image::DynamicImage::ImageRgba8(resized).to_rgb8();
    let mut out = std::io::Cursor::new(Vec::new());
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 78);
    enc.encode_image(&rgb).ok()?;
    let b64 = b64_encode(out.get_ref());
    Some(format!("data:image/jpeg;base64,{b64}"))
}

/// Decodes a `data:image/...;base64,...` URI into raw image bytes.
pub fn decode_data_uri(uri: &str) -> Option<Vec<u8>> {
    let rest = uri.strip_prefix("data:image/")?;
    let (_, payload) = rest.split_once(";base64,")?;
    b64_decode(payload)
}

fn b64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn b64_decode(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for b in input.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return None,
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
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

/// Draws a unique thematic medallion badge tailored to each Layer type & World palette.
pub fn paint_layer_badge(ui: &Ui, rect: Rect, world: &str, layer: &str, unlocked: bool) {
    let p = ui.painter();
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.47;
    let lower = layer.to_lowercase();
    let is_cave_excl = lower == "cave exclusive" || lower.contains("cave");
    let is_core = lower.contains("core");
    let is_mantle = lower.contains("mantle") || lower.contains("magma") || lower.contains("lava");
    let is_rocc = lower == "rocc" || lower.contains("boulder") || lower.contains("granite");
    let is_ice = lower.contains("ice")
        || lower.contains("frost")
        || lower.contains("snow")
        || lower.contains("glaci");
    let is_void = lower.contains("void")
        || lower.contains("abyss")
        || lower.contains("shadow")
        || lower.contains("dark");
    let is_stone = lower.contains("stone")
        || lower.contains("basalt")
        || lower.contains("slate")
        || lower.contains("obsidian");

    let accent = if is_cave_excl {
        t::lerp_color(world_accent(world), Color32::from_rgb(196, 128, 255), 0.55)
    } else if is_core {
        t::lerp_color(world_accent(world), Color32::from_rgb(255, 138, 64), 0.45)
    } else if is_ice {
        t::lerp_color(world_accent(world), Color32::from_rgb(126, 226, 255), 0.55)
    } else if is_void {
        t::lerp_color(world_accent(world), Color32::from_rgb(154, 108, 255), 0.50)
    } else {
        layer_accent(world, layer)
    };
    let highlight = t::lerp_color(accent, Color32::WHITE, 0.48);
    let deep = t::lerp_color(accent, Color32::from_rgb(10, 12, 18), 0.58);

    let shape_kind = if is_cave_excl {
        1
    } else if is_core {
        4
    } else if is_mantle {
        2
    } else if is_rocc {
        3
    } else if is_stone {
        0
    } else if is_ice {
        1
    } else {
        (hash_str(&format!("{world}:{layer}")) % 4) as u8
    };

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
            3 => regular_polygon(c, rad, 8, std::f32::consts::FRAC_PI_8),
            _ => regular_polygon(c, rad, 12, 0.0),
        }
    };

    if unlocked {
        p.circle_filled(c, r * 1.15, accent.gamma_multiply(0.10));
        p.circle_filled(c, r * 0.92, accent.gamma_multiply(0.16));
    }

    let stroke_w = (r * 0.12).clamp(1.2, 2.3);
    if shape_kind == 4 {
        p.circle_filled(c, r, if unlocked { deep } else { t::sunken() });
        p.circle_stroke(
            c,
            r,
            Stroke::new(stroke_w, if unlocked { highlight } else { t::border() }),
        );
        p.circle_filled(
            c,
            r * 0.76,
            if unlocked {
                accent.gamma_multiply(0.90)
            } else {
                t::raised()
            },
        );
    } else {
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
        p.add(egui::Shape::convex_polygon(
            poly(r * 0.78),
            if unlocked {
                accent.gamma_multiply(0.90)
            } else {
                t::raised()
            },
            Stroke::new(
                (r * 0.06).clamp(0.7, 1.3),
                if unlocked {
                    highlight.gamma_multiply(0.6)
                } else {
                    Color32::TRANSPARENT
                },
            ),
        ));
    }

    let motif_col = if unlocked {
        Color32::WHITE.gamma_multiply(0.28)
    } else {
        t::faint().gamma_multiply(0.20)
    };
    if is_cave_excl {
        let stalactite = vec![
            Pos2::new(c.x - r * 0.34, c.y - r * 0.56),
            Pos2::new(c.x + r * 0.34, c.y - r * 0.56),
            Pos2::new(c.x, c.y + r * 0.12),
        ];
        p.add(egui::Shape::convex_polygon(
            stalactite,
            motif_col,
            Stroke::NONE,
        ));
    } else if is_core {
        p.circle_stroke(c, r * 0.50, Stroke::new((r * 0.09).clamp(0.9, 1.8), motif_col));
        p.circle_filled(c, r * 0.24, motif_col);
    } else if is_mantle {
        p.line_segment(
            [
                Pos2::new(c.x - r * 0.44, c.y - r * 0.10),
                Pos2::new(c.x, c.y - r * 0.42),
            ],
            Stroke::new((r * 0.11).clamp(1.0, 2.0), motif_col),
        );
        p.line_segment(
            [
                Pos2::new(c.x, c.y - r * 0.42),
                Pos2::new(c.x + r * 0.44, c.y - r * 0.10),
            ],
            Stroke::new((r * 0.11).clamp(1.0, 2.0), motif_col),
        );
    } else if is_ice {
        let s = r * 0.50;
        p.line_segment(
            [Pos2::new(c.x, c.y - s), Pos2::new(c.x, c.y + s)],
            Stroke::new(1.1_f32, motif_col),
        );
        p.line_segment(
            [Pos2::new(c.x - s * 0.75, c.y), Pos2::new(c.x + s * 0.75, c.y)],
            Stroke::new(1.1_f32, motif_col),
        );
    } else if is_void {
        p.circle_stroke(c, r * 0.46, Stroke::new(1.4_f32, motif_col));
    } else if unlocked {
        let top_facet = vec![
            Pos2::new(c.x, c.y - r * 0.68),
            Pos2::new(c.x + r * 0.42, c.y - r * 0.18),
            Pos2::new(c.x - r * 0.42, c.y - r * 0.18),
        ];
        p.add(egui::Shape::convex_polygon(
            top_facet,
            motif_col,
            Stroke::NONE,
        ));
    }

    let glyph = if lower == "cave exclusive" {
        "CE".to_owned()
    } else {
        monogram(layer)
    };
    let font_size = (r * (if glyph.len() > 1 { 0.52 } else { 0.66 })).max(8.5);
    if unlocked {
        p.text(
            c + Vec2::new(0.0, 1.3),
            Align2::CENTER_CENTER,
            &glyph,
            FontId::proportional(font_size),
            Color32::from_black_alpha(120),
        );
    }
    p.text(
        c + Vec2::new(0.0, 0.4),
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

/// Draws a prestigious crowned world medallion badge with a unique emblem per World.
pub fn paint_world_badge(ui: &Ui, rect: Rect, world: &str, unlocked: bool) {
    let p = ui.painter();
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.47;
    let lower = world.to_lowercase();
    let accent = world_accent(world);
    let highlight = t::lerp_color(accent, Color32::WHITE, 0.48);
    let deep = t::lerp_color(accent, Color32::from_rgb(10, 12, 18), 0.56);
    let gold = Color32::from_rgb(248, 206, 88);
    let gold_hi = Color32::from_rgb(255, 240, 178);
    let rim_col = if unlocked { gold } else { t::border() };

    if unlocked {
        p.circle_filled(c, r * 1.18, gold.gamma_multiply(0.10));
        p.circle_filled(c, r * 1.00, accent.gamma_multiply(0.18));
    }

    let ray_count = if lower.contains("solar") || lower.contains("sun") || lower.contains("inferno")
    {
        12
    } else if lower.contains("frost") || lower.contains("ice") || lower.contains("glaci") {
        6
    } else if lower.contains("luna") || lower.contains("moon") {
        5
    } else {
        match hash_str(world) % 3 {
            0 => 8,
            1 => 6,
            _ => 10,
        }
    };
    let rays = star_points(c, r * 1.04, r * 0.78, ray_count, -std::f32::consts::FRAC_PI_2);
    let total_pts = ray_count * 2;
    for i in 0..ray_count {
        let a = rays[i * 2];
        let prev = rays[(i * 2 + total_pts - 1) % total_pts];
        let next = rays[i * 2 + 1];
        p.add(egui::Shape::convex_polygon(
            vec![prev, a, next, c],
            if unlocked {
                if i % 2 == 0 {
                    gold.gamma_multiply(0.88)
                } else {
                    t::lerp_color(gold, accent, 0.38).gamma_multiply(0.76)
                }
            } else {
                t::raised()
            },
            Stroke::new(
                (r * 0.042).clamp(0.7, 1.3),
                if unlocked { gold_hi } else { t::border() },
            ),
        ));
    }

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

    p.circle_filled(
        c,
        r * 0.64,
        if unlocked { accent } else { t::sunken() },
    );

    let wm = if unlocked {
        Color32::WHITE.gamma_multiply(0.24)
    } else {
        t::faint().gamma_multiply(0.18)
    };
    if lower.contains("luna") || lower.contains("moon") {
        p.circle_filled(c + Vec2::new(-r * 0.06, 0.0), r * 0.38, wm);
        p.circle_filled(
            c + Vec2::new(r * 0.12, -r * 0.06),
            r * 0.30,
            if unlocked { accent } else { t::sunken() },
        );
    } else if lower.contains("frost") || lower.contains("ice") || lower.contains("glaci") {
        for k in 0..3 {
            let ang = (k as f32) * std::f32::consts::PI / 3.0;
            let dx = ang.cos() * r * 0.46;
            let dy = ang.sin() * r * 0.46;
            p.line_segment(
                [Pos2::new(c.x - dx, c.y - dy), Pos2::new(c.x + dx, c.y + dy)],
                Stroke::new((r * 0.07).clamp(1.0, 1.8), wm),
            );
        }
    } else if lower.contains("earth") || lower.contains("terra") || lower.contains("overworld") {
        let peak = vec![
            Pos2::new(c.x - r * 0.44, c.y + r * 0.28),
            Pos2::new(c.x - r * 0.10, c.y - r * 0.30),
            Pos2::new(c.x + r * 0.24, c.y + r * 0.28),
        ];
        p.add(egui::Shape::convex_polygon(peak, wm, Stroke::NONE));
    } else if lower.contains("void") || lower.contains("abyss") || lower.contains("end") {
        p.circle_stroke(c, r * 0.42, Stroke::new((r * 0.08).clamp(1.0, 2.0), wm));
    } else if unlocked {
        let gloss_c = Pos2::new(c.x - r * 0.12, c.y - r * 0.22);
        p.circle_filled(gloss_c, r * 0.32, Color32::WHITE.gamma_multiply(0.20));
    }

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

#[derive(Clone, Copy)]
pub struct PlayerTitle {
    pub name: &'static str,
    pub description: &'static str,
    pub requirement: &'static str,
}

pub const PLAYER_TITLES: [PlayerTitle; 4] = [
    PlayerTitle {
        name: "Miner",
        description: "Starting title for new explorers beginning their REx collection.",
        requirement: "Default title (0 layers completed)",
    },
    PlayerTitle {
        name: "Collector",
        description: "Awarded to dedicated hunters who have completed at least one full layer.",
        requirement: "Complete 100% of at least 1 layer",
    },
    PlayerTitle {
        name: "World Master",
        description: "Prestigious title for miners who have conquered an entire world's ore table.",
        requirement: "Complete 100% of at least 1 world",
    },
    PlayerTitle {
        name: "Completionist",
        description: "Ultimate title reserved for legends who have completed every single world in REx.",
        requirement: "Complete 100% of all worlds",
    },
];

pub fn player_title(
    worlds_done: usize,
    total_worlds: usize,
    layers_done: usize,
) -> &'static PlayerTitle {
    if worlds_done == total_worlds && total_worlds > 0 {
        &PLAYER_TITLES[3]
    } else if worlds_done > 0 {
        &PLAYER_TITLES[2]
    } else if layers_done > 0 {
        &PLAYER_TITLES[1]
    } else {
        &PLAYER_TITLES[0]
    }
}

