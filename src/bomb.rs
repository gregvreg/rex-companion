//! Layer Bomb minigame (Word Bomb for REx: Reincarnated layers) — Solo & Online Multiplayer.
//! Players get 2 lives each; on their turn they must name a block from the shown Layer before
//! the bomb explodes (no repeating already-used blocks).

use super::cloud::{self, BombPlayer, BombRoom, BombRoomState};
use super::theme as t;
use super::*;
use eframe::egui::{
    self, Align, Align2, CornerRadius, FontId, Frame, Layout, Margin, RichText,
    ScrollArea, Sense, Stroke, Ui,
};

#[derive(PartialEq, Clone, Copy)]
pub(super) enum BombMode {
    Solo,
    Multiplayer,
}

#[derive(PartialEq, Clone, Copy)]
pub(super) enum BombRules {
    Classic,
    Hardcore,
    TierBomb,
}

#[allow(dead_code)]
impl BombRules {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Hardcore => "hardcore",
            Self::TierBomb => "tier",
        }
    }
    pub fn from_str(s: &str) -> Self {
        match s {
            "hardcore" => Self::Hardcore,
            "tier" => Self::TierBomb,
            _ => Self::Classic,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Hardcore => "🔥 Hardcore",
            Self::TierBomb => "💎 Tier Bomb",
        }
    }
    pub fn initial_lives(self) -> u8 {
        match self {
            Self::Hardcore => 1,
            _ => 2,
        }
    }
    pub fn initial_secs(self) -> u64 {
        match self {
            Self::Hardcore => 8,
            _ => 12,
        }
    }
}

fn now_epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn random_room_code() -> String {
    const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..6)
        .map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char)
        .collect()
}

fn is_hardcore_ore(ore: &Ore) -> bool {
    tier_rank(displayed_tier(ore)) >= tier_rank("Rare")
}

/// Picks a (world, target) — either (world, layer) or (world, tier) for TierBomb.
fn pick_bomb_target(data: &GameData, used: &[String], rules: BombRules) -> (String, String) {
    let used_set: HashSet<String> = used.iter().map(|s| s.to_lowercase()).collect();
    let mut candidates: Vec<(String, String)> = Vec::new();
    if rules == BombRules::TierBomb {
        for w in worlds(data) {
            for tr in tier_names(data) {
                let remaining = data
                    .ores
                    .iter()
                    .filter(|o| {
                        o.world == w
                            && displayed_tier(o).eq_ignore_ascii_case(&tr)
                            && !used_set.contains(&o.name.to_lowercase())
                    })
                    .count();
                if remaining >= 3 {
                    candidates.push((w.clone(), tr));
                }
            }
        }
    } else {
        for (w, l) in layers(data, "All") {
            let remaining = data
                .ores
                .iter()
                .filter(|o| {
                    o.world == w
                        && (o.layer == l || badge_layer(o) == l)
                        && (rules != BombRules::Hardcore || is_hardcore_ore(o))
                        && !used_set.contains(&o.name.to_lowercase())
                })
                .count();
            if remaining >= 2 {
                candidates.push((w, l));
            }
        }
    }
    if candidates.is_empty() {
        let all = layers(data, "All");
        if all.is_empty() {
            return ("World".into(), "Stone".into());
        }
        let mut rng = rand::thread_rng();
        return all[rng.gen_range(0..all.len())].clone();
    }
    let mut rng = rand::thread_rng();
    candidates[rng.gen_range(0..candidates.len())].clone()
}

fn check_ore_for_rules<'a>(
    data: &'a GameData,
    world: &str,
    target: &str,
    guess: &str,
    used: &[String],
    rules: BombRules,
) -> Result<&'a Ore, &'static str> {
    let g = guess.trim().to_lowercase();
    if g.is_empty() {
        return Err("Type a block name!");
    }
    if used.iter().any(|u| u.eq_ignore_ascii_case(&g)) {
        return Err("Already used in this match!");
    }
    if rules == BombRules::TierBomb {
        if let Some(ore) = data.ores.iter().find(|o| {
            o.world == world
                && displayed_tier(o).eq_ignore_ascii_case(target)
                && o.name.to_lowercase() == g
        }) {
            return Ok(ore);
        }
        if let Some(ore) = data.ores.iter().find(|o| {
            displayed_tier(o).eq_ignore_ascii_case(target) && o.name.to_lowercase() == g
        }) {
            return Ok(ore);
        }
        return Err("Not a valid block of this Rarity Tier!");
    }
    if let Some(ore) = data.ores.iter().find(|o| {
        o.world == world
            && (o.layer == target || badge_layer(o) == target)
            && o.name.to_lowercase() == g
    }) {
        if rules == BombRules::Hardcore && !is_hardcore_ore(ore) {
            return Err("Hardcore requires Rare+ blocks only!");
        }
        return Ok(ore);
    }
    if let Some(ore) = data.ores.iter().find(|o| {
        (o.layer.eq_ignore_ascii_case(target) || badge_layer(o).eq_ignore_ascii_case(target))
            && o.name.to_lowercase() == g
    }) {
        if rules == BombRules::Hardcore && !is_hardcore_ore(ore) {
            return Err("Hardcore requires Rare+ blocks only!");
        }
        return Ok(ore);
    }
    Err("Not a valid block in this layer!")
}

fn hint_suggestions(
    data: &GameData,
    world: &str,
    target: &str,
    query: &str,
    used: &[String],
    rules: BombRules,
) -> Vec<String> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let used_set: HashSet<String> = used.iter().map(|s| s.to_lowercase()).collect();
    let mut out = Vec::new();
    for o in &data.ores {
        if used_set.contains(&o.name.to_lowercase()) || out.contains(&o.name) {
            continue;
        }
        let matches_target = if rules == BombRules::TierBomb {
            o.world == world && displayed_tier(o).eq_ignore_ascii_case(target)
        } else {
            o.world == world
                && (o.layer == target || badge_layer(o) == target)
                && (rules != BombRules::Hardcore || is_hardcore_ore(o))
        };
        if matches_target && o.name.to_lowercase().contains(&q) {
            out.push(o.name.clone());
            if out.len() >= 4 {
                break;
            }
        }
    }
    out
}

fn next_alive_index(players: &[BombPlayer], after: usize) -> usize {
    if players.is_empty() {
        return 0;
    }
    for offset in 1..=players.len() {
        let idx = (after + offset) % players.len();
        if players[idx].lives > 0 {
            return idx;
        }
    }
    0
}

