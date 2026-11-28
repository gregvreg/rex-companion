//! v1.5.0 features: Tracker Analytics & Luck Meter, Farm Sessions, Compact Overlay HUD,
//! Guess the World/Layer Quiz, Zoomed/Silhouette Quiz, and Friend Profile Comparison.

use super::theme as t;
use super::*;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, Margin, Rect, RichText,
    ScrollArea, Sense, Stroke, Ui, Vec2,
};

#[allow(dead_code)]
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub(super) struct FarmSession {
    pub started_at: String,
    pub duration_secs: u64,
    pub start_blocks: u64,
    pub end_blocks: u64,
    pub drops_count: usize,
    pub rarest_drop: String,
    pub note: String,
}

#[derive(PartialEq, Clone, Copy)]
pub(super) enum TrackerTab {
    Feed,
    Analytics,
}

#[derive(PartialEq, Clone, Copy)]
pub(super) enum WlQuizMode {
    World,
    Layer,
}

#[derive(PartialEq, Clone, Copy)]
pub(super) enum ZoomQuizMode {
    Zoomed,
    Silhouette,
}

#[derive(PartialEq, Clone, Copy)]
pub(super) enum CompareTab {
    OnlyMe,
    OnlyFriend,
    Both,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub(super) struct LuckStats {
    pub luck_multiplier: Option<f64>,
    pub sample_pairs: usize,
    pub blocks_tracked: u64,
    pub avg_blocks_per_drop: Option<u64>,
}

#[allow(dead_code)]
pub(super) fn compute_luck_stats(drops: &[discord::DiscordDrop]) -> LuckStats {
    let mut with_blocks: Vec<&discord::DiscordDrop> = drops
        .iter()
        .filter(|d| d.blocks_mined.is_some() && d.rarity_value > 0.0)
        .collect();
    with_blocks.sort_by_key(|d| d.blocks_mined.unwrap_or(0));

    if with_blocks.len() < 2 {
        return LuckStats {
            luck_multiplier: None,
            sample_pairs: 0,
            blocks_tracked: with_blocks
                .last()
                .and_then(|d| d.blocks_mined)
                .unwrap_or(0),
            avg_blocks_per_drop: None,
        };
    }

    let min_b = with_blocks.first().and_then(|d| d.blocks_mined).unwrap_or(0);
    let max_b = with_blocks.last().and_then(|d| d.blocks_mined).unwrap_or(0);
    let span = max_b.saturating_sub(min_b);

    let mut log_ratio_sum = 0.0_f64;
    let mut pairs = 0usize;
    for pair in with_blocks.windows(2) {
        let b0 = pair[0].blocks_mined.unwrap_or(0);
        let b1 = pair[1].blocks_mined.unwrap_or(0);
        let delta = b1.saturating_sub(b0);
        if delta > 0 && pair[1].rarity_value > 0.0 {
            // Expected blocks to hit rarity R is ~R; if delta < R, player was luckier (>1.0x)
            let ratio = (pair[1].rarity_value / delta as f64).clamp(0.02, 50.0);
            log_ratio_sum += ratio.ln();
            pairs += 1;
        }
    }

    let mult = if pairs > 0 {
        Some((log_ratio_sum / pairs as f64).exp())
    } else {
        None
    };
    let avg_b = if span > 0 && with_blocks.len() > 1 {
        Some(span / (with_blocks.len() - 1) as u64)
    } else {
        None
    };

    LuckStats {
        luck_multiplier: mult,
        sample_pairs: pairs,
        blocks_tracked: span,
        avg_blocks_per_drop: avg_b,
    }
}

fn b64url_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity((data.len() * 4).div_ceil(3));
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        }
    }
    out
}

fn b64url_decode(s: &str) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'-' | b'+' => Some(62),
            b'_' | b'/' => Some(63),
            _ => None,
        }
    }
    let bytes: Vec<u8> = s
        .trim()
        .bytes()
        .filter(|b| !b.is_ascii_whitespace() && *b != b'=')
        .collect();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    for chunk in bytes.chunks(4) {
        if chunk.len() < 2 {
            return None;
        }
        let v0 = val(chunk[0])?;
        let v1 = val(chunk[1])?;
        let v2 = match chunk.get(2) {
            Some(&b) => val(b)?,
            None => 0,
        };
        let v3 = match chunk.get(3) {
            Some(&b) => val(b)?,
            None => 0,
        };
        let n = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push(((n >> 16) & 0xFF) as u8);
        if chunk.len() > 2 {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if chunk.len() > 3 {
            out.push((n & 0xFF) as u8);
        }
    }
    Some(out)
}

