//! v2.2.0 features: Community Titles, Custom Goals/Challenges, Global Flex Card Export,
//! Online Presence formatting, and 1v1 Online Quiz Race Duel.

use super::cloud::{self, DuelPlayer, DuelQuestion, DuelRoom, DuelRoomState};
use super::theme as t;
use super::*;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, Rect, RichText,
    ScrollArea, Sense, Stroke, Ui, Vec2,
};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub(super) struct BombMatchRecord {
    pub date: String,
    pub mode: String,
    pub players_count: usize,
    pub winner: String,
    pub won: bool,
    pub my_score: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) enum GoalKind {
    CompleteLayer { world: String, layer: String },
    ReachGlobals { target: usize },
    CompleteTierInWorld { world: String, tier: String },
    ReachBlocks { target: usize },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct CustomGoal {
    pub title: String,
    pub kind: GoalKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DuelQuizKind {
    WorldLayer,
    Zoomed,
    Guesser,
}

impl DuelQuizKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WorldLayer => "world_layer",
            Self::Zoomed => "zoomed",
            Self::Guesser => "guesser",
        }
    }
    pub fn from_code(s: &str) -> Self {
        match s {
            "zoomed" => Self::Zoomed,
            "guesser" => Self::Guesser,
            _ => Self::WorldLayer,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::WorldLayer => "World / Layer",
            Self::Zoomed => "Zoomed Quiz",
            Self::Guesser => "Rarity Guesser",
        }
    }
}

pub(super) struct CommunityTitle {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub requirement: &'static str,
    pub color: Color32,
    pub unlocked: bool,
}

/// Parses an ISO-8601 UTC timestamp (`YYYY-MM-DDTHH:MM:SS...`) into epoch seconds.
pub(super) fn parse_iso_epoch_secs(iso: &str) -> Option<i64> {
    let s = iso.trim();
    if s.len() < 19 {
        return None;
    }
    let y = s.get(0..4)?.parse::<i32>().ok()?;
    let m = s.get(5..7)?.parse::<u32>().ok()?;
    let d = s.get(8..10)?.parse::<u32>().ok()?;
    let hh = s.get(11..13)?.parse::<i64>().ok()?;
    let mm = s.get(14..16)?.parse::<i64>().ok()?;
    let ss = s.get(17..19)?.parse::<i64>().ok()?;
    let days = days_from_civil(y, m, d);
    Some(days * 86_400 + hh * 3600 + mm * 60 + ss)
}

/// Returns `(is_online, human_label)` from a `last_seen_at` ISO timestamp.
pub(super) fn format_presence(last_seen_at: &str, activity: &str) -> (bool, String) {
    let Some(ts) = parse_iso_epoch_secs(last_seen_at) else {
        return (false, "Offline".into());
    };
    let now = std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let age = (now - ts).max(0);
    if age <= 180 {
        let lbl = if activity.trim().is_empty() {
            "Online".into()
        } else {
            activity.trim().to_owned()
        };
        (true, lbl)
    } else if age < 3600 {
        (false, format!("Last seen {}m ago", (age / 60).max(1)))
    } else if age < 86_400 {
        (false, format!("Last seen {}h ago", age / 3600))
    } else {
        (false, format!("Last seen {}d ago", age / 86_400))
    }
}

fn now_epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn random_duel_code() -> String {
    const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..6)
        .map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char)
        .collect()
}

fn generate_duel_questions(data: &GameData, kind: DuelQuizKind) -> Vec<DuelQuestion> {
    let mut rng = rand::thread_rng();
    let mut questions = Vec::new();
    let mut pool: Vec<&Ore> = match kind {
        DuelQuizKind::Guesser => data
            .ores
            .iter()
            .filter(|o| o.rarity >= 1_000_000.0)
            .collect(),
        _ => data.ores.iter().collect(),
    };
    if pool.is_empty() {
        return questions;
    }
    pool.shuffle(&mut rng);
    let world_pool = worlds(data);
    let layer_pool: Vec<String> = layers(data, "All")
        .into_iter()
        .map(|(_, l)| l)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    for ore in pool.into_iter().take(10) {
        match kind {
            DuelQuizKind::WorldLayer => {
                let ask_layer = rng.gen_bool(0.5) && layer_pool.len() >= 4;
                let (prompt, correct, distractors) = if ask_layer {
                    let ans = badge_layer(ore).to_owned();
                    let mut opts: Vec<String> = layer_pool
                        .iter()
                        .filter(|l| **l != ans)
                        .cloned()
                        .collect();
                    opts.shuffle(&mut rng);
                    (
                        format!("Which Layer is {} found in?", ore.name),
                        ans,
                        opts,
                    )
                } else {
                    let ans = ore.world.clone();
                    let mut opts: Vec<String> = world_pool
                        .iter()
                        .filter(|w| **w != ans)
                        .cloned()
                        .collect();
                    opts.shuffle(&mut rng);
                    (
                        format!("Which World is {} found in?", ore.name),
                        ans,
                        opts,
                    )
                };
                let mut choices: Vec<String> = distractors.into_iter().take(3).collect();
                choices.push(correct.clone());
                choices.shuffle(&mut rng);
                let correct_idx = choices.iter().position(|c| c == &correct).unwrap_or(0);
                questions.push(DuelQuestion {
                    ore_name: ore.name.clone(),
                    prompt,
                    choices,
                    correct_idx,
                    target_rarity: ore.rarity,
                    zoom_uv: [0.3, 0.3],
                });
            }
            DuelQuizKind::Zoomed => {
                let mut others: Vec<String> = data
                    .ores
                    .iter()
                    .filter(|o| o.name != ore.name)
                    .map(|o| o.name.clone())
                    .collect::<HashSet<_>>()
                    .into_iter()
                    .collect();
                others.shuffle(&mut rng);
                let mut choices: Vec<String> = others.into_iter().take(3).collect();
                choices.push(ore.name.clone());
                choices.shuffle(&mut rng);
                let correct_idx = choices.iter().position(|c| c == &ore.name).unwrap_or(0);
                questions.push(DuelQuestion {
                    ore_name: ore.name.clone(),
                    prompt: "Identify this zoomed-in block!".into(),
                    choices,
                    correct_idx,
                    target_rarity: ore.rarity,
                    zoom_uv: [rng.gen_range(0.15..0.52), rng.gen_range(0.15..0.52)],
                });
            }
            DuelQuizKind::Guesser => {
                // 4 multiple-choice rarity options so both players race fast and fairly
                let fmt_r = |v: f64| -> String {
                    if v >= 1_000_000_000.0 {
                        format!("1/{:.2}B", v / 1_000_000_000.0)
                    } else if v >= 1_000_000.0 {
                        format!("1/{:.2}M", v / 1_000_000.0)
                    } else if v >= 1_000.0 {
                        format!("1/{:.1}K", v / 1_000.0)
                    } else {
                        format!("1/{:.0}", v)
                    }
                };
                let mults = [0.25_f64, 0.5, 2.0, 4.0, 0.35, 3.0];
                let mut m_pick: Vec<f64> = mults.to_vec();
                m_pick.shuffle(&mut rng);
                let correct = fmt_r(ore.rarity);
                let mut choices = vec![correct.clone()];
                for m in m_pick {
                    let fake = fmt_r((ore.rarity * m).max(10.0));
                    if !choices.contains(&fake) {
                        choices.push(fake);
                    }
                    if choices.len() >= 4 {
                        break;
                    }
                }
                choices.shuffle(&mut rng);
                let correct_idx = choices.iter().position(|c| c == &correct).unwrap_or(0);
                questions.push(DuelQuestion {
                    ore_name: ore.name.clone(),
                    prompt: format!("What is the rarity of {}?", ore.name),
                    choices,
                    correct_idx,
                    target_rarity: ore.rarity,
                    zoom_uv: [0.3, 0.3],
                });
            }
        }
    }
    questions
}