fn paint_bomb_timer(
    ui: &mut Ui,
    remaining_secs: f32,
    total_secs: f32,
    world: &str,
    layer: &str,
    rules: BombRules,
) {
    let frac = (remaining_secs / total_secs.max(1.0)).clamp(0.0, 1.0);
    let danger = remaining_secs <= 3.5;
    let ring_col = if danger {
        t::danger()
    } else if remaining_secs <= 6.0 {
        t::gold()
    } else {
        t::accent()
    };

    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(118.0, 118.0), Sense::hover());
        let p = ui.painter();
        let c = rect.center();
        let rad = 46.0_f32;

        // Glow pulse when low time
        if danger {
            p.circle_filled(c, rad + 10.0, t::danger().gamma_multiply(0.18));
        }
        // Bomb body
        p.circle_filled(c, rad, t::sunken());
        p.circle_stroke(c, rad, Stroke::new(5.0_f32, t::border()));

        // Countdown arc
        let segs = 40usize;
        let active_segs = ((segs as f32) * frac).round() as usize;
        if active_segs > 0 {
            let mut pts = Vec::with_capacity(active_segs + 1);
            for i in 0..=active_segs {
                let a = -std::f32::consts::FRAC_PI_2
                    + (i as f32 / segs as f32) * std::f32::consts::TAU;
                pts.push(egui::pos2(c.x + rad * a.cos(), c.y + rad * a.sin()));
            }
            p.add(egui::Shape::line(pts, Stroke::new(5.5_f32, ring_col)));
        }

        // Fuse tip
        p.line_segment(
            [
                egui::pos2(c.x, c.y - rad),
                egui::pos2(c.x + 8.0, c.y - rad - 10.0),
            ],
            Stroke::new(2.5_f32, t::muted()),
        );
        p.circle_filled(
            egui::pos2(c.x + 9.0, c.y - rad - 11.0),
            4.5,
            if danger { t::danger() } else { t::gold() },
        );

        // Seconds readout
        p.text(
            c,
            Align2::CENTER_CENTER,
            format!("{:.1}s", remaining_secs.max(0.0)),
            FontId::monospace(20.0),
            ring_col,
        );

        ui.add_space(6.0);
        ui.label(
            RichText::new(format!("{}  ·  {layer}", display_world(world)))
                .size(19.0)
                .strong()
                .color(t::text()),
        );
        let sub = match rules {
            BombRules::Hardcore => "🔥 HARDCORE: Name any unused Rare+ block from this layer!",
            BombRules::TierBomb => "💎 TIER BOMB: Name any unused block of this Rarity Tier!",
            BombRules::Classic => "Name any unused block from this layer!",
        };
        ui.label(RichText::new(sub).size(12.0).color(t::muted()));
    });
}

fn hearts_str(lives: u8, max_lives: u8) -> String {
    let max_l = max_lives.max(lives).clamp(1, 5);
    if lives == 0 {
        return "💀".into();
    }
    let mut parts = Vec::with_capacity(max_l as usize);
    for i in 0..max_l {
        if i < lives {
            parts.push("❤");
        } else {
            parts.push("🖤");
        }
    }
    parts.join(" ")
}

/// Finds the closest block name among ALL blocks in the game (not only valid answers)
/// whose name starts with `input` (case-insensitive).
fn closest_block_suggestion(data: &GameData, input: &str) -> Option<String> {
    let raw = input.trim_start();
    if raw.is_empty() {
        return None;
    }
    let needle = raw.to_lowercase();
    let mut best: Option<&str> = None;
    for ore in &data.ores {
        let lower = ore.name.to_lowercase();
        if lower.starts_with(&needle) {
            match best {
                None => best = Some(ore.name.as_str()),
                Some(cur) => {
                    if ore.name.len() < cur.len()
                        || (ore.name.len() == cur.len() && ore.name.as_str() < cur)
                    {
                        best = Some(ore.name.as_str());
                    }
                }
            }
        }
    }
    best.map(str::to_owned)
}

/// Renders a singleline TextEdit with inline reduced-opacity ghost completion suffix.
/// Pressing Enter or clicking Submit returns `Some(effective_guess)` where `effective_guess`
/// is the full suggested block name when a suggestion is active.
fn bomb_ghost_input(
    ui: &mut Ui,
    input: &mut String,
    suggestion: Option<&str>,
    width: f32,
    focus: &mut bool,
) -> Option<String> {
    let mut submitted: Option<String> = None;
    ui.horizontal(|ui| {
        let resp = ui.add(
            egui::TextEdit::singleline(input)
                .desired_width(width)
                .hint_text("Type a block name and press Enter…"),
        );
        if *focus {
            resp.request_focus();
            *focus = false;
        }

        // Paint inline ghost suffix in reduced opacity right after the typed text
        if let Some(full) = suggestion {
            let typed_chars = input.chars().count();
            if typed_chars > 0 && full.to_lowercase().starts_with(&input.to_lowercase()) {
                let suffix: String = full.chars().skip(typed_chars).collect();
                if !suffix.is_empty() {
                    let font_id = egui::TextStyle::Body.resolve(ui.style());
                    let typed_w = ui.fonts(|f| {
                        f.layout_no_wrap(input.clone(), font_id.clone(), egui::Color32::WHITE)
                            .rect
                            .width()
                    });
                    let pos = egui::pos2(resp.rect.left() + 4.0 + typed_w, resp.rect.center().y);
                    if pos.x < resp.rect.right() - 6.0 {
                        let clipped = ui.painter().with_clip_rect(resp.rect.shrink2(egui::vec2(4.0, 0.0)));
                        clipped.text(
                            pos,
                            Align2::LEFT_CENTER,
                            &suffix,
                            font_id,
                            t::text().gamma_multiply(0.35),
                        );
                    }
                }
                if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Tab)) {
                    *input = full.to_owned();
                }
            }
        }

        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if t::primary_button(ui, "Submit").clicked() || enter {
            let effective = if let Some(full) = suggestion {
                if !input.trim().is_empty() {
                    full.to_owned()
                } else {
                    input.clone()
                }
            } else {
                input.clone()
            };
            submitted = Some(effective);
        }
    });
    submitted
}

impl App {
    pub(super) fn start_solo_bomb(&mut self) {
        let (w, l) = pick_bomb_target(&self.data, &[], BombRules::Classic);
        let init_secs = self.bomb_cfg_secs.clamp(5, 30) as f32;
        self.bomb_solo_active = true;
        self.bomb_solo_over = false;
        self.bomb_solo_lives = self.bomb_cfg_lives.clamp(1, 5);
        self.bomb_solo_score = 0;
        self.bomb_solo_world = w;
        self.bomb_solo_layer = l;
        self.bomb_solo_used.clear();
        self.bomb_solo_turn_secs = init_secs;
        self.bomb_solo_deadline = Instant::now() + Duration::from_secs_f32(init_secs);
        self.bomb_solo_started = Instant::now();
        self.bomb_solo_dm_active = false;
        self.bomb_input.clear();
        self.bomb_feedback.clear();
        self.bomb_focus_input = true;
    }