fn sorted_unique_ore_keys(ores: &[Ore]) -> Vec<String> {
    let mut keys: Vec<String> = ores
        .iter()
        .map(|o| completion_key(&o.world, &o.name))
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

pub(super) fn encode_friend_code(name: &str, completed: &HashSet<String>, ores: &[Ore]) -> String {
    let keys = sorted_unique_ore_keys(ores);
    let mut bits = vec![0u8; keys.len().div_ceil(8)];
    for (idx, key) in keys.iter().enumerate() {
        if completed.contains(key) {
            bits[idx / 8] |= 1 << (idx % 8);
        }
    }
    let clean_name = name.trim().replace('|', " ");
    let clean_name = if clean_name.is_empty() {
        "Explorer".to_owned()
    } else {
        clean_name.chars().take(28).collect()
    };
    format!("REX1:{}|{}", b64url_encode(clean_name.as_bytes()), b64url_encode(&bits))
}

pub(super) fn decode_friend_code(
    input: &str,
    ores: &[Ore],
) -> Result<(String, HashSet<String>), String> {
    let trimmed = input.trim();
    if let Some(rest) = trimmed.strip_prefix("REX1:") {
        let (name_b64, bits_b64) = rest
            .split_once('|')
            .ok_or_else(|| "Invalid REX1 friend code format.".to_owned())?;
        let name_bytes = b64url_decode(name_b64).ok_or_else(|| "Invalid name encoding.".to_owned())?;
        let name = String::from_utf8(name_bytes).unwrap_or_else(|_| "Friend".into());
        let bits = b64url_decode(bits_b64).ok_or_else(|| "Invalid collection bitset.".to_owned())?;
        let keys = sorted_unique_ore_keys(ores);
        let mut set = HashSet::new();
        for (idx, key) in keys.into_iter().enumerate() {
            if let Some(&byte) = bits.get(idx / 8) {
                if (byte & (1 << (idx % 8))) != 0 {
                    set.insert(key);
                }
            }
        }
        return Ok((if name.trim().is_empty() { "Friend".into() } else { name }, set));
    }
    // Also accept raw save.json content
    let save: Save = serde_json::from_str(trimmed)
        .map_err(|_| "Unrecognized format. Paste a REX1:... code or import a save .json file.".to_owned())?;
    let name = if save.profile_name.trim().is_empty() {
        "Friend".to_owned()
    } else {
        save.profile_name.trim().to_owned()
    };
    Ok((name, save.completed))
}

impl App {
    // ------------------------------------------------------------------
    // Tracker: Analytics (Globals Curve, Drops Timeline, Pickaxe %, Tier/World)
    // ------------------------------------------------------------------

    pub(super) fn tracker_analytics(&mut self, ui: &mut Ui) {
        let drops = &self.save.discord_drops;
        if drops.is_empty() {
            t::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("No drops recorded yet — sync Discord Tracker to unlock analytics, Globals curves, and Pickaxe stats.")
                        .color(t::muted()),
                );
            });
            return;
        }

        let ore_tiers: HashMap<String, String> = self
            .data
            .ores
            .iter()
            .map(|o| (completion_key(&o.world, &o.name), o.tier.clone()))
            .collect();

        let total_drops = drops.len();
        let global_drops: Vec<&discord::DiscordDrop> = drops
            .iter()
            .filter(|d| {
                let tier = ore_tiers.get(&d.ore_key).map(String::as_str).unwrap_or("");
                is_global_drop(tier, d.variant)
            })
            .collect();
        let globals_count = global_drops.len();
        let global_rate = if total_drops > 0 {
            (globals_count as f64 / total_drops as f64) * 100.0
        } else {
            0.0
        };

        // Pickaxe comparator: count, globals, and rarest drop per pickaxe (first element of loadout)
        let mut pickaxe_map: HashMap<String, (usize, usize, String, f64)> = HashMap::new();
        let mut drops_with_pickaxe = 0usize;
        for drop in drops {
            if let Some(pick) = extract_pickaxe(&drop.loadout) {
                let tier = ore_tiers.get(&drop.ore_key).map(String::as_str).unwrap_or("");
                let is_g = is_global_drop(tier, drop.variant);
                let entry = pickaxe_map
                    .entry(pick)
                    .or_insert_with(|| (0, 0, String::new(), 0.0));
                entry.0 += 1;
                if is_g {
                    entry.1 += 1;
                }
                if drop.rarity_value >= entry.3 {
                    entry.3 = drop.rarity_value;
                    let vb = if drop.variant == discord::Variant::Normal {
                        String::new()
                    } else {
                        format!("{} ", drop.variant.badge())
                    };
                    entry.2 = format!("{vb}{} ({})", drop.ore_name, drop.rarity_text);
                }
                drops_with_pickaxe += 1;
            }
        }
        let mut pickaxe_rows: Vec<(String, usize, usize, String)> = pickaxe_map
            .into_iter()
            .map(|(k, (c, g, r, _))| (k, c, g, r))
            .collect();
        pickaxe_rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        ScrollArea::vertical()
            .id_salt("tracker-analytics-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let avail_w = (ui.available_width() - 8.0).max(260.0);

                // 0. Summary Stat Tiles (Globals Counter, Global Rate, Total Drops, Pickaxes)
                let summary_tiles = [
                    ("Globals", globals_count.to_string()),
                    ("Global Rate", format!("{global_rate:.1}%")),
                    ("Total Drops", total_drops.to_string()),
                    ("Pickaxes Used", pickaxe_rows.len().to_string()),
                ];
                let (scols, sw) = pages::grid(avail_w, 165.0, 8.0);
                for chunk in summary_tiles.chunks(scols) {
                    ui.horizontal(|ui| {
                        for (label, value) in chunk {
                            t::stat_tile(ui, label, value, sw - 2.0);
                        }
                    });
                    ui.add_space(6.0);
                }

                ui.add_space(6.0);

                // Compute daily/weekly buckets for BOTH Globals curve and Total Drops timeline
                let now_days = std::time::SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| (d.as_secs() / 86_400) as i64)
                    .unwrap_or(0);
                let buckets_n: usize = if self.analytics_weekly { 12 } else { 14 };
                let mut counts = vec![0usize; buckets_n];
                let mut global_counts = vec![0usize; buckets_n];
                let mut labels: Vec<String> = Vec::with_capacity(buckets_n);

                if self.analytics_weekly {
                    for i in 0..buckets_n {
                        let weeks_ago = (buckets_n - 1 - i) as i64;
                        let day_start = now_days - weeks_ago * 7;
                        let (_, m, d) = civil_from_days(day_start);
                        labels.push(format!("{m:02}/{d:02}"));
                    }
                    for drop in drops {
                        if let Some((y, m, d)) = parse_iso_ymd(&drop.timestamp) {
                            let age = now_days - days_from_civil(y, m, d);
                            if age >= 0 {
                                let w = (age / 7) as usize;
                                if w < buckets_n {
                                    let idx = buckets_n - 1 - w;
                                    counts[idx] += 1;
                                    let tier = ore_tiers
                                        .get(&drop.ore_key)
                                        .map(String::as_str)
                                        .unwrap_or("");
                                    if is_global_drop(tier, drop.variant) {
                                        global_counts[idx] += 1;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    for i in 0..buckets_n {
                        let days_ago = (buckets_n - 1 - i) as i64;
                        let (_, m, d) = civil_from_days(now_days - days_ago);
                        labels.push(format!("{m:02}/{d:02}"));
                    }
                    for drop in drops {
                        if let Some((y, m, d)) = parse_iso_ymd(&drop.timestamp) {
                            let age = now_days - days_from_civil(y, m, d);
                            if age >= 0 && (age as usize) < buckets_n {
                                let idx = buckets_n - 1 - age as usize;
                                counts[idx] += 1;
                                let tier = ore_tiers
                                    .get(&drop.ore_key)
                                    .map(String::as_str)
                                    .unwrap_or("");
                                if is_global_drop(tier, drop.variant) {
                                    global_counts[idx] += 1;
                                }
                            }
                        }
                    }
                }

                // 1. Globals Curve (Line Chart)
                t::card().inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width((avail_w - 34.0).max(220.0));
                    ui.horizontal_wrapped(|ui| {
                        t::section(ui, &format!("🌍 Globals Curve ({globals_count} total)"));
                        ui.add_space(8.0);
                        t::segmented(
                            ui,
                            &mut self.analytics_weekly,
                            &[(false, "Last 14 Days"), (true, "Last 12 Weeks")],
                        );
                    });
                    ui.label(
                        RichText::new(
                            "Globals = Unfathomable / Otherworldly / Imaginary / Zenith, Ionized/Spectral Enigmatic, or Spectral Transcendent.",
                        )
                        .size(11.5)
                        .color(t::faint()),
                    );
                    ui.add_space(8.0);

                    let max_g = global_counts.iter().copied().max().unwrap_or(1).max(1);
                    let chart_w = ui.available_width().max(200.0);
                    let chart_h = 148.0_f32;
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(chart_w, chart_h), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(rect, CornerRadius::same(8), t::sunken());

                    let pad_x = 18.0;
                    let pad_top = 22.0;
                    let pad_bot = 24.0;
                    let plot_w = (rect.width() - pad_x * 2.0).max(40.0);
                    let plot_h = (rect.height() - pad_top - pad_bot).max(40.0);
                    let bottom_y = rect.bottom() - pad_bot;

                    // Subtle horizontal gridlines
                    for g in 0..=2 {
                        let gy = bottom_y - (g as f32 / 2.0) * plot_h;
                        p.line_segment(
                            [egui::pos2(rect.left() + pad_x, gy), egui::pos2(rect.right() - pad_x, gy)],
                            Stroke::new(0.8_f32, t::border().gamma_multiply(0.45)),
                        );
                    }

                    let step = if buckets_n > 1 {
                        plot_w / (buckets_n - 1) as f32
                    } else {
                        plot_w
                    };
                    let mut pts: Vec<egui::Pos2> = Vec::with_capacity(buckets_n);
                    for (i, &c) in global_counts.iter().enumerate() {
                        let x = rect.left() + pad_x + i as f32 * step;
                        let y = bottom_y - (c as f32 / max_g as f32) * plot_h;
                        pts.push(egui::pos2(x, y));
                    }

                    // Line curve
                    if pts.len() >= 2 {
                        p.add(egui::Shape::line(
                            pts.clone(),
                            Stroke::new(2.5_f32, t::gold()),
                        ));
                    }
                    // Points + value labels + x labels
                    for (i, pt) in pts.iter().enumerate() {
                        let c = global_counts[i];
                        p.circle_filled(
                            *pt,
                            if c > 0 { 4.2 } else { 2.5 },
                            if c > 0 { t::gold() } else { t::border() },
                        );
                        if c > 0 {
                            p.text(
                                egui::pos2(pt.x, pt.y - 11.0),
                                Align2::CENTER_CENTER,
                                c.to_string(),
                                FontId::monospace(10.0),
                                t::gold(),
                            );
                        }
                        if i % 2 == 0 || buckets_n <= 12 {
                            p.text(
                                egui::pos2(pt.x, rect.bottom() - 10.0),
                                Align2::CENTER_CENTER,
                                &labels[i],
                                FontId::monospace(9.5),
                                t::faint(),
                            );
                        }
                    }
                });

                ui.add_space(10.0);

                // 2. Drops Timeline Bar Chart (Daily 14d / Weekly 12w)
                t::card().inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width((avail_w - 34.0).max(220.0));
                    t::section(ui, "Drops Timeline");
                    ui.add_space(6.0);

                    let max_c = counts.iter().copied().max().unwrap_or(1).max(1);
                    let chart_w = ui.available_width().max(200.0);
                    let chart_h = 136.0_f32;
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(chart_w, chart_h), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(rect, CornerRadius::same(8), t::sunken());

                    let pad_x = 12.0;
                    let pad_top = 18.0;
                    let pad_bot = 22.0;
                    let plot_w = (rect.width() - pad_x * 2.0).max(40.0);
                    let plot_h = (rect.height() - pad_top - pad_bot).max(40.0);
                    let step = plot_w / buckets_n as f32;
                    let bar_w = (step * 0.64).clamp(6.0, 34.0);

                    for (i, &c) in counts.iter().enumerate() {
                        let cx = rect.left() + pad_x + (i as f32 + 0.5) * step;
                        let bh = if c == 0 {
                            2.0
                        } else {
                            ((c as f32 / max_c as f32) * plot_h).max(6.0)
                        };
                        let bottom_y = rect.bottom() - pad_bot;
                        let bar_rect = Rect::from_min_max(
                            egui::pos2(cx - bar_w * 0.5, bottom_y - bh),
                            egui::pos2(cx + bar_w * 0.5, bottom_y),
                        );
                        let bar_color = if c == 0 {
                            t::border()
                        } else {
                            t::accent()
                        };
                        p.rect_filled(bar_rect, CornerRadius::same(4), bar_color);
                        if c > 0 {
                            p.text(
                                egui::pos2(cx, bar_rect.top() - 7.0),
                                Align2::CENTER_CENTER,
                                c.to_string(),
                                FontId::monospace(10.0),
                                t::text(),
                            );
                        }
                        if i % 2 == 0 || buckets_n <= 12 {
                            p.text(
                                egui::pos2(cx, rect.bottom() - 10.0),
                                Align2::CENTER_CENTER,
                                &labels[i],
                                FontId::monospace(9.5),
                                t::faint(),
                            );
                        }
                    }
                });

                ui.add_space(10.0);

                // 3. Pickaxe Comparator (% of drops, Globals, Rarest drop)
                if !pickaxe_rows.is_empty() {
                    t::card().inner_margin(Margin::same(16)).show(ui, |ui| {
                        ui.set_width((avail_w - 34.0).max(220.0));
                        t::section(ui, "⛏ Pickaxe Comparator (Drops %, Globals & Rarest)");
                        let denom = drops_with_pickaxe.max(1) as f32;
                        for (pick, cnt, globs, rarest) in &pickaxe_rows {
                            let pct = (*cnt as f32 / denom) * 100.0;
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(pick)
                                        .size(13.5)
                                        .strong()
                                        .color(t::text()),
                                );
                                if *globs > 0 {
                                    ui.label(
                                        RichText::new(format!("🌍 {globs} global(s)"))
                                            .size(11.5)
                                            .strong()
                                            .color(t::gold()),
                                    );
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{cnt}  ({pct:.1}%)"))
                                            .size(12.0)
                                            .monospace()
                                            .color(t::accent()),
                                    );
                                });
                            });
                            t::progress_bar(ui, *cnt as f32 / denom, t::accent());
                            if !rarest.is_empty() {
                                ui.label(
                                    RichText::new(format!("🏆 Rarest: {rarest}"))
                                        .size(11.5)
                                        .color(t::muted()),
                                );
                            }
                            ui.add_space(8.0);
                        }
                    });
                    ui.add_space(10.0);
                }

                // 4. Breakdown by Rarity Tier & by World (side-by-side responsive)
                let mut tier_counts: HashMap<String, usize> = HashMap::new();
                let mut world_counts: HashMap<String, usize> = HashMap::new();
                for drop in drops {
                    let tier = ore_tiers
                        .get(&drop.ore_key)
                        .cloned()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "Unknown".into());
                    *tier_counts.entry(tier).or_insert(0) += 1;
                    let w = if drop.world.is_empty() {
                        "Unknown".to_owned()
                    } else {
                        drop.world.clone()
                    };
                    *world_counts.entry(w).or_insert(0) += 1;
                }
                let mut tier_rows: Vec<(String, usize)> = tier_counts.into_iter().collect();
                tier_rows.sort_by(|a, b| {
                    tier_rank(&b.0)
                        .total_cmp(&tier_rank(&a.0))
                        .then_with(|| b.1.cmp(&a.1))
                });
                let mut world_rows: Vec<(String, usize)> = world_counts.into_iter().collect();
                world_rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

                let gap = 10.0_f32;
                let two_cols = avail_w >= 640.0;
                let col_w = if two_cols {
                    ((avail_w - gap) * 0.5).floor()
                } else {
                    avail_w
                };
                let inner_w = (col_w - 30.0).max(160.0);

                let paint_breakdown = |ui: &mut Ui,
                                       title: &str,
                                       rows: &[(String, usize)],
                                       is_tier: bool| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(col_w, 0.0),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.set_min_width(col_w);
                            ui.set_max_width(col_w);
                            t::card().inner_margin(Margin::same(14)).show(ui, |ui| {
                                ui.set_min_width(inner_w);
                                ui.set_max_width(inner_w);
                                t::section(ui, title);
                                let max_v = rows.iter().map(|r| r.1).max().unwrap_or(1).max(1);
                                for (name, cnt) in rows {
                                    ui.horizontal(|ui| {
                                        if is_tier && name != "Unknown" {
                                            t::tier_badge(ui, name, tier_color(name));
                                        } else {
                                            ui.label(
                                                RichText::new(name)
                                                    .size(12.5)
                                                    .strong()
                                                    .color(t::text()),
                                            );
                                        }
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format!("{cnt}"))
                                                        .size(12.0)
                                                        .monospace()
                                                        .color(t::muted()),
                                                );
                                            },
                                        );
                                    });
                                    let bar_c = if is_tier {
                                        tier_color(name)
                                    } else {
                                        badges::world_accent(name)
                                    };
                                    t::progress_bar(ui, *cnt as f32 / max_v as f32, bar_c);
                                    ui.add_space(6.0);
                                }
                            });
                        },
                    );
                };

                if two_cols {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        paint_breakdown(ui, "Drops by Rarity Tier", &tier_rows, true);
                        paint_breakdown(ui, "Drops by World", &world_rows, false);
                    });
                } else {
                    paint_breakdown(ui, "Drops by Rarity Tier", &tier_rows, true);
                    ui.add_space(10.0);
                    paint_breakdown(ui, "Drops by World", &world_rows, false);
                }
            });
    }

    // ------------------------------------------------------------------
    // Minigame: Guess the World / Layer
    // ------------------------------------------------------------------

    pub(super) fn next_wl_quiz_round(&mut self) {
        let mut pool: Vec<usize> = self
            .data
            .ores
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                !o.world.is_empty()
                    && !o.layer.is_empty()
                    && self.icons.has_image(&o.name)
            })
            .map(|(i, _)| i)
            .collect();
        if pool.is_empty() {
            pool = self
                .data
                .ores
                .iter()
                .enumerate()
                .filter(|(_, o)| !o.world.is_empty() && !o.layer.is_empty())
                .map(|(i, _)| i)
                .collect();
        }
        if pool.is_empty() {
            self.wl_choices.clear();
            return;
        }
        let mut rng = rand::thread_rng();
        let ore_idx = pool[rng.gen_range(0..pool.len())];
        let ore = &self.data.ores[ore_idx];
        let correct = match self.wl_mode {
            WlQuizMode::World => ore.world.clone(),
            WlQuizMode::Layer => ore.layer.clone(),
        };
        let mut all_opts: Vec<String> = match self.wl_mode {
            WlQuizMode::World => worlds(&self.data),
            WlQuizMode::Layer => {
                let mut ls: Vec<String> = self
                    .data
                    .ores
                    .iter()
                    .map(|o| o.layer.clone())
                    .filter(|l| !l.is_empty())
                    .collect();
                ls.sort();
                ls.dedup();
                ls
            }
        };
        all_opts.retain(|x| x != &correct);
        for i in (1..all_opts.len()).rev() {
            let j = rng.gen_range(0..=i);
            all_opts.swap(i, j);
        }
        let mut choices = vec![correct];
        choices.extend(all_opts.into_iter().take(3));
        for i in (1..choices.len()).rev() {
            let j = rng.gen_range(0..=i);
            choices.swap(i, j);
        }
        self.wl_ore = ore_idx;
        self.wl_choices = choices;
        self.wl_picked = None;
    }

    pub(super) fn world_layer_quiz(&mut self, ui: &mut Ui) {
        if self.data.ores.is_empty() {
            ui.label(RichText::new("No ores loaded.").color(t::muted()));
            return;
        }
        let prev_mode = self.wl_mode;
        ui.horizontal_wrapped(|ui| {
            t::segmented(
                ui,
                &mut self.wl_mode,
                &[
                    (WlQuizMode::World, "Guess the World"),
                    (WlQuizMode::Layer, "Guess the Layer"),
                ],
            );
            ui.add_space(10.0);
            let rec_key = match self.wl_mode {
                WlQuizMode::World => "quiz_world",
                WlQuizMode::Layer => "quiz_layer",
            };
            let best = self.save.records.get(rec_key).copied().unwrap_or(0);
            ui.label(
                RichText::new(format!("Streak  {}", self.wl_streak))
                    .strong()
                    .color(t::text()),
            );
            ui.label(RichText::new("·").color(t::faint()));
            ui.label(RichText::new(format!("Best  {best}")).color(t::gold()));
        });
        if self.wl_mode != prev_mode || self.wl_choices.is_empty() {
            self.wl_streak = 0;
            self.next_wl_quiz_round();
        } else if self.wl_picked.is_none() && self.icons.loaded() >= 4 {
            let ok = self
                .data
                .ores
                .get(self.wl_ore)
                .is_some_and(|o| self.icons.has_image(&o.name));
            if !ok {
                self.next_wl_quiz_round();
            }
        }
        ui.add_space(12.0);

        let Some(ore) = self.data.ores.get(self.wl_ore).cloned() else {
            return;
        };
        let correct = match self.wl_mode {
            WlQuizMode::World => ore.world.clone(),
            WlQuizMode::Layer => ore.layer.clone(),
        };
        let max_w = ui.available_width().min(560.0);
        t::card().inner_margin(Margin::same(18)).show(ui, |ui| {
            ui.set_width((max_w - 38.0).max(200.0));
            ui.vertical_centered(|ui| {
                t::ore_icon_force(ui, &self.icons, &ore.name, 100.0);
                ui.add_space(10.0);
                ui.label(
                    RichText::new(&ore.name)
                        .size(20.0)
                        .strong()
                        .color(t::text()),
                );
                let prompt = match self.wl_mode {
                    WlQuizMode::World => "Which World does this block spawn in?",
                    WlQuizMode::Layer => "Which Layer does this block spawn in?",
                };
                ui.label(RichText::new(prompt).size(13.0).color(t::muted()));
            });

            ui.add_space(14.0);
            let choices = self.wl_choices.clone();
            let mut picked_now: Option<usize> = None;
            let btn_w = ((ui.available_width() - 8.0) * 0.5).max(110.0);
            for (row_idx, pair) in choices.chunks(2).enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (j, label) in pair.iter().enumerate() {
                        let idx = row_idx * 2 + j;
                        let (fill, stroke, txt_c) = if let Some(picked) = self.wl_picked {
                            if *label == correct {
                                (
                                    t::success().gamma_multiply(0.22),
                                    Stroke::new(1.5_f32, t::success()),
                                    t::success(),
                                )
                            } else if picked == idx {
                                (
                                    t::danger().gamma_multiply(0.22),
                                    Stroke::new(1.5_f32, t::danger()),
                                    t::danger(),
                                )
                            } else {
                                (t::raised(), Stroke::new(1.0_f32, t::border()), t::muted())
                            }
                        } else {
                            (t::raised(), Stroke::new(1.0_f32, t::border()), t::text())
                        };
                        let btn = egui::Button::new(
                            RichText::new(label).size(13.5).strong().color(txt_c),
                        )
                        .min_size(egui::vec2(btn_w, 38.0))
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(CornerRadius::same(8));
                        if ui.add(btn).clicked() && self.wl_picked.is_none() {
                            picked_now = Some(idx);
                        }
                    }
                });
                ui.add_space(8.0);
            }

            if let Some(idx) = picked_now {
                self.wl_picked = Some(idx);
                if choices.get(idx).is_some_and(|c| c == &correct) {
                    self.wl_streak += 1;
                    let rec_key = match self.wl_mode {
                        WlQuizMode::World => "quiz_world",
                        WlQuizMode::Layer => "quiz_layer",
                    };
                    let prev = self.save.records.get(rec_key).copied().unwrap_or(0);
                    if self.wl_streak > prev {
                        self.save.records.insert(rec_key.into(), self.wl_streak);
                        self.persist();
                    }
                } else {
                    self.wl_streak = 0;
                }
            }

            if self.wl_picked.is_some() {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let is_ok = self
                        .wl_picked
                        .and_then(|i| choices.get(i))
                        .is_some_and(|c| c == &correct);
                    ui.label(
                        RichText::new(if is_ok {
                            format!("Correct! ({} · {})", ore.world, ore.layer)
                        } else {
                            format!("Wrong! Answer: {correct} ({} · {})", ore.world, ore.layer)
                        })
                        .strong()
                        .color(if is_ok { t::success() } else { t::danger() }),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if t::primary_button(ui, "Next Ore  ▶").clicked() {
                            self.next_wl_quiz_round();
                        }
                    });
                });
            }
        });
    }

    // ------------------------------------------------------------------
    // Minigame: Zoomed / Silhouette Quiz
    // ------------------------------------------------------------------

    pub(super) fn next_zoom_quiz_round(&mut self) {
        let mut pool: Vec<usize> = self
            .data
            .ores
            .iter()
            .enumerate()
            .filter(|(_, o)| self.icons.has_image(&o.name))
            .map(|(i, _)| i)
            .collect();
        if pool.len() < 4 {
            pool = (0..self.data.ores.len()).collect();
        }
        if pool.len() < 4 {
            self.zoom_choices.clear();
            return;
        }
        let mut rng = rand::thread_rng();
        let ore_idx = pool[rng.gen_range(0..pool.len())];
        let correct_name = self.data.ores[ore_idx].name.clone();

        let mut distractors: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        seen.insert(correct_name.to_lowercase());
        for _ in 0..80 {
            if distractors.len() >= 3 {
                break;
            }
            let cand = &self.data.ores[pool[rng.gen_range(0..pool.len())]].name;
            if seen.insert(cand.to_lowercase()) {
                distractors.push(cand.clone());
            }
        }
        let mut choices = vec![correct_name];
        choices.extend(distractors);
        for i in (1..choices.len()).rev() {
            let j = rng.gen_range(0..=i);
            choices.swap(i, j);
        }

        // Random 3x zoomed UV crop (span = 0.34 in [0.12..0.54])
        let ux = rng.gen_range(0.14_f32..0.52_f32);
        let uy = rng.gen_range(0.14_f32..0.52_f32);
        self.zoom_ore = ore_idx;
        self.zoom_choices = choices;
        self.zoom_picked = None;
        self.zoom_uv = [ux, uy];
    }

    pub(super) fn zoomed_quiz(&mut self, ui: &mut Ui) {
        if self.data.ores.len() < 4 {
            ui.label(RichText::new("Not enough ores.").color(t::muted()));
            return;
        }
        let prev_mode = self.zoom_mode;
        ui.horizontal_wrapped(|ui| {
            t::segmented(
                ui,
                &mut self.zoom_mode,
                &[
                    (ZoomQuizMode::Zoomed, "Zoomed (3×)"),
                    (ZoomQuizMode::Silhouette, "Silhouette"),
                ],
            );
            ui.add_space(10.0);
            let rec_key = match self.zoom_mode {
                ZoomQuizMode::Zoomed => "quiz_zoom",
                ZoomQuizMode::Silhouette => "quiz_silhouette",
            };
            let best = self.save.records.get(rec_key).copied().unwrap_or(0);
            ui.label(
                RichText::new(format!("Streak  {}", self.zoom_streak))
                    .strong()
                    .color(t::text()),
            );
            ui.label(RichText::new("·").color(t::faint()));
            ui.label(RichText::new(format!("Best  {best}")).color(t::gold()));
        });
        if self.zoom_mode != prev_mode || self.zoom_choices.is_empty() {
            self.zoom_streak = 0;
            self.next_zoom_quiz_round();
        } else if self.zoom_picked.is_none() && self.icons.loaded() >= 4 {
            let ok = self
                .data
                .ores
                .get(self.zoom_ore)
                .is_some_and(|o| self.icons.has_image(&o.name));
            if !ok {
                self.next_zoom_quiz_round();
            }
        }
        ui.add_space(12.0);

        let Some(ore) = self.data.ores.get(self.zoom_ore).cloned() else {
            return;
        };
        let revealed = self.zoom_picked.is_some();
        let max_w = ui.available_width().min(560.0);

        t::card().inner_margin(Margin::same(18)).show(ui, |ui| {
            ui.set_width((max_w - 38.0).max(200.0));
            ui.vertical_centered(|ui| {
                let box_sz = 144.0_f32;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(box_sz), Sense::hover());
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(12), t::sunken());
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(12),
                    Stroke::new(1.0_f32, t::border()),
                    egui::StrokeKind::Inside,
                );
                let inner = rect.shrink(8.0);
                if let Some(tex) = self.icons.get(&ore.name) {
                    if revealed {
                        ui.painter().image(
                            tex.id(),
                            inner,
                            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        match self.zoom_mode {
                            ZoomQuizMode::Zoomed => {
                                let uv = Rect::from_min_max(
                                    egui::pos2(self.zoom_uv[0], self.zoom_uv[1]),
                                    egui::pos2(self.zoom_uv[0] + 0.34, self.zoom_uv[1] + 0.34),
                                );
                                ui.painter().image(tex.id(), inner, uv, Color32::WHITE);
                            }
                            ZoomQuizMode::Silhouette => {
                                // Dark silhouette tint so only the outline/shape is visible
                                ui.painter().image(
                                    tex.id(),
                                    inner,
                                    Rect::from_min_max(
                                        egui::pos2(0.0, 0.0),
                                        egui::pos2(1.0, 1.0),
                                    ),
                                    Color32::from_rgb(12, 14, 20),
                                );
                            }
                        }
                    }
                } else {
                    t::ore_icon_force(ui, &self.icons, &ore.name, 96.0);
                }

                ui.add_space(10.0);
                ui.label(
                    RichText::new(if revealed {
                        format!("{}  ({} · {})", ore.name, ore.world, ore.layer)
                    } else {
                        "Which block is this?".into()
                    })
                    .size(15.0)
                    .strong()
                    .color(if revealed { t::text() } else { t::muted() }),
                );
            });

            ui.add_space(14.0);
            let choices = self.zoom_choices.clone();
            let mut picked_now: Option<usize> = None;
            let btn_w = ((ui.available_width() - 8.0) * 0.5).max(110.0);
            for (row_idx, pair) in choices.chunks(2).enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (j, label) in pair.iter().enumerate() {
                        let idx = row_idx * 2 + j;
                        let (fill, stroke, txt_c) = if let Some(picked) = self.zoom_picked {
                            if *label == ore.name {
                                (
                                    t::success().gamma_multiply(0.22),
                                    Stroke::new(1.5_f32, t::success()),
                                    t::success(),
                                )
                            } else if picked == idx {
                                (
                                    t::danger().gamma_multiply(0.22),
                                    Stroke::new(1.5_f32, t::danger()),
                                    t::danger(),
                                )
                            } else {
                                (t::raised(), Stroke::new(1.0_f32, t::border()), t::muted())
                            }
                        } else {
                            (t::raised(), Stroke::new(1.0_f32, t::border()), t::text())
                        };
                        let btn = egui::Button::new(
                            RichText::new(label).size(13.5).strong().color(txt_c),
                        )
                        .min_size(egui::vec2(btn_w, 38.0))
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(CornerRadius::same(8));
                        if ui.add(btn).clicked() && self.zoom_picked.is_none() {
                            picked_now = Some(idx);
                        }
                    }
                });
                ui.add_space(8.0);
            }

            if let Some(idx) = picked_now {
                self.zoom_picked = Some(idx);
                if choices.get(idx).is_some_and(|c| c == &ore.name) {
                    self.zoom_streak += 1;
                    let rec_key = match self.zoom_mode {
                        ZoomQuizMode::Zoomed => "quiz_zoom",
                        ZoomQuizMode::Silhouette => "quiz_silhouette",
                    };
                    let prev = self.save.records.get(rec_key).copied().unwrap_or(0);
                    if self.zoom_streak > prev {
                        self.save.records.insert(rec_key.into(), self.zoom_streak);
                        self.persist();
                    }
                } else {
                    self.zoom_streak = 0;
                }
            }

            if revealed {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let is_ok = self
                        .zoom_picked
                        .and_then(|i| choices.get(i))
                        .is_some_and(|c| c == &ore.name);
                    ui.label(
                        RichText::new(if is_ok {
                            "Correct!"
                        } else {
                            "Wrong!"
                        })
                        .strong()
                        .color(if is_ok { t::success() } else { t::danger() }),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if t::primary_button(ui, "Next Block  ▶").clicked() {
                            self.next_zoom_quiz_round();
                        }
                    });
                });
            }
        });
    }

    // ------------------------------------------------------------------
    // Friend Profile Comparison Modal
    // ------------------------------------------------------------------

    pub(super) fn load_friend_from_file(&mut self, path: &Path) {
        match fs::read_to_string(path) {
            Ok(txt) => match decode_friend_code(&txt, &self.data.ores) {
                Ok((name, set)) => {
                    self.friend_name = name;
                    self.friend_completed = set;
                    self.friend_loaded = true;
                    self.friend_status = format!("Loaded friend profile: {}", self.friend_name);
                }
                Err(e) => self.friend_status = e,
            },
            Err(e) => self.friend_status = format!("Could not read file: {e}"),
        }
    }

    pub(super) fn friend_compare_modal(&mut self, ctx: &egui::Context) {
        if !self.friend_compare_open {
            return;
        }
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::new("friend-compare-modal"))
            .frame(t::card().inner_margin(Margin::same(20)))
            .show(ctx, |ui| {
                let mw = 600.0_f32;
                ui.set_min_width(mw);
                ui.set_max_width(mw);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Compare Profile with a Friend")
                            .size(17.0)
                            .strong()
                            .color(t::text()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            close = true;
                        }
                    });
                });
                ui.add_space(8.0);

                // Share your own code or import friend's
                ui.horizontal_wrapped(|ui| {
                    if t::primary_button(ui, "Copy My Share Code").clicked() {
                        let my_name = if self.save.profile_name.trim().is_empty() {
                            "Explorer"
                        } else {
                            self.save.profile_name.trim()
                        };
                        let code = encode_friend_code(my_name, &self.save.completed, &self.data.ores);
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            if cb.set_text(code).is_ok() {
                                self.friend_status =
                                    "Your REX1 share code was copied! Send it to your friend."
                                        .into();
                            }
                        }
                    }
                    if ui
                        .add_enabled(!self.picker_open, egui::Button::new("Import Friend .json…"))
                        .clicked()
                    {
                        self.open_compare_friend_picker(ctx);
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.friend_code_input)
                            .desired_width(470.0)
                            .hint_text("Paste friend's REX1:... code here…"),
                    );
                    if ui.button("Compare").clicked() {
                        match decode_friend_code(&self.friend_code_input, &self.data.ores) {
                            Ok((name, set)) => {
                                self.friend_name = name;
                                self.friend_completed = set;
                                self.friend_loaded = true;
                                self.friend_status =
                                    format!("Comparing with {}", self.friend_name);
                            }
                            Err(e) => self.friend_status = e,
                        }
                    }
                });
                if !self.friend_status.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&self.friend_status)
                            .size(12.0)
                            .color(t::muted()),
                    );
                }

                if self.friend_loaded {
                    ui.add_space(10.0);
                    let entries = completion_entries(&self.data);
                    let total = entries.len();
                    let mut only_me: Vec<&CompletionEntry> = Vec::new();
                    let mut only_friend: Vec<&CompletionEntry> = Vec::new();
                    let mut both: Vec<&CompletionEntry> = Vec::new();
                    for e in &entries {
                        let m = self.save.completed.contains(&e.key);
                        let f = self.friend_completed.contains(&e.key);
                        match (m, f) {
                            (true, true) => both.push(e),
                            (true, false) => only_me.push(e),
                            (false, true) => only_friend.push(e),
                            (false, false) => {}
                        }
                    }
                    let my_name = if self.save.profile_name.trim().is_empty() {
                        "You"
                    } else {
                        self.save.profile_name.trim()
                    };
                    let my_tot = both.len() + only_me.len();
                    let fr_tot = both.len() + only_friend.len();

                    t::card().inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!("{my_name}: {my_tot}/{total}"))
                                    .strong()
                                    .color(t::accent()),
                            );
                            ui.label(RichText::new("vs").color(t::faint()));
                            ui.label(
                                RichText::new(format!("{}: {fr_tot}/{total}", self.friend_name))
                                    .strong()
                                    .color(t::gold()),
                            );
                            ui.label(RichText::new("·").color(t::faint()));
                            ui.label(
                                RichText::new(format!("Shared: {}", both.len()))
                                    .color(t::success()),
                            );
                        });
                    });
                    ui.add_space(8.0);
                    t::segmented(
                        ui,
                        &mut self.friend_tab,
                        &[
                            (CompareTab::OnlyMe, "Only You Have"),
                            (CompareTab::OnlyFriend, "Only Friend Has"),
                            (CompareTab::Both, "Both Have"),
                        ],
                    );
                    ui.add_space(8.0);
                    let list = match self.friend_tab {
                        CompareTab::OnlyMe => &only_me,
                        CompareTab::OnlyFriend => &only_friend,
                        CompareTab::Both => &both,
                    };
                    ui.label(
                        RichText::new(format!("{} block(s)", list.len()))
                            .size(12.0)
                            .color(t::muted()),
                    );
                    ui.add_space(4.0);
                    ScrollArea::vertical()
                        .id_salt("friend-compare-list")
                        .max_height(300.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for e in list.iter() {
                                ui.horizontal(|ui| {
                                    t::ore_icon_force(ui, &self.icons, &e.name, 22.0);
                                    ui.label(
                                        RichText::new(&e.name)
                                            .size(13.0)
                                            .strong()
                                            .color(t::text()),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · {}",
                                            e.world,
                                            Self::rarity(e.rarity)
                                        ))
                                        .size(11.5)
                                        .color(t::muted()),
                                    );
                                });
                                ui.add_space(3.0);
                            }
                        });
                }
            });
        if close || modal.should_close() {
            self.friend_compare_open = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_friend_share_code() {
        let ores = vec![
            Ore {
                name: "Ruby".into(),
                world: "World 1".into(),
                ..Default::default()
            },
            Ore {
                name: "Zenithite".into(),
                world: "World 2".into(),
                ..Default::default()
            },
        ];
        let mut completed = HashSet::new();
        completed.insert(completion_key("World 2", "Zenithite"));
        let code = encode_friend_code("greg", &completed, &ores);
        assert!(code.starts_with("REX1:"));
        let (name, decoded) = decode_friend_code(&code, &ores).unwrap();
        assert_eq!(name, "greg");
        assert_eq!(decoded, completed);
    }

    #[test]
    fn computes_luck_multiplier_from_drop_intervals() {
        let drops = vec![
            discord::DiscordDrop {
                ore_name: "A".into(),
                rarity_value: 1_000_000.0,
                blocks_mined: Some(1_000_000),
                ..Default::default()
            },
            discord::DiscordDrop {
                ore_name: "B".into(),
                rarity_value: 2_000_000.0,
                blocks_mined: Some(2_000_000),
                ..Default::default()
            },
        ];
        let stats = compute_luck_stats(&drops);
        let mult = stats.luck_multiplier.unwrap();
        assert!((mult - 2.0).abs() < 0.01);
        assert_eq!(stats.blocks_tracked, 1_000_000);
    }
}