impl App {
    pub(super) fn current_activity_label(&self) -> String {
        if let Some(ref r) = self.bomb_room {
            return format!("In Layer Bomb ({})", r.code);
        }
        if let Some(ref d) = self.duel_room {
            return format!("In 1v1 Duel ({})", d.code);
        }
        match self.page {
            Page::Home => "On Dashboard".into(),
            Page::Encyclopedia => "Browsing Encyclopedia".into(),
            Page::Completionist => "Checking Collection".into(),
            Page::Tracker => "Viewing Tracker".into(),
            Page::Social => match self.social_tab {
                social::SocialTab::Chat => "Chatting".into(),
                social::SocialTab::GlobalTrack => "Watching Global Track".into(),
                social::SocialTab::Leaderboard => "Checking Leaderboards".into(),
                _ => "In Social & Cloud".into(),
            },
            Page::Profile => "Customizing Profile".into(),
            Page::Games => "Playing Minigames".into(),
            Page::Customization => "Customizing App".into(),
            Page::Settings => "In Settings".into(),
            Page::Admin => "In Admin Panel".into(),
        }
    }

    pub(super) fn compute_community_titles(&self) -> Vec<CommunityTitle> {
        let (done, total) = progress(&self.data.ores, &self.save.completed, None, None);
        let globals = self.count_globals();
        let zenith_keys: HashSet<String> = self
            .data
            .ores
            .iter()
            .filter(|o| {
                o.tier
                    .trim()
                    .trim_end_matches(" ores")
                    .trim_end_matches(" ore")
                    .trim()
                    .eq_ignore_ascii_case("zenith")
            })
            .map(|o| completion_key(&o.world, &o.name))
            .collect();
        let has_zenith = zenith_keys.iter().any(|k| self.save.completed.contains(k))
            || self
                .save
                .discord_drops
                .iter()
                .any(|d| zenith_keys.contains(&d.ore_key));
        let bomb_best = self
            .save
            .records
            .get("layer_bomb_solo")
            .copied()
            .unwrap_or(0);
        let unique_picks: HashSet<String> = self
            .save
            .discord_drops
            .iter()
            .filter_map(|d| extract_pickaxe(&d.loadout))
            .collect();
        let variants_count =
            self.save.completed_ionized.len() + self.save.completed_spectral.len();
        let worlds_done = worlds(&self.data)
            .iter()
            .filter(|w| {
                let (d, tt) = progress(&self.data.ores, &self.save.completed, Some(w), None);
                tt > 0 && d == tt
            })
            .count();

        vec![
            CommunityTitle {
                id: "global_hunter",
                label: "🌍 Global Hunter",
                description: "You have officially struck a server-wide REx Global drop.",
                requirement: "Track at least 1 Global drop",
                color: t::gold(),
                unlocked: globals >= 1,
            },
            CommunityTitle {
                id: "global_legend",
                label: "👑 Global Legend",
                description: "A true RNG powerhouse with double-digit Global finds under your belt.",
                requirement: "Track 10+ Global drops",
                color: Color32::from_rgb(255, 196, 61),
                unlocked: globals >= 10,
            },
            CommunityTitle {
                id: "zenith_seeker",
                label: "✨ Zenith Seeker",
                description: "Touched the pinnacle of rarity by uncovering a Zenith-tier block.",
                requirement: "Own or pull a Zenith-tier block",
                color: Color32::from_rgb(56, 255, 25),
                unlocked: has_zenith,
            },
            CommunityTitle {
                id: "bomb_champion",
                label: "💣 Layer Bomb Champion",
                description: "Master of REx ore knowledge under pressure in Layer Bomb.",
                requirement: "Win a Multiplayer Layer Bomb match or score 15+ Solo",
                color: t::danger(),
                unlocked: self.save.bomb_multi_wins >= 1 || bomb_best >= 15,
            },
            CommunityTitle {
                id: "pickaxe_collector",
                label: "⛏ Pickaxe Collector",
                description: "Versatile miner who puts a full arsenal of pickaxes to work.",
                requirement: "Record drops with 3+ different pickaxes",
                color: t::accent(),
                unlocked: unique_picks.len() >= 3,
            },
            CommunityTitle {
                id: "variant_master",
                label: "⚡ Variant Master",
                description: "Collector of rare Ionized and Spectral mutations across the mines.",
                requirement: "Unlock 5+ Ionized or Spectral variants",
                color: t::variant_color(discord::Variant::Ionized),
                unlocked: variants_count >= 5,
            },
            CommunityTitle {
                id: "world_conqueror",
                label: "🏆 World Conqueror",
                description: "Cleared every single ore from an entire world's collection.",
                requirement: "Complete all blocks in at least 1 World",
                color: Color32::from_rgb(175, 130, 255),
                unlocked: worlds_done >= 1,
            },
            CommunityTitle {
                id: "completionist",
                label: "💎 True Completionist",
                description: "Ultimate REx legend who has unlocked 100% of every block in the game.",
                requirement: "Unlock 100% of all REx blocks",
                color: t::variant_color(discord::Variant::Spectral),
                unlocked: total > 0 && done == total,
            },
        ]
    }