    pub(super) fn join_bomb_room_by_code(&mut self, ctx: &egui::Context, code: String) {
        if !self.cloud_logged_in() {
            self.bomb_feedback = "✕ Sign in under Settings → Cloud Account to play Multiplayer!".into();
            return;
        }
        let clean = code.trim().to_uppercase();
        if clean.is_empty() {
            return;
        }
        self.page = Page::Games;
        self.minigame = MiniGame::LayerBomb;
        self.bomb_mode = BombMode::Multiplayer;
        self.bomb_join_code = clean.clone();
        self.bomb_room = None;
        self.bomb_joining = true;
        self.bomb_feedback = format!("Joining room {clean}…");
        cloud::spawn_join_bomb_room(
            self.cloud_session(),
            clean,
            self.cloud_tx.clone(),
            ctx.clone(),
        );
    }

    pub(super) fn layer_bomb_game(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if self.data.ores.is_empty() {
            ui.label(RichText::new("No ores loaded.").color(t::muted()));
            return;
        }

        let prev_mode = self.bomb_mode;
        ui.horizontal_wrapped(|ui| {
            t::segmented(
                ui,
                &mut self.bomb_mode,
                &[
                    (BombMode::Solo, "Solo Practice"),
                    (BombMode::Multiplayer, "Online Multiplayer"),
                ],
            );
            ui.add_space(6.0);
            t::toggle_chip(ui, &mut self.bomb_hints_enabled, "💡 Hints");
            let best = self.save.records.get("layer_bomb_solo").copied().unwrap_or(0);
            if self.bomb_mode == BombMode::Solo && best > 0 {
                ui.add_space(8.0);
                ui.label(RichText::new(format!("Solo Best: {best}")).color(t::gold()));
            }
        });
        if self.bomb_mode != prev_mode {
            self.bomb_feedback.clear();
            self.bomb_input.clear();
        }
        ui.add_space(10.0);

        match self.bomb_mode {
            BombMode::Solo => self.layer_bomb_solo(ui, &ctx),
            BombMode::Multiplayer => self.layer_bomb_multiplayer(ui, &ctx),
        }
    }

    fn layer_bomb_solo(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let max_w = (ui.available_width() - 8.0).max(320.0);
        if !self.bomb_solo_active && !self.bomb_solo_over {
            t::card().inner_margin(Margin::same(20)).show(ui, |ui| {
                ui.set_width((max_w - 42.0).max(220.0));
                ui.label(
                    RichText::new("💣 Layer Bomb — Solo")
                        .size(18.0)
                        .strong()
                        .color(t::text()),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "A REx Layer is shown — type any block from that layer before the bomb explodes! Ghost autocomplete suggests the closest block as you type (press Enter to submit it).",
                    )
                    .color(t::muted()),
                );
                ui.add_space(10.0);
                Frame::new()
                    .fill(t::sunken())
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        t::section(ui, "Match Settings");
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("⏱ Bomb Timer").size(12.5).color(t::muted()));
                            ui.add(egui::Slider::new(&mut self.bomb_cfg_secs, 5..=30).suffix("s"));
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("♥ Starting Hearts").size(12.5).color(t::muted()));
                            ui.add(egui::Slider::new(&mut self.bomb_cfg_lives, 1..=5).suffix(" ♥"));
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(
                                &mut self.bomb_cfg_dm_enabled,
                                RichText::new("☠️ Deathmatch (sets alive lives to 1 ♥)").size(12.5),
                            );
                        });
                        if self.bomb_cfg_dm_enabled {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("☠️ Deathmatch After").size(12.5).color(t::muted()));
                                ui.add(
                                    egui::Slider::new(&mut self.bomb_cfg_dm_secs, 30..=300)
                                        .suffix("s"),
                                );
                            });
                        }
                    });
                ui.add_space(12.0);
                if t::primary_button(ui, "▶  Start Solo Match").clicked() {
                    self.start_solo_bomb();
                }
            });
            return;
        }

        if self.bomb_solo_active && !self.bomb_solo_over {
            // Check Solo Deathmatch trigger
            if self.bomb_cfg_dm_enabled
                && !self.bomb_solo_dm_active
                && self.bomb_solo_started.elapsed().as_secs() >= self.bomb_cfg_dm_secs
            {
                self.bomb_solo_dm_active = true;
                if self.bomb_solo_lives > 1 {
                    self.bomb_solo_lives = 1;
                }
                self.bomb_feedback = "☠️ DEATHMATCH! Lives set to 1 ♥!".into();
            }

            let now = Instant::now();
            if now >= self.bomb_solo_deadline {
                self.bomb_solo_lives = self.bomb_solo_lives.saturating_sub(1);
                if self.bomb_solo_lives == 0 {
                    self.bomb_solo_over = true;
                    self.bomb_solo_active = false;
                    self.bomb_feedback = format!(
                        "💥 BOOM! Out of lives. Final score: {} blocks!",
                        self.bomb_solo_score
                    );
                    let prev = self.save.records.get("layer_bomb_solo").copied().unwrap_or(0);
                    if self.bomb_solo_score as u64 > prev {
                        self.save
                            .records
                            .insert("layer_bomb_solo".into(), self.bomb_solo_score as u64);
                        self.persist();
                    }
                } else {
                    let (w, l) =
                        pick_bomb_target(&self.data, &self.bomb_solo_used, BombRules::Classic);
                    self.bomb_solo_world = w;
                    self.bomb_solo_layer = l;
                    self.bomb_solo_deadline =
                        Instant::now() + Duration::from_secs_f32(self.bomb_solo_turn_secs);
                    self.bomb_input.clear();
                    self.bomb_feedback = "💥 BOOM! You lost 1 life! New target!".into();
                    self.bomb_focus_input = true;
                }
            } else if ctx.input(|i| i.focused) {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }

        let rem = self
            .bomb_solo_deadline
            .saturating_duration_since(Instant::now())
            .as_secs_f32();

        ScrollArea::vertical()
            .id_salt("bomb-solo-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(max_w);
                t::card().inner_margin(Margin::same(18)).show(ui, |ui| {
                    ui.set_width((max_w - 38.0).max(220.0));
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "Lives:  {}",
                                hearts_str(self.bomb_solo_lives, self.bomb_cfg_lives)
                            ))
                            .size(15.0)
                            .strong()
                            .color(t::danger()),
                        );
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(format!("Score:  {}", self.bomb_solo_score))
                                .size(15.0)
                                .strong()
                                .color(t::accent()),
                        );
                        if self.bomb_cfg_dm_enabled && !self.bomb_solo_over {
                            ui.add_space(8.0);
                            if self.bomb_solo_dm_active {
                                ui.label(
                                    RichText::new("☠️ DEATHMATCH")
                                        .size(12.0)
                                        .strong()
                                        .color(t::danger()),
                                );
                            } else {
                                let dm_rem = self
                                    .bomb_cfg_dm_secs
                                    .saturating_sub(self.bomb_solo_started.elapsed().as_secs());
                                ui.label(
                                    RichText::new(format!("☠️ DM in {}:{:02}", dm_rem / 60, dm_rem % 60))
                                        .size(12.0)
                                        .color(t::gold()),
                                );
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if t::danger_button(ui, "⏹ Quit").clicked() {
                                self.bomb_solo_active = false;
                                self.bomb_solo_over = false;
                                self.bomb_input.clear();
                                self.bomb_feedback.clear();
                            }
                            if ui.button("↻ Restart").clicked() {
                                self.start_solo_bomb();
                            }
                        });
                    });
                    if !self.bomb_solo_active && !self.bomb_solo_over {
                        return;
                    }

                    ui.add_space(10.0);
                    paint_bomb_timer(
                        ui,
                        if self.bomb_solo_over { 0.0 } else { rem },
                        self.bomb_solo_turn_secs,
                        &self.bomb_solo_world,
                        &self.bomb_solo_layer,
                        BombRules::Classic,
                    );
                    ui.add_space(14.0);

                    if self.bomb_solo_over {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(&self.bomb_feedback)
                                    .size(14.5)
                                    .strong()
                                    .color(t::danger()),
                            );
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                if t::primary_button(ui, "Play Again").clicked() {
                                    self.start_solo_bomb();
                                }
                                if ui.button("Back to Menu").clicked() {
                                    self.bomb_solo_active = false;
                                    self.bomb_solo_over = false;
                                    self.bomb_input.clear();
                                    self.bomb_feedback.clear();
                                }
                            });
                        });
                    } else {
                        let suggestion = closest_block_suggestion(&self.data, &self.bomb_input);
                        let w = (ui.available_width() - 90.0).max(140.0);
                        let mut submitted_guess = bomb_ghost_input(
                            ui,
                            &mut self.bomb_input,
                            suggestion.as_deref(),
                            w,
                            &mut self.bomb_focus_input,
                        );
                        if self.bomb_hints_enabled {
                            let hints = hint_suggestions(
                                &self.data,
                                &self.bomb_solo_world,
                                &self.bomb_solo_layer,
                                &self.bomb_input,
                                &self.bomb_solo_used,
                                BombRules::Classic,
                            );
                            if !hints.is_empty() {
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new("💡").size(11.5).color(t::gold()));
                                    for h in hints {
                                        if ui.small_button(&h).clicked() {
                                            submitted_guess = Some(h);
                                        }
                                    }
                                });
                            }
                        }
                        if let Some(guess) = submitted_guess {
                            match check_ore_for_rules(
                                &self.data,
                                &self.bomb_solo_world,
                                &self.bomb_solo_layer,
                                &guess,
                                &self.bomb_solo_used,
                                BombRules::Classic,
                            ) {
                                Ok(ore) => {
                                    let name = ore.name.clone();
                                    self.bomb_solo_used.push(name.clone());
                                    self.bomb_solo_score += 1;
                                    let base_s = self.bomb_cfg_secs.clamp(5, 30) as f32;
                                    self.bomb_solo_turn_secs =
                                        (base_s - (self.bomb_solo_score as f32 * 0.20)).max(5.0);
                                    let (nw, nl) = pick_bomb_target(
                                        &self.data,
                                        &self.bomb_solo_used,
                                        BombRules::Classic,
                                    );
                                    self.bomb_solo_world = nw;
                                    self.bomb_solo_layer = nl;
                                    self.bomb_solo_deadline = Instant::now()
                                        + Duration::from_secs_f32(self.bomb_solo_turn_secs);
                                    self.bomb_feedback = format!("✔ {name} accepted!");
                                    self.bomb_input.clear();
                                    self.bomb_focus_input = true;
                                }
                                Err(msg) => {
                                    self.bomb_feedback = format!("✕ {msg}");
                                    self.bomb_focus_input = true;
                                }
                            }
                        }
                        if !self.bomb_feedback.is_empty() {
                            ui.add_space(6.0);
                            let c = if self.bomb_feedback.starts_with('✔') {
                                t::success()
                            } else {
                                t::danger()
                            };
                            ui.label(RichText::new(&self.bomb_feedback).size(12.5).color(c));
                        }
                    }

                    if !self.bomb_solo_used.is_empty() {
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(format!(
                                "Used ({}): {}",
                                self.bomb_solo_used.len(),
                                self.bomb_solo_used
                                    .iter()
                                    .rev()
                                    .take(10)
                                    .cloned()
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ))
                            .size(11.5)
                            .color(t::faint()),
                        );
                    }
                });
            });
    }

    fn layer_bomb_multiplayer(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        if !self.cloud_logged_in() {
            t::card().inner_margin(Margin::same(18)).show(ui, |ui| {
                ui.set_width(ui.available_width().min(540.0));
                ui.label(
                    RichText::new("Sign in under Settings → Cloud Account to create or join Online Layer Bomb rooms with friends!")
                        .color(t::muted()),
                );
                ui.add_space(8.0);
                if t::primary_button(ui, "Go to Settings → Cloud").clicked() {
                    self.page = Page::Settings;
                }
            });
            return;
        }

        // Poll active room every 1.2s with at most 1 request in flight
        if let Some(ref room) = self.bomb_room {
            if ctx.input(|i| i.focused) {
                ctx.request_repaint_after(Duration::from_millis(120));
                if !self.bomb_poll_inflight && Instant::now() >= self.bomb_next_poll {
                    self.bomb_next_poll = Instant::now() + Duration::from_millis(1200);
                    self.bomb_poll_inflight = true;
                    cloud::spawn_fetch_bomb_room(
                        self.cloud_session(),
                        room.code.clone(),
                        self.cloud_tx.clone(),
                        ctx.clone(),
                    );
                }
            }
        }

        let max_w = (ui.available_width() - 8.0).max(320.0);
        let Some(mut room) = self.bomb_room.clone() else {
            // Create / Join screen
            t::card().inner_margin(Margin::same(18)).show(ui, |ui| {
                ui.set_width((max_w - 38.0).max(240.0));
                ui.label(
                    RichText::new("💣 Layer Bomb — Online Multiplayer")
                        .size(18.0)
                        .strong()
                        .color(t::text()),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Create a room to customize Bomb Timer, Starting Hearts & Deathmatch rules, invite friends via Chat, or join with a 6-character code!",
                    )
                    .color(t::muted()),
                );
                ui.add_space(12.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add_enabled_ui(!self.bomb_joining, |ui| {
                        t::toggle_chip(ui, &mut self.bomb_cfg_public, "🌐 Public Room");
                        ui.add_space(6.0);
                        if t::primary_button(
                            ui,
                            if self.bomb_joining {
                                "Connecting…"
                            } else {
                                "➕  Create Room"
                            },
                        )
                        .clicked()
                        {
                            let code = random_room_code();
                            let uname = if self.save.cloud_username.is_empty() {
                                "Explorer".to_owned()
                            } else {
                                self.save.cloud_username.clone()
                            };
                            let init_lives = self.bomb_cfg_lives.clamp(1, 5);
                            let init_secs = self.bomb_cfg_secs.clamp(5, 30);
                            let new_room = BombRoom {
                                code: code.clone(),
                                host_id: self.save.cloud_user_id.clone(),
                                status: "lobby".into(),
                                state_json: BombRoomState {
                                    rev: 1,
                                    mode: "custom".into(),
                                    players: vec![BombPlayer {
                                        user_id: self.save.cloud_user_id.clone(),
                                        username: uname.clone(),
                                        lives: init_lives,
                                        score: 0,
                                    }],
                                    turn_idx: 0,
                                    current_world: String::new(),
                                    current_layer: String::new(),
                                    used_ores: Vec::new(),
                                    turn_deadline_ms: 0,
                                    turn_secs: init_secs,
                                    round: 0,
                                    last_event: format!("@{uname} created room {code}"),
                                    winner: String::new(),
                                    starting_lives: init_lives,
                                    bomb_secs: init_secs,
                                    deathmatch_enabled: self.bomb_cfg_dm_enabled,
                                    deathmatch_after_secs: self.bomb_cfg_dm_secs.clamp(30, 300),
                                    deathmatch_active: false,
                                    match_started_ms: 0,
                                    is_public: self.bomb_cfg_public,
                                },
                            };
                            self.bomb_joining = true;
                            self.bomb_feedback = format!("Creating room {code}…");
                            cloud::spawn_create_bomb_room(
                                self.cloud_session(),
                                new_room,
                                self.cloud_tx.clone(),
                                ctx.clone(),
                            );
                        }
                        ui.add_space(12.0);
                        let code_resp = ui.add(
                            egui::TextEdit::singleline(&mut self.bomb_join_code)
                                .desired_width(120.0)
                                .hint_text("ROOM CODE"),
                        );
                        let enter = code_resp.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if (ui.button("Join Room").clicked() || enter)
                            && !self.bomb_join_code.trim().is_empty()
                        {
                            let clean = self.bomb_join_code.trim().to_uppercase();
                            self.bomb_join_code = clean.clone();
                            self.bomb_joining = true;
                            self.bomb_feedback = format!("Joining room {clean}…");
                            cloud::spawn_join_bomb_room(
                                self.cloud_session(),
                                clean,
                                self.cloud_tx.clone(),
                                ctx.clone(),
                            );
                        }
                    });
                });
                if !self.bomb_feedback.is_empty() {
                    ui.add_space(6.0);
                    let c = if self.bomb_feedback.starts_with('✕') {
                        t::danger()
                    } else {
                        t::muted()
                    };
                    ui.label(RichText::new(&self.bomb_feedback).size(12.0).color(c));
                }
            });

            // Auto-refresh public lobbies every 5s when focused
            if ctx.input(|i| i.focused) && Instant::now() >= self.bomb_public_next_poll {
                self.bomb_public_next_poll = Instant::now() + Duration::from_secs(5);
                cloud::spawn_fetch_public_bomb_rooms(
                    self.cloud_session(),
                    self.cloud_tx.clone(),
                    ctx.clone(),
                );
            }
            ui.add_space(10.0);
            t::card().inner_margin(Margin::same(14)).show(ui, |ui| {
                ui.set_width((max_w - 30.0).max(240.0));
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "🌐 Public Lobbies ({})",
                            self.bomb_public_rooms.len()
                        ))
                        .size(14.0)
                        .strong()
                        .color(t::text()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("↻ Refresh").clicked() {
                            self.bomb_public_next_poll = Instant::now() + Duration::from_secs(5);
                            cloud::spawn_fetch_public_bomb_rooms(
                                self.cloud_session(),
                                self.cloud_tx.clone(),
                                ctx.clone(),
                            );
                        }
                    });
                });
                ui.add_space(6.0);
                if self.bomb_public_rooms.is_empty() {
                    ui.label(
                        RichText::new("No public lobbies open right now — create one with 🌐 Public Room!")
                            .size(12.0)
                            .color(t::faint()),
                    );
                } else {
                    let mut join_pub: Option<String> = None;
                    for pr in &self.bomb_public_rooms {
                        let host_name = pr
                            .state_json
                            .players
                            .iter()
                            .find(|p| p.user_id == pr.host_id)
                            .or_else(|| pr.state_json.players.first())
                            .map(|p| p.username.as_str())
                            .unwrap_or("Host");
                        let dm_txt = if pr.state_json.deathmatch_enabled {
                            format!("☠️ DM {}s", pr.state_json.deathmatch_after_secs)
                        } else {
                            "No DM".into()
                        };
                        Frame::new()
                            .fill(t::raised())
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("💣 @{}", host_name))
                                            .size(13.0)
                                            .strong()
                                            .color(t::text()),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "· {} player(s) · {}s · {} ♥ · {}",
                                            pr.state_json.players.len(),
                                            pr.state_json.bomb_secs.clamp(5, 30),
                                            pr.state_json.starting_lives.clamp(1, 5),
                                            dm_txt
                                        ))
                                        .size(11.5)
                                        .color(t::muted()),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui
                                            .add_enabled(
                                                !self.bomb_joining,
                                                egui::Button::new(
                                                    RichText::new("Join")
                                                        .strong()
                                                        .color(egui::Color32::from_rgb(16, 18, 22)),
                                                )
                                                .fill(t::accent()),
                                            )
                                            .clicked()
                                        {
                                            join_pub = Some(pr.code.clone());
                                        }
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                    if let Some(code) = join_pub {
                        self.bomb_joining = true;
                        self.bomb_feedback = format!("Joining public room {code}…");
                        cloud::spawn_join_bomb_room(
                            self.cloud_session(),
                            code,
                            self.cloud_tx.clone(),
                            ctx.clone(),
                        );
                    }
                }
            });
            if !self.save.bomb_history.is_empty() {
                ui.add_space(10.0);
                t::card().inner_margin(Margin::same(12)).show(ui, |ui| {
                    ui.set_width((max_w - 30.0).max(240.0));
                    egui::CollapsingHeader::new(
                        RichText::new(format!(
                            "📜 Recent Multiplayer Matches ({} wins · {} games)",
                            self.save.bomb_multi_wins,
                            self.save.bomb_history.len()
                        ))
                        .size(13.5)
                        .strong()
                        .color(t::text()),
                    )
                    .id_salt("bomb-history-collapse")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.add_space(4.0);
                        for m in self.save.bomb_history.iter().take(6) {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(if m.won { "🏆 WIN" } else { "💀 LOSS" })
                                        .size(11.5)
                                        .strong()
                                        .color(if m.won { t::gold() } else { t::muted() }),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {}p · Winner: @{} · My score: {}",
                                        m.mode, m.players_count, m.winner, m.my_score
                                    ))
                                    .size(12.0)
                                    .color(t::text()),
                                );
                                ui.label(RichText::new(&m.date).size(11.0).color(t::faint()));
                            });
                        }
                    });
                });
            }
            return;
        };

        let is_host = room.host_id == self.save.cloud_user_id;
        let my_id = self.save.cloud_user_id.clone();

        ScrollArea::vertical()
            .id_salt("bomb-mp-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(max_w);
                t::card().inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width((max_w - 34.0).max(240.0));
                    // Room Header
                    let mut leave_clicked = false;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!("💣 Room  {}", room.code))
                                .size(17.0)
                                .strong()
                                .color(t::accent()),
                        );
                        if ui.small_button("📋 Copy Code").clicked() {
                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                let _ = cb.set_text(room.code.clone());
                                self.bomb_feedback = format!("📋 Code {} copied!", room.code);
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if t::danger_button(ui, "Leave Room").clicked() {
                                leave_clicked = true;
                            }
                        });
                    });
                    if leave_clicked {
                        let code = room.code.clone();
                        self.bomb_room = None;
                        self.bomb_joining = false;
                        self.bomb_poll_inflight = false;
                        self.bomb_timeout_sent_rev = 0;
                        self.bomb_input.clear();
                        self.bomb_feedback.clear();
                        cloud::spawn_leave_bomb_room(
                            self.cloud_session(),
                            code,
                            self.cloud_tx.clone(),
                            ctx.clone(),
                        );
                        return;
                    }
                    if !room.state_json.last_event.is_empty() {
                        ui.label(
                            RichText::new(&room.state_json.last_event)
                                .size(12.0)
                                .color(t::muted()),
                        );
                    }
                    ui.add_space(10.0);

                    // Players Row
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
                        for (idx, pl) in room.state_json.players.iter().enumerate() {
                            let is_turn = room.status == "playing" && room.state_json.turn_idx == idx;
                            let is_room_host = pl.user_id == room.host_id;
                            Frame::new()
                                .fill(if is_turn {
                                    t::accent().gamma_multiply(0.16)
                                } else {
                                    t::raised()
                                })
                                .stroke(Stroke::new(
                                    if is_turn { 1.6_f32 } else { 1.0_f32 },
                                    if is_turn { t::accent() } else { t::border() },
                                ))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        let name_lbl = if is_room_host {
                                            format!("👑 @{}", pl.username)
                                        } else {
                                            format!("@{}", pl.username)
                                        };
                                        ui.label(
                                            RichText::new(name_lbl)
                                                .size(13.0)
                                                .strong()
                                                .color(if pl.lives == 0 {
                                                    t::faint()
                                                } else {
                                                    t::text()
                                                }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{}  ·  {} pts",
                                                hearts_str(pl.lives, room.state_json.starting_lives),
                                                pl.score
                                            ))
                                            .size(11.5)
                                            .color(if pl.lives == 0 {
                                                t::faint()
                                            } else {
                                                t::danger()
                                            }),
                                        );
                                    });
                                });
                        }
                    });

                    ui.add_space(12.0);

                    if room.status == "lobby" {
                        // Host-customizable Match Settings
                        let dm_label = if room.state_json.deathmatch_enabled {
                            format!("☠️ Deathmatch at {}s", room.state_json.deathmatch_after_secs)
                        } else {
                            "☠️ Deathmatch OFF".into()
                        };
                        Frame::new()
                            .fill(t::sunken())
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::same(12))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                t::section(ui, "Match Settings");
                                if is_host {
                                    let mut cfg_changed = false;
                                    let mut b_secs = room.state_json.bomb_secs.clamp(5, 30);
                                    let mut s_lives = room.state_json.starting_lives.clamp(1, 5);
                                    let mut dm_on = room.state_json.deathmatch_enabled;
                                    let mut dm_secs =
                                        room.state_json.deathmatch_after_secs.clamp(30, 300);

                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("⏱ Bomb Timer")
                                                .size(12.5)
                                                .color(t::muted()),
                                        );
                                        if ui
                                            .add(egui::Slider::new(&mut b_secs, 5..=30).suffix("s"))
                                            .changed()
                                        {
                                            cfg_changed = true;
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("♥ Starting Hearts")
                                                .size(12.5)
                                                .color(t::muted()),
                                        );
                                        if ui
                                            .add(
                                                egui::Slider::new(&mut s_lives, 1..=5)
                                                    .suffix(" ♥"),
                                            )
                                            .changed()
                                        {
                                            cfg_changed = true;
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        if ui
                                            .checkbox(
                                                &mut dm_on,
                                                RichText::new(
                                                    "☠️ Deathmatch (sets all alive players to 1 ♥)",
                                                )
                                                .size(12.5),
                                            )
                                            .changed()
                                        {
                                            cfg_changed = true;
                                        }
                                    });
                                    if dm_on {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("☠️ Deathmatch After")
                                                    .size(12.5)
                                                    .color(t::muted()),
                                            );
                                            if ui
                                                .add(
                                                    egui::Slider::new(&mut dm_secs, 30..=300)
                                                        .suffix("s"),
                                                )
                                                .changed()
                                            {
                                                cfg_changed = true;
                                            }
                                        });
                                    }
                                    if cfg_changed {
                                        self.bomb_cfg_secs = b_secs;
                                        self.bomb_cfg_lives = s_lives;
                                        self.bomb_cfg_dm_enabled = dm_on;
                                        self.bomb_cfg_dm_secs = dm_secs;
                                        room.state_json.bomb_secs = b_secs;
                                        room.state_json.starting_lives = s_lives;
                                        room.state_json.deathmatch_enabled = dm_on;
                                        room.state_json.deathmatch_after_secs = dm_secs;
                                        for p in &mut room.state_json.players {
                                            p.lives = s_lives;
                                        }
                                        room.state_json.rev = room.state_json.rev.saturating_add(1);
                                        self.bomb_room = Some(room.clone());
                                        cloud::spawn_update_bomb_room(
                                            self.cloud_session(),
                                            room.clone(),
                                            self.cloud_tx.clone(),
                                            ctx.clone(),
                                        );
                                    }
                                } else {
                                    ui.label(
                                        RichText::new(format!(
                                            "⏱ {}s per turn  ·  ♥ {} heart(s)  ·  {}",
                                            room.state_json.bomb_secs.clamp(5, 30),
                                            room.state_json.starting_lives.clamp(1, 5),
                                            dm_label
                                        ))
                                        .size(12.5)
                                        .color(t::text()),
                                    );
                                }
                            });
                        ui.add_space(10.0);

                        // Invite friends via DM
                        let accepted_friends: Vec<_> = self
                            .cloud_friends
                            .iter()
                            .filter(|f| f.status == "accepted")
                            .cloned()
                            .collect();
                        if !accepted_friends.is_empty() {
                            ui.label(
                                RichText::new("Invite a friend (sends clickable invite in Chat):")
                                    .size(12.0)
                                    .color(t::muted()),
                            );
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for f in &accepted_friends {
                                    if ui
                                        .small_button(format!("📩 Invite @{}", f.profile.username))
                                        .clicked()
                                    {
                                        let msg = format!(
                                            "💣 Layer Bomb Invite! Join room: {}",
                                            room.code
                                        );
                                        cloud::spawn_send_message(
                                            self.cloud_session(),
                                            Some(f.profile.id.clone()),
                                            msg,
                                            self.cloud_tx.clone(),
                                            ctx.clone(),
                                        );
                                        self.bomb_feedback =
                                            format!("📩 Invite sent to @{}!", f.profile.username);
                                    }
                                }
                            });
                            ui.add_space(10.0);
                        }
                        if is_host {
                            if t::primary_button(ui, "▶  Start Match").clicked() {
                                let init_lives = room.state_json.starting_lives.clamp(1, 5);
                                let init_secs = room.state_json.bomb_secs.clamp(5, 30);
                                let (w, l) =
                                    pick_bomb_target(&self.data, &[], BombRules::Classic);
                                for p in &mut room.state_json.players {
                                    p.lives = init_lives;
                                    p.score = 0;
                                }
                                let now_ms = now_epoch_ms();
                                room.status = "playing".into();
                                room.state_json.mode = "custom".into();
                                room.state_json.rev = room.state_json.rev.saturating_add(1);
                                room.state_json.turn_idx = 0;
                                room.state_json.current_world = w;
                                room.state_json.current_layer = l;
                                room.state_json.used_ores.clear();
                                room.state_json.turn_secs = init_secs;
                                room.state_json.turn_deadline_ms = now_ms + init_secs * 1000;
                                room.state_json.match_started_ms = now_ms;
                                room.state_json.deathmatch_active = false;
                                room.state_json.round = 1;
                                room.state_json.winner.clear();
                                room.state_json.last_event = format!(
                                    "Match started! ({init_secs}s · {init_lives} ♥ · {dm_label})"
                                );
                                self.bomb_turn_rev = room.state_json.rev;
                                self.bomb_turn_started = Instant::now();
                                self.bomb_mp_match_started = Instant::now();
                                self.bomb_timeout_sent_rev = 0;
                                self.bomb_feedback.clear();
                                self.bomb_focus_input = true;
                                self.bomb_room = Some(room.clone());
                                cloud::spawn_update_bomb_room(
                                    self.cloud_session(),
                                    room,
                                    self.cloud_tx.clone(),
                                    ctx.clone(),
                                );
                            }
                        } else {
                            ui.label(
                                RichText::new("Waiting for the host to start the match…")
                                    .color(t::muted()),
                            );
                        }
                    } else if room.status == "playing" {
                        // Clock-skew-free countdown anchored to local Instant when rev changed
                        let total_secs = room.state_json.turn_secs.max(1) as f32;
                        let elapsed_secs = self.bomb_turn_started.elapsed().as_secs_f32();
                        let rem_secs = (total_secs - elapsed_secs).max(0.0);

                        // Deathmatch status & Host trigger
                        if room.state_json.deathmatch_enabled {
                            if room.state_json.deathmatch_active {
                                Frame::new()
                                    .fill(t::danger().gamma_multiply(0.18))
                                    .stroke(Stroke::new(1.2_f32, t::danger()))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::symmetric(10, 5))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new("☠️ DEATHMATCH ACTIVE — All alive players set to 1 ♥!")
                                                .size(12.5)
                                                .strong()
                                                .color(t::danger()),
                                        );
                                    });
                                ui.add_space(6.0);
                            } else {
                                let match_elapsed = if room.state_json.match_started_ms > 0 {
                                    now_epoch_ms()
                                        .saturating_sub(room.state_json.match_started_ms)
                                        / 1000
                                } else {
                                    self.bomb_mp_match_started.elapsed().as_secs()
                                };
                                let dm_after = room.state_json.deathmatch_after_secs.clamp(30, 300);
                                if is_host && match_elapsed >= dm_after {
                                    room.state_json.deathmatch_active = true;
                                    for p in &mut room.state_json.players {
                                        if p.lives > 1 {
                                            p.lives = 1;
                                        }
                                    }
                                    room.state_json.rev = room.state_json.rev.saturating_add(1);
                                    room.state_json.last_event =
                                        "☠️ DEATHMATCH! All alive players set to 1 ♥!".into();
                                    self.bomb_turn_rev = room.state_json.rev;
                                    self.bomb_room = Some(room.clone());
                                    cloud::spawn_update_bomb_room(
                                        self.cloud_session(),
                                        room,
                                        self.cloud_tx.clone(),
                                        ctx.clone(),
                                    );
                                    return;
                                }
                                let dm_rem = dm_after.saturating_sub(match_elapsed);
                                ui.label(
                                    RichText::new(format!(
                                        "☠️ Deathmatch in {}:{:02}",
                                        dm_rem / 60,
                                        dm_rem % 60
                                    ))
                                    .size(12.0)
                                    .strong()
                                    .color(t::gold()),
                                );
                                ui.add_space(4.0);
                            }
                        }

                        let active_player = room
                            .state_json
                            .players
                            .get(room.state_json.turn_idx)
                            .cloned();
                        let is_my_turn = active_player
                            .as_ref()
                            .is_some_and(|p| p.user_id == my_id && p.lives > 0);

                        paint_bomb_timer(
                            ui,
                            rem_secs,
                            total_secs,
                            &room.state_json.current_world,
                            &room.state_json.current_layer,
                            BombRules::Classic,
                        );
                        ui.add_space(12.0);

                        // Single-writer timeout: host handles at 0s; non-host active player only after +2.5s fallback
                        let should_timeout = self.bomb_timeout_sent_rev != room.state_json.rev
                            && ((is_host && rem_secs <= 0.0)
                                || (!is_host && is_my_turn && elapsed_secs >= total_secs + 2.5));
                        if should_timeout {
                            self.bomb_timeout_sent_rev = room.state_json.rev;
                            let idx = room.state_json.turn_idx;
                            if let Some(pl) = room.state_json.players.get_mut(idx) {
                                pl.lives = pl.lives.saturating_sub(1);
                                room.state_json.last_event = format!(
                                    "💥 BOOM! @{} ran out of time (-1 ❤)!",
                                    pl.username
                                );
                            }
                            let alive: Vec<&BombPlayer> = room
                                .state_json
                                .players
                                .iter()
                                .filter(|p| p.lives > 0)
                                .collect();
                            if alive.len() <= 1 && room.state_json.players.len() > 1 {
                                room.status = "finished".into();
                                room.state_json.winner = alive
                                    .first()
                                    .map(|p| p.username.clone())
                                    .unwrap_or_else(|| "Nobody".into());
                            } else if alive.is_empty() {
                                room.status = "finished".into();
                                room.state_json.winner = "Nobody".into();
                            } else {
                                let (nw, nl) = pick_bomb_target(
                                    &self.data,
                                    &room.state_json.used_ores,
                                    BombRules::Classic,
                                );
                                room.state_json.turn_idx =
                                    next_alive_index(&room.state_json.players, idx);
                                room.state_json.current_world = nw;
                                room.state_json.current_layer = nl;
                                room.state_json.turn_deadline_ms =
                                    now_epoch_ms() + room.state_json.turn_secs * 1000;
                            }
                            room.state_json.rev = room.state_json.rev.saturating_add(1);
                            self.bomb_turn_rev = room.state_json.rev;
                            self.bomb_turn_started = Instant::now();
                            self.bomb_feedback.clear();
                            self.bomb_room = Some(room.clone());
                            cloud::spawn_update_bomb_room(
                                self.cloud_session(),
                                room,
                                self.cloud_tx.clone(),
                                ctx.clone(),
                            );
                            return;
                        }

                        if is_my_turn {
                            ui.label(
                                RichText::new("🔥 YOUR TURN!")
                                    .size(14.0)
                                    .strong()
                                    .color(t::accent()),
                            );
                            ui.add_space(4.0);
                            let suggestion =
                                closest_block_suggestion(&self.data, &self.bomb_input);
                            let w = (ui.available_width() - 90.0).max(140.0);
                            let mut submitted_guess = bomb_ghost_input(
                                ui,
                                &mut self.bomb_input,
                                suggestion.as_deref(),
                                w,
                                &mut self.bomb_focus_input,
                            );
                            if self.bomb_hints_enabled {
                                let hints = hint_suggestions(
                                    &self.data,
                                    &room.state_json.current_world,
                                    &room.state_json.current_layer,
                                    &self.bomb_input,
                                    &room.state_json.used_ores,
                                    BombRules::Classic,
                                );
                                if !hints.is_empty() {
                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(RichText::new("💡").size(11.5).color(t::gold()));
                                        for h in hints {
                                            if ui.small_button(&h).clicked() {
                                                submitted_guess = Some(h);
                                            }
                                        }
                                    });
                                }
                            }
                            if let Some(guess) = submitted_guess {
                                match check_ore_for_rules(
                                    &self.data,
                                    &room.state_json.current_world,
                                    &room.state_json.current_layer,
                                    &guess,
                                    &room.state_json.used_ores,
                                    BombRules::Classic,
                                ) {
                                    Ok(ore) => {
                                        let name = ore.name.clone();
                                        let idx = room.state_json.turn_idx;
                                        let uname = room.state_json.players[idx].username.clone();
                                        room.state_json.players[idx].score += 1;
                                        room.state_json.used_ores.push(name.clone());
                                        room.state_json.round += 1;
                                        let base_s = room.state_json.bomb_secs.clamp(5, 30);
                                        room.state_json.turn_secs = base_s
                                            .saturating_sub(room.state_json.round as u64 / 5)
                                            .max(5);
                                        let (nw, nl) = pick_bomb_target(
                                            &self.data,
                                            &room.state_json.used_ores,
                                            BombRules::Classic,
                                        );
                                        room.state_json.turn_idx =
                                            next_alive_index(&room.state_json.players, idx);
                                        room.state_json.current_world = nw;
                                        room.state_json.current_layer = nl;
                                        room.state_json.turn_deadline_ms =
                                            now_epoch_ms() + room.state_json.turn_secs * 1000;
                                        room.state_json.rev =
                                            room.state_json.rev.saturating_add(1);
                                        room.state_json.last_event =
                                            format!("✔ @{uname} named {name}!");
                                        self.bomb_turn_rev = room.state_json.rev;
                                        self.bomb_turn_started = Instant::now();
                                        self.bomb_input.clear();
                                        self.bomb_feedback.clear();
                                        self.bomb_room = Some(room.clone());
                                        cloud::spawn_update_bomb_room(
                                            self.cloud_session(),
                                            room,
                                            self.cloud_tx.clone(),
                                            ctx.clone(),
                                        );
                                    }
                                    Err(msg) => {
                                        self.bomb_feedback = format!("✕ {msg}");
                                        self.bomb_focus_input = true;
                                    }
                                }
                            }
                        } else if let Some(ap) = active_player {
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(format!("Waiting for @{}…", ap.username))
                                        .size(14.0)
                                        .color(t::muted()),
                                );
                            });
                        }
                    } else {
                        // Record finished match once per (code, rev)
                        let finish_key = format!("{}:{}", room.code, room.state_json.rev);
                        if self.bomb_last_recorded != finish_key {
                            self.bomb_last_recorded = finish_key;
                            let won = !self.save.cloud_username.is_empty()
                                && room
                                    .state_json
                                    .winner
                                    .eq_ignore_ascii_case(&self.save.cloud_username);
                            if won && room.state_json.players.len() > 1 {
                                self.save.bomb_multi_wins += 1;
                            }
                            let my_score = room
                                .state_json
                                .players
                                .iter()
                                .find(|p| p.user_id == my_id)
                                .map(|p| p.score)
                                .unwrap_or(0);
                            self.save.bomb_history.insert(
                                0,
                                v22::BombMatchRecord {
                                    date: now_sync_timestamp(),
                                    mode: BombRules::from_str(&room.state_json.mode)
                                        .label()
                                        .to_owned(),
                                    players_count: room.state_json.players.len(),
                                    winner: room.state_json.winner.clone(),
                                    won,
                                    my_score,
                                },
                            );
                            self.save.bomb_history.truncate(20);
                            self.persist();
                        }
                        // Finished
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(format!("🏆 Winner: @{}!", room.state_json.winner))
                                    .size(20.0)
                                    .strong()
                                    .color(t::gold()),
                            );
                            ui.add_space(10.0);
                            if is_host && t::primary_button(ui, "Play Again").clicked() {
                                room.status = "lobby".into();
                                room.state_json.rev = room.state_json.rev.saturating_add(1);
                                room.state_json.last_event = "Returned to lobby.".into();
                                self.bomb_turn_rev = room.state_json.rev;
                                self.bomb_turn_started = Instant::now();
                                self.bomb_timeout_sent_rev = 0;
                                self.bomb_feedback.clear();
                                self.bomb_room = Some(room.clone());
                                cloud::spawn_update_bomb_room(
                                    self.cloud_session(),
                                    room,
                                    self.cloud_tx.clone(),
                                    ctx.clone(),
                                );
                            }
                        });
                    }

                    if !self.bomb_feedback.is_empty() {
                        ui.add_space(6.0);
                        let c = if self.bomb_feedback.starts_with('✕') {
                            t::danger()
                        } else if self.bomb_feedback.starts_with('✔')
                            || self.bomb_feedback.starts_with("📋")
                            || self.bomb_feedback.starts_with("📩")
                        {
                            t::success()
                        } else {
                            t::muted()
                        };
                        ui.label(RichText::new(&self.bomb_feedback).size(12.0).color(c));
                    }
                });
            });
    }
}