    pub(super) fn active_title_display(&self) -> String {
        let titles = self.compute_community_titles();
        if !self.save.active_title.is_empty() {
            if let Some(t_def) = titles
                .iter()
                .find(|t_def| t_def.id == self.save.active_title && t_def.unlocked)
            {
                return t_def.label.to_owned();
            }
        }
        titles
            .iter()
            .rev()
            .find(|t_def| t_def.unlocked)
            .map(|t_def| t_def.label.to_owned())
            .unwrap_or_default()
    }

    pub(super) fn profile_titles_section(&mut self, ui: &mut Ui) {
        let titles = self.compute_community_titles();
        let unlocked_cnt = titles.iter().filter(|t_def| t_def.unlocked).count();
        let equipped_lbl = self.active_title_display();
        let header_text = if equipped_lbl.is_empty() {
            format!("🎖 Community Titles ({unlocked_cnt} / {})", titles.len())
        } else {
            format!(
                "🎖 Community Titles ({unlocked_cnt} / {})  ·  Equipped: {equipped_lbl}",
                titles.len()
            )
        };
        t::card().inner_margin(Margin::same(12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::CollapsingHeader::new(
                RichText::new(header_text)
                    .size(14.0)
                    .strong()
                    .color(t::text()),
            )
            .id_salt("profile-titles-collapse")
            .default_open(false)
            .show(ui, |ui| {
                ui.add_space(6.0);
                let avail_w = ui.available_width().max(180.0);
                let (cols, col_w) = pages::grid(avail_w, 230.0, 8.0);
                let inner_w = (col_w - 22.0).max(140.0);
                for row in titles.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                        for td in row {
                            let selected = self.save.active_title == td.id && td.unlocked;
                            let resp = Frame::new()
                                .fill(if selected {
                                    td.color.gamma_multiply(0.18)
                                } else if td.unlocked {
                                    t::raised()
                                } else {
                                    t::sunken()
                                })
                                .stroke(Stroke::new(
                                    if selected { 1.6_f32 } else { 1.0_f32 },
                                    if selected {
                                        td.color
                                    } else if td.unlocked {
                                        td.color.gamma_multiply(0.45)
                                    } else {
                                        t::border()
                                    },
                                ))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::symmetric(10, 8))
                                .show(ui, |ui| {
                                    ui.set_width(inner_w);
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(td.label)
                                                        .size(12.5)
                                                        .strong()
                                                        .color(if td.unlocked {
                                                            td.color
                                                        } else {
                                                            t::faint()
                                                        }),
                                                )
                                                .truncate(),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    let (st_txt, st_col) = if selected {
                                                        ("✔ Equipped", td.color)
                                                    } else if td.unlocked {
                                                        ("Click to equip", t::success())
                                                    } else {
                                                        ("Locked", t::faint())
                                                    };
                                                    ui.label(
                                                        RichText::new(st_txt)
                                                            .size(10.0)
                                                            .strong()
                                                            .color(st_col),
                                                    );
                                                },
                                            );
                                        });
                                        ui.add_space(2.0);
                                        ui.label(
                                            RichText::new(td.description)
                                                .size(11.0)
                                                .color(if td.unlocked {
                                                    t::text().gamma_multiply(0.85)
                                                } else {
                                                    t::muted()
                                                }),
                                        );
                                        ui.add_space(2.0);
                                        ui.label(
                                            RichText::new(td.requirement)
                                                .size(10.0)
                                                .italics()
                                                .color(t::faint()),
                                        );
                                    });
                                })
                                .response
                                .interact(Sense::click());
                            let tooltip = format!(
                                "{}\n{}\nRequirement: {}",
                                td.label, td.description, td.requirement
                            );
                            if td.unlocked {
                                if resp
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(tooltip)
                                    .clicked()
                                {
                                    self.save.active_title = td.id.to_owned();
                                    self.persist();
                                }
                            } else {
                                resp.on_hover_text(tooltip);
                            }
                        }
                    });
                    ui.add_space(6.0);
                }
            });
        });
    }

    pub(super) fn goal_progress(&self, goal: &CustomGoal) -> (usize, usize) {
        match &goal.kind {
            GoalKind::CompleteLayer { world, layer } => {
                progress(&self.data.ores, &self.save.completed, Some(world), Some(layer))
            }
            GoalKind::ReachGlobals { target } => (self.count_globals().min(*target), *target),
            GoalKind::CompleteTierInWorld { world, tier } => {
                let mut done = 0usize;
                let mut total = 0usize;
                for o in &self.data.ores {
                    if o.world == *world && displayed_tier(o).eq_ignore_ascii_case(tier) {
                        total += 1;
                        if self.save.completed.contains(&completion_key(&o.world, &o.name)) {
                            done += 1;
                        }
                    }
                }
                (done, total)
            }
            GoalKind::ReachBlocks { target } => {
                let (done, _) = progress(&self.data.ores, &self.save.completed, None, None);
                (done.min(*target), *target)
            }
        }
    }

    pub(super) fn profile_goals_section(&mut self, ui: &mut Ui) {
        let count = self.save.custom_goals.len();
        t::card().inner_margin(Margin::same(12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::CollapsingHeader::new(
                RichText::new(format!("🎯 Custom Goals & Challenges ({count})"))
                    .size(14.0)
                    .strong()
                    .color(t::text()),
            )
            .id_salt("profile-goals-collapse")
            .default_open(count > 0)
            .show(ui, |ui| {
            ui.add_space(6.0);

            // Quick goal builder
            ui.horizontal_wrapped(|ui| {
                t::segmented(
                    ui,
                    &mut self.goal_kind_idx,
                    &[
                        (0, "Complete Layer"),
                        (1, "Reach Globals"),
                        (2, "Tier in World"),
                        (3, "Total Blocks"),
                    ],
                );
            });
            ui.add_space(6.0);

            let world_list = worlds(&self.data);
            if self.goal_world.is_empty() && !world_list.is_empty() {
                self.goal_world = world_list[0].clone();
            }
            let layer_list: Vec<String> = layers(&self.data, &self.goal_world)
                .into_iter()
                .map(|(_, l)| l)
                .collect();
            if (self.goal_layer.is_empty() || !layer_list.contains(&self.goal_layer))
                && !layer_list.is_empty()
            {
                self.goal_layer = layer_list[0].clone();
            }
            let tier_list = tier_names(&self.data);
            if self.goal_tier.is_empty() && !tier_list.is_empty() {
                self.goal_tier = "Transcendent".into();
            }

            let small_combo = |ui: &mut Ui, id: &str, current: &mut String, opts: &[String], w: f32| {
                egui::ComboBox::from_id_salt(id)
                    .width(w)
                    .selected_text(current.as_str())
                    .show_ui(ui, |ui| {
                        for opt in opts {
                            ui.selectable_value(current, opt.clone(), opt);
                        }
                    });
            };

            ui.horizontal_wrapped(|ui| {
                match self.goal_kind_idx {
                    0 => {
                        small_combo(ui, "goal-world", &mut self.goal_world, &world_list, 130.0);
                        small_combo(ui, "goal-layer", &mut self.goal_layer, &layer_list, 160.0);
                        if t::primary_button(ui, "+ Add Goal").clicked()
                            && !self.goal_world.is_empty()
                            && !self.goal_layer.is_empty()
                        {
                            self.save.custom_goals.push(CustomGoal {
                                title: format!("Complete {} ({})", self.goal_layer, self.goal_world),
                                kind: GoalKind::CompleteLayer {
                                    world: self.goal_world.clone(),
                                    layer: self.goal_layer.clone(),
                                },
                            });
                            self.persist();
                        }
                    }
                    1 => {
                        ui.label(RichText::new("Target Globals:").size(12.5).color(t::muted()));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.goal_target_input)
                                .desired_width(70.0)
                                .hint_text("10"),
                        );
                        if t::primary_button(ui, "+ Add Goal").clicked() {
                            let target = self
                                .goal_target_input
                                .trim()
                                .parse::<usize>()
                                .unwrap_or(10)
                                .max(1);
                            self.save.custom_goals.push(CustomGoal {
                                title: format!("Reach {target} Globals"),
                                kind: GoalKind::ReachGlobals { target },
                            });
                            self.persist();
                        }
                    }
                    2 => {
                        small_combo(ui, "goal-tier-w", &mut self.goal_world, &world_list, 130.0);
                        small_combo(ui, "goal-tier-t", &mut self.goal_tier, &tier_list, 140.0);
                        if t::primary_button(ui, "+ Add Goal").clicked()
                            && !self.goal_world.is_empty()
                            && !self.goal_tier.is_empty()
                        {
                            self.save.custom_goals.push(CustomGoal {
                                title: format!("All {} in {}", self.goal_tier, self.goal_world),
                                kind: GoalKind::CompleteTierInWorld {
                                    world: self.goal_world.clone(),
                                    tier: self.goal_tier.clone(),
                                },
                            });
                            self.persist();
                        }
                    }
                    _ => {
                        ui.label(RichText::new("Target Blocks:").size(12.5).color(t::muted()));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.goal_target_input)
                                .desired_width(80.0)
                                .hint_text("200"),
                        );
                        if t::primary_button(ui, "+ Add Goal").clicked() {
                            let target = self
                                .goal_target_input
                                .trim()
                                .parse::<usize>()
                                .unwrap_or(200)
                                .max(1);
                            self.save.custom_goals.push(CustomGoal {
                                title: format!("Collect {target} Blocks"),
                                kind: GoalKind::ReachBlocks { target },
                            });
                            self.persist();
                        }
                    }
                }
            });

            if !self.save.custom_goals.is_empty() {
                ui.add_space(10.0);
                let mut remove_idx: Option<usize> = None;
                let goals_snap = self.save.custom_goals.clone();
                for (idx, g) in goals_snap.iter().enumerate() {
                    let (d, tt) = self.goal_progress(g);
                    let complete = tt > 0 && d >= tt;
                    let frac = ratio(d, tt);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(if complete {
                                format!("✔  {}", g.title)
                            } else {
                                g.title.clone()
                            })
                            .size(13.0)
                            .strong()
                            .color(if complete { t::gold() } else { t::text() }),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("✕").on_hover_text("Remove goal").clicked() {
                                remove_idx = Some(idx);
                            }
                            ui.label(
                                RichText::new(format!("{d} / {tt} ({:.0}%)", frac * 100.0))
                                    .size(12.0)
                                    .monospace()
                                    .color(if complete { t::gold() } else { t::muted() }),
                            );
                        });
                    });
                    t::progress_bar(ui, frac, if complete { t::gold() } else { t::accent() });
                    ui.add_space(6.0);
                }
                if let Some(i) = remove_idx {
                    self.save.custom_goals.remove(i);
                    self.persist();
                }
            }
            });
        });
    }

    // ------------------------------------------------------------------
    // Global Flex Card Modal (Export any drop as a Discord-ready PNG)
    // ------------------------------------------------------------------

    pub(super) fn flex_card_modal(&mut self, ctx: &egui::Context) {
        let Some((drop, tier)) = self.flex_card_drop.clone() else {
            return;
        };
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::new("flex-card-modal")).show(ctx, |ui| {
            ui.set_width(540.0_f32.min(ctx.screen_rect().width() - 40.0));
            let stripe_grad = t::tier_gradient(&tier);
            let accent = if tier.is_empty() {
                t::gold()
            } else {
                tier_color(&tier)
            };

            let card_resp = Frame::new()
                .fill(Color32::from_rgb(15, 17, 23))
                .stroke(Stroke::new(2.0_f32, accent.gamma_multiply(0.75)))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // Top banner bar
                    let (bar_rect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 6.0),
                        Sense::hover(),
                    );
                    if let Some((c1, c2)) = stripe_grad {
                        t::paint_gradient_bar(ui, bar_rect, c1, c2, false);
                    } else {
                        ui.painter()
                            .rect_filled(bar_rect, CornerRadius::same(3), accent);
                    }
                    ui.add_space(12.0);

                    ui.horizontal(|ui| {
                        t::ore_icon_force(ui, &self.icons, &drop.ore_name, 76.0);
                        ui.add_space(14.0);
                        ui.vertical(|ui| {
                            let is_glob = is_global_drop(&tier, drop.variant);
                            if is_glob {
                                ui.label(
                                    RichText::new("🌍  REX GLOBAL DROP")
                                        .size(11.0)
                                        .strong()
                                        .color(t::gold()),
                                );
                            }
                            let title = drop.display_name();
                            if let Some((c1, c2)) = stripe_grad {
                                ui.label(t::gradient_layout_job(
                                    &title,
                                    FontId::proportional(24.0),
                                    c1,
                                    c2,
                                ));
                            } else {
                                ui.label(
                                    RichText::new(title)
                                        .size(24.0)
                                        .strong()
                                        .color(Color32::from_rgb(242, 245, 250)),
                                );
                            }
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                if !tier.is_empty() {
                                    t::tier_badge(ui, &tier, tier_color(&tier));
                                }
                                if drop.variant != discord::Variant::Normal {
                                    t::variant_badge(ui, drop.variant);
                                }
                                ui.label(
                                    RichText::new(display_world(&drop.world))
                                        .size(13.0)
                                        .color(Color32::from_rgb(175, 182, 196)),
                                );
                            });
                        });
                    });

                    ui.add_space(14.0);
                    ui.separator();
                    ui.add_space(10.0);

                    let pick = extract_pickaxe(&drop.loadout).unwrap_or_else(|| "—".into());
                    let bm_str = drop
                        .blocks_mined
                        .map(format_u64_grouped)
                        .unwrap_or_else(|| "—".into());
                    egui::Grid::new("flex-card-grid")
                        .num_columns(3)
                        .spacing([28.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("RARITY").size(10.5).strong().color(t::muted()));
                            ui.label(
                                RichText::new("BLOCKS MINED")
                                    .size(10.5)
                                    .strong()
                                    .color(t::muted()),
                            );
                            ui.label(RichText::new("PICKAXE").size(10.5).strong().color(t::muted()));
                            ui.end_row();

                            ui.label(
                                RichText::new(&drop.rarity_text)
                                    .size(16.0)
                                    .monospace()
                                    .strong()
                                    .color(t::gold()),
                            );
                            ui.label(
                                RichText::new(bm_str)
                                    .size(15.0)
                                    .monospace()
                                    .color(Color32::from_rgb(235, 238, 245)),
                            );
                            ui.label(
                                RichText::new(pick)
                                    .size(14.0)
                                    .strong()
                                    .color(t::accent()),
                            );
                            ui.end_row();
                        });

                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        let pname = if self.save.profile_name.trim().is_empty() {
                            "Explorer"
                        } else {
                            self.save.profile_name.trim()
                        };
                        ui.label(
                            RichText::new(format!("Pulled by {pname}"))
                                .size(11.5)
                                .color(t::muted()),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let ts = if drop.timestamp.is_empty() {
                                "REx Companion".to_owned()
                            } else {
                                format!(
                                    "{} · REx Companion",
                                    format_obtained_timestamp(&drop.timestamp)
                                )
                            };
                            ui.label(RichText::new(ts).size(11.0).color(t::faint()));
                        });
                    });
                });

            self.share_card_rect = Some(card_resp.response.rect);

            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                if t::primary_button(ui, "📋 Copy Image").clicked() {
                    self.share_pending_action = Some(ShareAction::CopyImage);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                        egui::UserData::default(),
                    ));
                }
                if ui.button("💾 Save PNG").clicked() {
                    self.share_pending_action = Some(ShareAction::SavePng);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                        egui::UserData::default(),
                    ));
                }
                if !self.share_feedback.is_empty() {
                    ui.label(
                        RichText::new(&self.share_feedback)
                            .size(12.0)
                            .color(t::accent()),
                    );
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            });
        });
        if close || modal.should_close() {
            self.flex_card_drop = None;
        }
    }

    // ------------------------------------------------------------------
    // 1v1 Online Quiz Race Duel
    // ------------------------------------------------------------------

    pub(super) fn join_duel_room_by_code(&mut self, ctx: &egui::Context, code: String) {
        if !self.cloud_logged_in() {
            self.duel_feedback = "✕ Sign in under Social & Cloud to play 1v1 Duels!".into();
            return;
        }
        let clean = code.trim().to_uppercase();
        if clean.is_empty() {
            return;
        }
        self.page = Page::Games;
        self.minigame = MiniGame::Duel;
        self.duel_join_code = clean.clone();
        self.duel_room = None;
        self.duel_joining = true;
        self.duel_feedback = format!("Joining duel {clean}…");
        cloud::spawn_join_duel_room(
            self.cloud_session(),
            clean,
            self.cloud_tx.clone(),
            ctx.clone(),
        );
    }

    pub(super) fn quiz_duel_game(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !self.cloud_logged_in() {
            t::card().inner_margin(Margin::same(18)).show(ui, |ui| {
                ui.set_width((ui.available_width() - 28.0).max(260.0));
                ui.label(
                    RichText::new(
                        "Sign in under Social & Cloud to challenge friends to a 1v1 Online Quiz Race!",
                    )
                    .color(t::muted()),
                );
                ui.add_space(8.0);
                if t::primary_button(ui, "Go to Social & Cloud").clicked() {
                    self.page = Page::Social;
                }
            });
            return;
        }

        // Poll active duel every 1.2s with max 1 request in flight
        if let Some(ref room) = self.duel_room {
            if ctx.input(|i| i.focused) {
                ctx.request_repaint_after(Duration::from_millis(200));
                if !self.duel_poll_inflight && Instant::now() >= self.duel_next_poll {
                    self.duel_next_poll = Instant::now() + Duration::from_millis(1200);
                    self.duel_poll_inflight = true;
                    cloud::spawn_fetch_duel_room(
                        self.cloud_session(),
                        room.code.clone(),
                        self.cloud_tx.clone(),
                        ctx.clone(),
                    );
                }
            }
        }

        let max_w = (ui.available_width() - 8.0).max(320.0);
        let Some(mut room) = self.duel_room.clone() else {
            t::card().inner_margin(Margin::same(18)).show(ui, |ui| {
                ui.set_width((max_w - 38.0).max(240.0));
                ui.label(
                    RichText::new("⚔️ 1v1 Quiz Race Duel")
                        .size(18.0)
                        .strong()
                        .color(t::text()),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Race a friend through 10 identical REx questions simultaneously! Highest score wins (fastest time breaks ties).",
                    )
                    .color(t::muted()),
                );
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Quiz Mode:").size(12.5).color(t::muted()));
                    t::segmented(
                        ui,
                        &mut self.duel_quiz_kind,
                        &[
                            (DuelQuizKind::WorldLayer, "World / Layer"),
                            (DuelQuizKind::Zoomed, "Zoomed Quiz"),
                            (DuelQuizKind::Guesser, "Rarity Guesser"),
                        ],
                    );
                });
                ui.add_space(12.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add_enabled_ui(!self.duel_joining, |ui| {
                        t::toggle_chip(ui, &mut self.duel_cfg_public, "🌐 Public Duel");
                        ui.add_space(6.0);
                        if t::primary_button(
                            ui,
                            if self.duel_joining {
                                "Connecting…"
                            } else {
                                "➕  Create 1v1 Duel"
                            },
                        )
                        .clicked()
                        {
                            let code = random_duel_code();
                            let uname = if self.save.cloud_username.is_empty() {
                                "Explorer".to_owned()
                            } else {
                                self.save.cloud_username.clone()
                            };
                            let new_room = DuelRoom {
                                code: code.clone(),
                                host_id: self.save.cloud_user_id.clone(),
                                status: "lobby".into(),
                                state_json: DuelRoomState {
                                    rev: 1,
                                    quiz_kind: self.duel_quiz_kind.as_str().into(),
                                    players: vec![DuelPlayer {
                                        user_id: self.save.cloud_user_id.clone(),
                                        username: uname.clone(),
                                        score: 0,
                                        progress: 0,
                                        finished: false,
                                        finish_ms: 0,
                                    }],
                                    questions: Vec::new(),
                                    started_at_ms: 0,
                                    last_event: format!(
                                        "@{uname} created a {} duel ({code})",
                                        self.duel_quiz_kind.label()
                                    ),
                                    winner: String::new(),
                                    is_public: self.duel_cfg_public,
                                },
                            };
                            self.duel_joining = true;
                            self.duel_feedback = format!("Creating duel {code}…");
                            cloud::spawn_create_duel_room(
                                self.cloud_session(),
                                new_room,
                                self.cloud_tx.clone(),
                                ctx.clone(),
                            );
                        }
                        ui.add_space(12.0);
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.duel_join_code)
                                .desired_width(120.0)
                                .hint_text("DUEL CODE"),
                        );
                        let enter =
                            resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if (ui.button("Join Duel").clicked() || enter)
                            && !self.duel_join_code.trim().is_empty()
                        {
                            let clean = self.duel_join_code.trim().to_uppercase();
                            self.duel_join_code = clean.clone();
                            self.duel_joining = true;
                            self.duel_feedback = format!("Joining duel {clean}…");
                            cloud::spawn_join_duel_room(
                                self.cloud_session(),
                                clean,
                                self.cloud_tx.clone(),
                                ctx.clone(),
                            );
                        }
                    });
                });
                if !self.duel_feedback.is_empty() {
                    ui.add_space(6.0);
                    let c = if self.duel_feedback.starts_with('✕') {
                        t::danger()
                    } else {
                        t::muted()
                    };
                    ui.label(RichText::new(&self.duel_feedback).size(12.0).color(c));
                }
            });

            if ctx.input(|i| i.focused) && Instant::now() >= self.duel_public_next_poll {
                self.duel_public_next_poll = Instant::now() + Duration::from_secs(5);
                cloud::spawn_fetch_public_duel_rooms(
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
                            "🌐 Public Duels ({})",
                            self.duel_public_rooms.len()
                        ))
                        .size(14.0)
                        .strong()
                        .color(t::text()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("↻ Refresh").clicked() {
                            self.duel_public_next_poll = Instant::now() + Duration::from_secs(5);
                            cloud::spawn_fetch_public_duel_rooms(
                                self.cloud_session(),
                                self.cloud_tx.clone(),
                                ctx.clone(),
                            );
                        }
                    });
                });
                ui.add_space(6.0);
                if self.duel_public_rooms.is_empty() {
                    ui.label(
                        RichText::new("No public duels open right now — create one with 🌐 Public Duel!")
                            .size(12.0)
                            .color(t::faint()),
                    );
                } else {
                    let mut join_pub: Option<String> = None;
                    for pr in &self.duel_public_rooms {
                        let host_name = pr
                            .state_json
                            .players
                            .first()
                            .map(|p| p.username.as_str())
                            .unwrap_or("Host");
                        let qk = DuelQuizKind::from_code(&pr.state_json.quiz_kind).label();
                        Frame::new()
                            .fill(t::raised())
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("⚔️ @{}", host_name))
                                            .size(13.0)
                                            .strong()
                                            .color(t::text()),
                                    );
                                    ui.label(
                                        RichText::new(format!("· {qk} · 1/2"))
                                            .size(11.5)
                                            .color(t::muted()),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui
                                            .add_enabled(
                                                !self.duel_joining,
                                                egui::Button::new(
                                                    RichText::new("Join")
                                                        .strong()
                                                        .color(Color32::from_rgb(16, 18, 22)),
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
                        self.duel_joining = true;
                        self.duel_feedback = format!("Joining public duel {code}…");
                        cloud::spawn_join_duel_room(
                            self.cloud_session(),
                            code,
                            self.cloud_tx.clone(),
                            ctx.clone(),
                        );
                    }
                }
            });
            return;
        };

        let is_host = room.host_id == self.save.cloud_user_id;
        let my_id = self.save.cloud_user_id.clone();

        ScrollArea::vertical()
            .id_salt("duel-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(max_w);
                t::card().inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width((max_w - 34.0).max(240.0));
                    let mut leave_clicked = false;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!("⚔️ Duel  {}", room.code))
                                .size(17.0)
                                .strong()
                                .color(t::accent()),
                        );
                        if ui.small_button("📋 Copy Code").clicked() {
                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                let _ = cb.set_text(room.code.clone());
                                self.duel_feedback = format!("📋 Code {} copied!", room.code);
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if t::danger_button(ui, "Leave Duel").clicked() {
                                leave_clicked = true;
                            }
                        });
                    });
                    if leave_clicked {
                        let code = room.code.clone();
                        self.duel_room = None;
                        self.duel_joining = false;
                        self.duel_poll_inflight = false;
                        self.duel_feedback.clear();
                        cloud::spawn_leave_duel_room(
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

                    // Players progress bar
                    let total_q = room.state_json.questions.len().max(10);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
                        for pl in &room.state_json.players {
                            Frame::new()
                                .fill(t::raised())
                                .stroke(Stroke::new(1.0_f32, t::border()))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(format!("@{}", pl.username))
                                                .size(13.5)
                                                .strong()
                                                .color(t::text()),
                                        );
                                        let status = if pl.finished {
                                            format!(
                                                "✔ {}/{} · {:.1}s",
                                                pl.score,
                                                total_q,
                                                pl.finish_ms as f64 / 1000.0
                                            )
                                        } else {
                                            format!(
                                                "Score {} · Q {}/{}",
                                                pl.score, pl.progress, total_q
                                            )
                                        };
                                        ui.label(
                                            RichText::new(status)
                                                .size(11.5)
                                                .monospace()
                                                .color(t::accent()),
                                        );
                                    });
                                });
                        }
                    });
                    ui.add_space(12.0);

                    if room.status == "lobby" {
                        let accepted: Vec<_> = self
                            .cloud_friends
                            .iter()
                            .filter(|f| f.status == "accepted")
                            .cloned()
                            .collect();
                        if !accepted.is_empty() {
                            ui.label(
                                RichText::new("Challenge a friend (sends clickable invite in Chat):")
                                    .size(12.0)
                                    .color(t::muted()),
                            );
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for f in &accepted {
                                    if ui
                                        .small_button(format!("⚔️ Invite @{}", f.profile.username))
                                        .clicked()
                                    {
                                        let msg = format!(
                                            "⚔️ Quiz Duel Invite! Join duel: {}",
                                            room.code
                                        );
                                        cloud::spawn_send_message(
                                            self.cloud_session(),
                                            Some(f.profile.id.clone()),
                                            msg,
                                            self.cloud_tx.clone(),
                                            ctx.clone(),
                                        );
                                        self.duel_feedback = format!(
                                            "📩 Duel invite sent to @{}!",
                                            f.profile.username
                                        );
                                    }
                                }
                            });
                            ui.add_space(10.0);
                        }
                        if is_host {
                            if t::primary_button(ui, "▶  Start 10-Question Race").clicked() {
                                let kind = match room.state_json.quiz_kind.as_str() {
                                    "zoomed" => DuelQuizKind::Zoomed,
                                    "guesser" => DuelQuizKind::Guesser,
                                    _ => DuelQuizKind::WorldLayer,
                                };
                                let qs = generate_duel_questions(&self.data, kind);
                                for p in &mut room.state_json.players {
                                    p.score = 0;
                                    p.progress = 0;
                                    p.finished = false;
                                    p.finish_ms = 0;
                                }
                                room.status = "playing".into();
                                room.state_json.rev = room.state_json.rev.saturating_add(1);
                                room.state_json.questions = qs;
                                room.state_json.started_at_ms = now_epoch_ms();
                                room.state_json.winner.clear();
                                room.state_json.last_event = "Race started! Go!".into();
                                self.duel_started_local = Instant::now();
                                self.duel_room = Some(room.clone());
                                cloud::spawn_update_duel_room(
                                    self.cloud_session(),
                                    room,
                                    self.cloud_tx.clone(),
                                    ctx.clone(),
                                );
                            }
                        } else {
                            ui.label(
                                RichText::new("Waiting for the host to start the race…")
                                    .color(t::muted()),
                            );
                        }
                    } else if room.status == "playing" {
                        let my_idx = room
                            .state_json
                            .players
                            .iter()
                            .position(|p| p.user_id == my_id);
                        if let Some(pidx) = my_idx {
                            let prog = room.state_json.players[pidx].progress;
                            if room.state_json.players[pidx].finished
                                || prog >= room.state_json.questions.len()
                            {
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new("✔ You finished! Waiting for your opponent…")
                                            .size(15.0)
                                            .strong()
                                            .color(t::success()),
                                    );
                                });
                            } else {
                                let q = room.state_json.questions[prog].clone();
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "Question {} / {}",
                                            prog + 1,
                                            room.state_json.questions.len()
                                        ))
                                        .size(12.0)
                                        .color(t::muted()),
                                    );
                                    ui.add_space(6.0);
                                    if room.state_json.quiz_kind == "zoomed" {
                                        let (rect, _) = ui.allocate_exact_size(
                                            Vec2::splat(112.0),
                                            Sense::hover(),
                                        );
                                        if let Some(tex) = self.icons.get(&q.ore_name) {
                                            let uv = Rect::from_min_max(
                                                egui::pos2(q.zoom_uv[0], q.zoom_uv[1]),
                                                egui::pos2(
                                                    (q.zoom_uv[0] + 0.34).min(1.0),
                                                    (q.zoom_uv[1] + 0.34).min(1.0),
                                                ),
                                            );
                                            ui.painter().image(
                                                tex.id(),
                                                rect,
                                                uv,
                                                Color32::WHITE,
                                            );
                                        } else {
                                            t::ore_icon_force(ui, &self.icons, &q.ore_name, 112.0);
                                        }
                                    } else {
                                        t::ore_icon_force(ui, &self.icons, &q.ore_name, 88.0);
                                    }
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(&q.prompt)
                                            .size(16.0)
                                            .strong()
                                            .color(t::text()),
                                    );
                                });
                                ui.add_space(12.0);
                                let mut picked: Option<usize> = None;
                                let (cols, col_w) = pages::grid(ui.available_width(), 200.0, 8.0);
                                for chunk in q.choices.iter().enumerate().collect::<Vec<_>>().chunks(cols) {
                                    ui.horizontal(|ui| {
                                        for &(ci, choice) in chunk {
                                            if ui
                                                .add_sized(
                                                    egui::vec2(col_w - 4.0, 38.0),
                                                    egui::Button::new(
                                                        RichText::new(choice).size(13.5),
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                picked = Some(ci);
                                            }
                                        }
                                    });
                                    ui.add_space(6.0);
                                }
                                if let Some(ci) = picked {
                                    if ci == q.correct_idx {
                                        room.state_json.players[pidx].score += 1;
                                    }
                                    room.state_json.players[pidx].progress += 1;
                                    if room.state_json.players[pidx].progress
                                        >= room.state_json.questions.len()
                                    {
                                        room.state_json.players[pidx].finished = true;
                                        room.state_json.players[pidx].finish_ms =
                                            self.duel_started_local.elapsed().as_millis() as u64;
                                    }
                                    // Check if all players finished
                                    if room.state_json.players.iter().all(|p| p.finished) {
                                        room.status = "finished".into();
                                        let best = room.state_json.players.iter().max_by(|a, b| {
                                            a.score
                                                .cmp(&b.score)
                                                .then_with(|| b.finish_ms.cmp(&a.finish_ms))
                                        });
                                        room.state_json.winner = best
                                            .map(|p| p.username.clone())
                                            .unwrap_or_else(|| "Draw".into());
                                        room.state_json.last_event =
                                            format!("🏆 @{} won the Quiz Race!", room.state_json.winner);
                                    }
                                    room.state_json.rev = room.state_json.rev.saturating_add(1);
                                    self.duel_room = Some(room.clone());
                                    cloud::spawn_update_duel_room(
                                        self.cloud_session(),
                                        room,
                                        self.cloud_tx.clone(),
                                        ctx.clone(),
                                    );
                                }
                            }
                        }
                    } else {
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
                                room.state_json.last_event = "Returned to duel lobby.".into();
                                self.duel_room = Some(room.clone());
                                cloud::spawn_update_duel_room(
                                    self.cloud_session(),
                                    room,
                                    self.cloud_tx.clone(),
                                    ctx.clone(),
                                );
                            }
                        });
                    }

                    if !self.duel_feedback.is_empty() {
                        ui.add_space(6.0);
                        let c = if self.duel_feedback.starts_with('✕') {
                            t::danger()
                        } else if self.duel_feedback.starts_with("📋")
                            || self.duel_feedback.starts_with("📩")
                        {
                            t::success()
                        } else {
                            t::muted()
                        };
                        ui.label(RichText::new(&self.duel_feedback).size(12.0).color(c));
                    }
                });
            });
    }
}
