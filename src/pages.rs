//! Interface : navigation et pages.

use super::icons::IconJob;
use super::theme::{self as t, Row};
use super::*;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Rect, Response,
    RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

const PAGES: [(Page, &str); 9] = [
    (Page::Home, "Home"),
    (Page::Encyclopedia, "Encyclopedia"),
    (Page::Completionist, "Collection"),
    (Page::Tracker, "Tracker"),
    (Page::Social, "Social"),
    (Page::Profile, "Profile & Badges"),
    (Page::Games, "Minigames"),
    (Page::Customization, "Customization"),
    (Page::Settings, "Settings"),
];

#[derive(Default)]
struct DetailActions {
    apply_wiki_url: bool,
    apply_custom_image: bool,
}

fn nav_item(ui: &mut Ui, selected: bool, label: &str) -> Response {
    nav_item_badge(ui, selected, label, false)
}

fn nav_item_badge(ui: &mut Ui, selected: bool, label: &str, unread_badge: bool) -> Response {
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 34.0), Sense::click());
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, CornerRadius::same(7), t::raised());
        p.rect_filled(
            Rect::from_min_size(
                rect.left_top() + egui::vec2(0.0, 9.0),
                egui::vec2(3.0, 16.0),
            ),
            CornerRadius::same(2),
            t::accent(),
        );
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(7), t::card_bg());
    }
    p.text(
        rect.left_center() + egui::vec2(14.0, 0.0),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.0),
        if selected { t::text() } else { t::muted() },
    );
    if unread_badge {
        let badge_pos = egui::pos2(rect.right() - 18.0, rect.center().y);
        p.circle_filled(badge_pos, 9.5, t::danger().gamma_multiply(0.22));
        p.text(
            badge_pos,
            Align2::CENTER_CENTER,
            "🔔",
            FontId::proportional(11.5),
            t::danger(),
        );
        p.circle_filled(
            egui::pos2(rect.right() - 9.0, rect.center().y - 7.0),
            3.5,
            t::danger(),
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn filter_combo(ui: &mut Ui, id: &str, prefix: &str, value: &mut String, options: &[String]) {
    let fmt = |v: &str| -> String {
        if prefix == "World" && v != "All" {
            display_world(v)
        } else {
            v.to_owned()
        }
    };
    egui::ComboBox::from_id_salt(id)
        .selected_text(format!("{prefix} · {}", fmt(value)))
        .width(if prefix == "World" { 195.0 } else { 170.0 })
        .show_ui(ui, |ui| {
            ui.selectable_value(value, "All".into(), "All");
            for option in options {
                ui.selectable_value(value, option.clone(), fmt(option));
            }
        });
}

fn search_field(ui: &mut Ui, value: &mut String, hint: &str) -> Response {
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(250.0)
            .margin(Margin::symmetric(10, 6)),
    )
}

/// Libellés affichés pour les valeurs de tri sauvegardées.
fn sort_label(value: &str) -> &'static str {
    match value {
        "Rarity ↑" => "Common first",
        "A → Z" => "Alphabetical",
        _ => "Rarest first",
    }
}

fn note_label(ui: &mut Ui, note: &str) {
    if note.is_empty() {
        return;
    }
    let color = if note.starts_with("Correct") {
        t::success()
    } else if note.starts_with("Wrong") {
        t::danger()
    } else if note.contains("Rare drop") {
        t::gold()
    } else {
        t::muted()
    };
    ui.label(RichText::new(note).color(color));
}

/// Nombre de colonnes et largeur d'une colonne pour une grille.
pub(super) fn grid(avail: f32, min_col: f32, gap: f32) -> (usize, f32) {
    let cols = (((avail + gap) / (min_col + gap)).floor() as usize).max(1);
    (cols, (avail - gap * (cols as f32 - 1.0)) / cols as f32)
}

fn paint_check(ui: &Ui, rect: Rect, checked: bool) {
    let c = egui::pos2(rect.right() - 20.0, rect.center().y);
    let p = ui.painter();
    if checked {
        p.circle_filled(c, 9.0, t::success());
        p.text(
            c,
            Align2::CENTER_CENTER,
            "✔",
            FontId::proportional(11.0),
            Color32::from_rgb(14, 20, 16),
        );
    } else {
        p.circle_stroke(c, 8.5, Stroke::new(1.5f32, t::faint()));
    }
}

impl App {
    pub(super) fn icon_job(&self, name: &str) -> IconJob {
        IconJob {
            name: name.to_owned(),
            wiki_page: self.save.wiki_pages.get(name).cloned(),
            image_url: self.save.custom_images.get(name).cloned(),
        }
    }

    pub(super) fn icon_jobs(data: &GameData, save: &Save) -> Vec<IconJob> {
        let mut seen = HashSet::new();
        data.ores
            .iter()
            .filter(|o| seen.insert(o.name.clone()))
            .map(|o| IconJob {
                name: o.name.clone(),
                wiki_page: save.wiki_pages.get(&o.name).cloned(),
                image_url: save.custom_images.get(&o.name).cloned(),
            })
            .collect()
    }

    pub(super) fn ui(&mut self, ctx: &egui::Context) {
        self.icons.poll(ctx);
        egui::SidePanel::left("nav")
            .exact_width(212.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(t::sidebar())
                    .inner_margin(Margin::symmetric(14, 20)),
            )
            .show(ctx, |ui| {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    if let Some(logo) = &self.logo_texture {
                        ui.add(egui::Image::new(logo).fit_to_exact_size(Vec2::splat(30.0)));
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(
                            RichText::new("REx Companion")
                                .size(15.5)
                                .strong()
                                .color(t::text()),
                        );
                        ui.label(
                            RichText::new(format!("v{}", updater::CURRENT_VERSION))
                                .size(11.5)
                                .color(t::muted()),
                        );
                    });
                });
                ui.add_space(22.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                for (page, label) in PAGES {
                    let unread = page == Page::Social && self.cloud_unread_chat;
                    if nav_item_badge(ui, self.page == page, label, unread).clicked() {
                        self.page = page;
                        self.note.clear();
                    }
                }
                if self.is_admin() {
                    ui.add_space(6.0);
                    if nav_item(ui, self.page == Page::Admin, "🛡 Admin").clicked() {
                        self.page = Page::Admin;
                        self.note.clear();
                    }
                } else if self.page == Page::Admin {
                    self.page = Page::Home;
                }
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let (loaded, failed, total) =
                        (self.icons.loaded(), self.icons.failed(), self.icons.total());
                    let icon_text = if loaded + failed < total {
                        format!("Icons: {loaded} / {total}…")
                    } else {
                        format!("{loaded} wiki icons")
                    };
                    ui.label(RichText::new(icon_text).size(11.5).color(t::faint()));
                    ui.label(
                        RichText::new(format!(
                            "{} ores · {} worlds",
                            self.data.ores.len(),
                            worlds(&self.data).len()
                        ))
                        .size(11.5)
                        .color(t::faint()),
                    );
                    ui.add_space(6.0);
                    let display_name = if self.save.profile_name.trim().is_empty() {
                        "Explorer"
                    } else {
                        self.save.profile_name.trim()
                    };
                    let sidebar_handle = if !self.save.cloud_username.trim().is_empty() {
                        format!("@{}", self.save.cloud_username.trim().trim_start_matches('@'))
                    } else {
                        format!("@{}", display_name.trim_start_matches('@'))
                    };
                    let avatar_tex =
                        if let Some(ore_name) = self.save.profile_avatar.strip_prefix("ore:") {
                            self.icons.get(ore_name)
                        } else {
                            self.avatar_texture.as_ref()
                        };
                    let resp = Frame::new()
                        .fill(t::card_bg())
                        .stroke(Stroke::new(1.0f32, t::border()))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (av_rect, _) =
                                    ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                                badges::paint_avatar(
                                    ui,
                                    av_rect,
                                    avatar_tex,
                                    display_name,
                                    t::accent(),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&sidebar_handle)
                                            .size(13.0)
                                            .strong()
                                            .color(t::text()),
                                    )
                                    .truncate(),
                                );
                            });
                        })
                        .response
                        .interact(Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if resp.clicked() {
                        self.page = Page::Profile;
                        self.note.clear();
                    }
                });
            });
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(t::bg())
                    .inner_margin(Margin::symmetric(24, 20)),
            )
            .show(ctx, |ui| match self.page {
                Page::Home => self.home(ui),
                Page::Encyclopedia => self.encyclopedia(ui),
                Page::Completionist => self.completionist(ui),
                Page::Tracker => self.tracker(ui),
                Page::Social => self.social(ui),
                Page::Profile => self.profile(ui),
                Page::Games => self.games(ui),
                Page::Customization => self.customization(ui),
                Page::Settings => self.settings(ui),
                Page::Admin => self.admin_panel(ui),
            });
        self.modals(ctx);
        self.friend_compare_modal(ctx);
        self.friend_profile_modal(ctx);
    }

    fn modals(&mut self, ctx: &egui::Context) {
        let confirm = |ctx: &egui::Context, id: &str, title: &str, body: &str| -> (bool, bool) {
            let mut accepted = false;
            let mut cancelled = false;
            let modal = egui::Modal::new(egui::Id::new(id))
                .frame(t::card().inner_margin(Margin::same(22)))
                .show(ctx, |ui| {
                    ui.set_width(360.0);
                    ui.label(RichText::new(title).size(16.0).strong().color(t::text()));
                    ui.add_space(4.0);
                    ui.label(RichText::new(body).color(t::muted()));
                    ui.add_space(16.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if t::danger_button(ui, "Reset").clicked() {
                            accepted = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancelled = true;
                        }
                    });
                });
            (accepted, cancelled || modal.should_close())
        };
        if self.confirm_records {
            let (ok, close) = confirm(
                ctx,
                "confirm-records",
                "Reset records?",
                "All mini-game records will be cleared.",
            );
            if ok {
                self.save.records.clear();
                self.persist();
            }
            if ok || close {
                self.confirm_records = false;
            }
        }
        if self.erase_all_step == 1 {
            let mut next_step = false;
            let mut cancel = false;
            let modal = egui::Modal::new(egui::Id::new("erase-all-warn-1"))
                .frame(
                    t::card()
                        .stroke(Stroke::new(1.5_f32, t::danger()))
                        .inner_margin(Margin::same(22)),
                )
                .show(ctx, |ui| {
                    ui.set_width(400.0);
                    ui.label(
                        RichText::new("⚠ Warning 1 / 2 — Erase All Data")
                            .size(16.5)
                            .strong()
                            .color(t::danger()),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(
                            "This will permanently wipe your entire Collection progress, Ionized/Spectral variants, wishlist, Discord Tracker drops & settings, profile customization, and minigame records.",
                        )
                        .color(t::text()),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Tip: Use Backup & Restore in Settings if you want to keep a copy first.")
                            .size(12.0)
                            .color(t::muted()),
                    );
                    ui.add_space(16.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if t::danger_button(ui, "Continue (1/2)").clicked() {
                            next_step = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel = true;
                        }
                    });
                });
            if next_step {
                self.erase_all_step = 2;
            } else if cancel || modal.should_close() {
                self.erase_all_step = 0;
            }
        } else if self.erase_all_step == 2 {
            let mut do_erase = false;
            let mut cancel = false;
            let modal = egui::Modal::new(egui::Id::new("erase-all-warn-2"))
                .frame(
                    t::card()
                        .stroke(Stroke::new(2.0_f32, t::danger()))
                        .inner_margin(Margin::same(22)),
                )
                .show(ctx, |ui| {
                    ui.set_width(400.0);
                    ui.label(
                        RichText::new("⚠ Warning 2 / 2 — Final Confirmation")
                            .size(16.5)
                            .strong()
                            .color(t::danger()),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(
                            "Are you 100% sure? This action CANNOT be undone. All your saved data will be permanently erased.",
                        )
                        .strong()
                        .color(t::text()),
                    );
                    ui.add_space(16.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if t::danger_button(ui, "ERASE EVERYTHING").clicked() {
                            do_erase = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel = true;
                        }
                    });
                });
            if do_erase {
                self.erase_all_data(ctx);
            } else if cancel || modal.should_close() {
                self.erase_all_step = 0;
            }
        }
        if self.share_card_open {
            let ptheme = badges::profile_theme(&self.save.profile_theme);
            let world_list = worlds(&self.data);
            let (done, total) = progress(&self.data.ores, &self.save.completed, None, None);
            let earned_worlds: Vec<String> = world_list
                .iter()
                .filter(|w| {
                    let (d, tt) = progress(&self.data.ores, &self.save.completed, Some(w), None);
                    tt > 0 && d == tt
                })
                .cloned()
                .collect();
            let earned_layers: Vec<(String, String)> = layers(&self.data, "All")
                .into_iter()
                .filter(|(w, l)| {
                    let (d, tt) =
                        progress(&self.data.ores, &self.save.completed, Some(w), Some(l));
                    tt > 0 && d == tt
                })
                .collect();
            let display_name = if self.save.profile_name.trim().is_empty() {
                "Explorer"
            } else {
                self.save.profile_name.trim()
            }
            .to_owned();
            let avatar_tex = if let Some(ore_name) = self.save.profile_avatar.strip_prefix("ore:") {
                self.icons.get(ore_name).cloned()
            } else {
                self.avatar_texture.clone()
            };
            let title_info = badges::player_title(
                earned_worlds.len(),
                world_list.len(),
                earned_layers.len(),
            );
            let rank = title_info.name;
            let cloud_handle = if !self.save.cloud_username.trim().is_empty() {
                format!("@{}", self.save.cloud_username.trim().trim_start_matches('@'))
            } else {
                format!("@{}", display_name.trim_start_matches('@'))
            };
            let show_separate_handle = !self.save.cloud_username.trim().is_empty()
                && !display_name
                    .trim_start_matches('@')
                    .eq_ignore_ascii_case(self.save.cloud_username.trim().trim_start_matches('@'));
            let (r_today, r_week, r_month, r_year) = self.rarest_drop_periods();
            let fmt_drop = |d: Option<&discord::DiscordDrop>| -> String {
                match d {
                    Some(drop) => format!("{} ({})", drop.display_name(), drop.rarity_text),
                    None => "—".into(),
                }
            };
            let s_today = fmt_drop(r_today);
            let s_week = fmt_drop(r_week);
            let s_month = fmt_drop(r_month);
            let s_year = fmt_drop(r_year);

            let card_w = 640.0_f32;
            let inner_w = card_w - 36.0;
            let section_inner_w = inner_w - 22.0;

            let mut close_modal = false;
            let modal = egui::Modal::new(egui::Id::new("share-profile-card"))
                .frame(t::card().inner_margin(Margin::same(20)))
                .show(ctx, |ui| {
                    ui.set_min_width(card_w);
                    ui.set_max_width(card_w);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Shareable Profile Card")
                                .size(17.0)
                                .strong()
                                .color(t::text()),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Close").clicked() {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(10.0);

                    // Exportable card (this exact Frame is captured to PNG / clipboard)
                    let card_resp = Frame::new()
                        .fill(ptheme.card_tint)
                        .stroke(Stroke::new(1.5_f32, ptheme.border))
                        .corner_radius(CornerRadius::same(14))
                        .show(ui, |ui| {
                            ui.set_min_width(card_w);
                            ui.set_max_width(card_w);
                            let (brect, _) =
                                ui.allocate_exact_size(egui::vec2(card_w, 64.0), Sense::hover());
                            badges::paint_profile_banner(ui, brect, 14, ptheme);

                            Frame::new()
                                .inner_margin(Margin::symmetric(18, 14))
                                .show(ui, |ui| {
                                    ui.set_min_width(inner_w);
                                    ui.set_max_width(inner_w);
                                    ui.horizontal(|ui| {
                                        let (av_rect, _) = ui.allocate_exact_size(
                                            Vec2::splat(68.0),
                                            Sense::hover(),
                                        );
                                        badges::paint_avatar(
                                            ui,
                                            av_rect,
                                            avatar_tex.as_ref(),
                                            &display_name,
                                            ptheme.accent,
                                        );
                                        ui.add_space(12.0);
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                let heading = if show_separate_handle {
                                                    display_name.clone()
                                                } else {
                                                    cloud_handle.clone()
                                                };
                                                ui.label(
                                                    RichText::new(&heading)
                                                        .size(20.0)
                                                        .strong()
                                                        .color(Color32::from_rgb(238, 240, 245)),
                                                );
                                                if show_separate_handle {
                                                    ui.label(
                                                        RichText::new(&cloud_handle)
                                                            .size(13.0)
                                                            .color(Color32::from_rgb(156, 166, 184)),
                                                    );
                                                }
                                                let pill_resp = Frame::new()
                                                    .fill(ptheme.accent.gamma_multiply(0.20))
                                                    .corner_radius(CornerRadius::same(255))
                                                    .inner_margin(Margin::symmetric(8, 2))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(rank)
                                                                .size(11.0)
                                                                .strong()
                                                                .color(ptheme.accent),
                                                        );
                                                    })
                                                    .response;
                                                pill_resp.on_hover_text(format!(
                                                    "{} — {}\n{}",
                                                    title_info.name,
                                                    title_info.description,
                                                    title_info.requirement
                                                ));
                                            });
                                            ui.label(
                                                RichText::new(title_info.description)
                                                    .size(11.0)
                                                    .italics()
                                                    .color(Color32::from_rgb(156, 166, 184)),
                                            );
                                            let pct = (ratio(done, total) * 100.0).round() as usize;
                                            ui.label(
                                                RichText::new(format!(
                                                    "{done}/{total} blocks ({pct}%) · {} world(s) · {} layer(s)",
                                                    earned_worlds.len(),
                                                    earned_layers.len()
                                                ))
                                                .size(12.0)
                                                .color(Color32::from_rgb(176, 182, 194)),
                                            );
                                        });
                                    });

                                    ui.add_space(10.0);
                                    // Badges on card (full inner width)
                                    Frame::new()
                                        .fill(Color32::from_rgb(14, 16, 21))
                                        .stroke(Stroke::new(
                                            1.0_f32,
                                            ptheme.border.gamma_multiply(0.55),
                                        ))
                                        .corner_radius(CornerRadius::same(8))
                                        .inner_margin(Margin::symmetric(10, 8))
                                        .show(ui, |ui| {
                                            ui.set_min_width(section_inner_w);
                                            ui.set_max_width(section_inner_w);
                                            ui.label(
                                                RichText::new("BADGES")
                                                    .size(10.5)
                                                    .strong()
                                                    .color(ptheme.accent),
                                            );
                                            ui.add_space(4.0);
                                            if earned_worlds.is_empty() && earned_layers.is_empty()
                                            {
                                                ui.label(
                                                    RichText::new("No badges unlocked yet")
                                                        .size(11.5)
                                                        .color(Color32::from_rgb(120, 126, 138)),
                                                );
                                            } else {
                                                ui.horizontal_wrapped(|ui| {
                                                    ui.spacing_mut().item_spacing =
                                                        egui::vec2(6.0, 5.0);
                                                    for w in &earned_worlds {
                                                        let (r, _) = ui.allocate_exact_size(
                                                            Vec2::splat(30.0),
                                                            Sense::hover(),
                                                        );
                                                        badges::paint_world_badge(ui, r, w, true);
                                                    }
                                                    for (w, l) in earned_layers.iter().take(20) {
                                                        let (r, _) = ui.allocate_exact_size(
                                                            Vec2::splat(22.0),
                                                            Sense::hover(),
                                                        );
                                                        badges::paint_layer_badge(
                                                            ui, r, w, l, true,
                                                        );
                                                    }
                                                    if earned_layers.len() > 20 {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "+{}",
                                                                earned_layers.len() - 20
                                                            ))
                                                            .size(11.5)
                                                            .color(Color32::from_rgb(
                                                                176, 182, 194,
                                                            )),
                                                        );
                                                    }
                                                });
                                            }
                                        });

                                    // Rarest Ore Periods on Share Card (when enabled)
                                    if self.save.show_profile_rarest_periods {
                                        ui.add_space(8.0);
                                        Frame::new()
                                            .fill(Color32::from_rgb(14, 16, 21))
                                            .stroke(Stroke::new(
                                                1.0_f32,
                                                ptheme.border.gamma_multiply(0.55),
                                            ))
                                            .corner_radius(CornerRadius::same(8))
                                            .inner_margin(Margin::symmetric(10, 8))
                                            .show(ui, |ui| {
                                                ui.set_min_width(section_inner_w);
                                                ui.set_max_width(section_inner_w);
                                                ui.label(
                                                    RichText::new("RAREST FINDS")
                                                        .size(10.5)
                                                        .strong()
                                                        .color(ptheme.accent),
                                                );
                                                ui.add_space(4.0);
                                                let half_w = ((section_inner_w - 8.0) * 0.5).floor();
                                                let rows = [
                                                    (("Today", &s_today), ("This week", &s_week)),
                                                    (("This month", &s_month), ("This year", &s_year)),
                                                ];
                                                for (left_item, right_item) in rows {
                                                    ui.horizontal(|ui| {
                                                        ui.spacing_mut().item_spacing.x = 8.0;
                                                        for (lbl, val) in [left_item, right_item] {
                                                            ui.allocate_ui_with_layout(
                                                                egui::vec2(half_w, 0.0),
                                                                Layout::top_down(Align::LEFT),
                                                                |ui| {
                                                                    ui.set_min_width(half_w);
                                                                    ui.set_max_width(half_w);
                                                                    ui.label(
                                                                        RichText::new(lbl)
                                                                            .size(10.5)
                                                                            .color(Color32::from_rgb(
                                                                                136, 144, 160,
                                                                            )),
                                                                    );
                                                                    ui.add(
                                                                        egui::Label::new(
                                                                            RichText::new(val)
                                                                                .size(12.0)
                                                                                .strong()
                                                                                .color(Color32::from_rgb(
                                                                                    232, 235, 240,
                                                                                )),
                                                                        )
                                                                        .truncate(),
                                                                    );
                                                                },
                                                            );
                                                        }
                                                    });
                                                    ui.add_space(4.0);
                                                }
                                            });
                                    }

                                    // Favorite blocks on card (strictly equal-width grid so it never pushes card wider)
                                    if !self.save.favorite_ores.is_empty() {
                                        ui.add_space(8.0);
                                        Frame::new()
                                            .fill(Color32::from_rgb(14, 16, 21))
                                            .stroke(Stroke::new(
                                                1.0_f32,
                                                ptheme.border.gamma_multiply(0.55),
                                            ))
                                            .corner_radius(CornerRadius::same(8))
                                            .inner_margin(Margin::symmetric(10, 8))
                                            .show(ui, |ui| {
                                                ui.set_min_width(section_inner_w);
                                                ui.set_max_width(section_inner_w);
                                                ui.label(
                                                    RichText::new("FAVORITE BLOCKS")
                                                        .size(10.5)
                                                        .strong()
                                                        .color(ptheme.accent),
                                                );
                                                ui.add_space(4.0);
                                                let fav_count = self.save.favorite_ores.len();
                                                let fav_cols = fav_count.clamp(1, 5);
                                                let fav_gap = 6.0_f32;
                                                let chip_w = ((section_inner_w
                                                    - fav_gap * (fav_cols as f32 - 1.0))
                                                    / fav_cols as f32)
                                                    .floor();
                                                let chip_inner_w = (chip_w - 14.0).max(50.0);
                                                for chunk in self.save.favorite_ores.chunks(fav_cols) {
                                                    ui.horizontal(|ui| {
                                                        ui.spacing_mut().item_spacing.x = fav_gap;
                                                        for ore_name in chunk {
                                                            let tier = self
                                                                .data
                                                                .ores
                                                                .iter()
                                                                .find(|o| &o.name == ore_name)
                                                                .map(|o| displayed_tier(o))
                                                                .unwrap_or("");
                                                            ui.allocate_ui_with_layout(
                                                                egui::vec2(chip_w, 30.0),
                                                                Layout::left_to_right(Align::Center),
                                                                |ui| {
                                                                    ui.set_min_width(chip_w);
                                                                    ui.set_max_width(chip_w);
                                                                    Frame::new()
                                                                        .fill(Color32::from_rgb(
                                                                            24, 27, 34,
                                                                        ))
                                                                        .stroke(Stroke::new(
                                                                            1.0_f32,
                                                                            tier_color(tier)
                                                                                .gamma_multiply(
                                                                                    0.45,
                                                                                ),
                                                                        ))
                                                                        .corner_radius(
                                                                            CornerRadius::same(7),
                                                                        )
                                                                        .inner_margin(
                                                                            Margin::symmetric(6, 5),
                                                                        )
                                                                        .show(ui, |ui| {
                                                                            ui.set_min_width(
                                                                                chip_inner_w,
                                                                            );
                                                                            ui.set_max_width(
                                                                                chip_inner_w,
                                                                            );
                                                                            ui.horizontal(|ui| {
                                                                                ui.spacing_mut()
                                                                                    .item_spacing
                                                                                    .x = 5.0;
                                                                                t::ore_icon_force(
                                                                                    ui,
                                                                                    &self.icons,
                                                                                    ore_name,
                                                                                    18.0,
                                                                                );
                                                                                ui.add(
                                                                                    egui::Label::new(
                                                                                        RichText::new(
                                                                                            ore_name,
                                                                                        )
                                                                                        .size(11.5)
                                                                                        .strong()
                                                                                        .color(
                                                                                            Color32::from_rgb(
                                                                                                232,
                                                                                                235,
                                                                                                240,
                                                                                            ),
                                                                                        ),
                                                                                    )
                                                                                    .truncate(),
                                                                                );
                                                                            });
                                                                        });
                                                                },
                                                            );
                                                        }
                                                    });
                                                }
                                            });
                                    }

                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("REx: Reincarnated Companion")
                                                .size(10.5)
                                                .color(Color32::from_rgb(120, 126, 138)),
                                        );
                                    });
                                });
                        })
                        .response;

                    self.share_card_rect = Some(card_resp.rect);

                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if t::primary_button(ui, "Copy Image").clicked() {
                            self.share_pending_action = Some(ShareAction::CopyImage);
                            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                                egui::UserData::default(),
                            ));
                        }
                        if ui.button("Save PNG").clicked() {
                            self.share_pending_action = Some(ShareAction::SavePng);
                            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                                egui::UserData::default(),
                            ));
                        }
                        if ui.button("Copy as Text").clicked() {
                            let favs = if self.save.favorite_ores.is_empty() {
                                "None".to_owned()
                            } else {
                                self.save.favorite_ores.join(", ")
                            };
                            let mut text_card = format!(
                                "**{display_name}** ({rank}) — REx: Reincarnated\nProgress: {done}/{total} blocks\nBadges: {} world(s) · {} layer(s)\nFavorite blocks: {favs}",
                                earned_worlds.len(),
                                earned_layers.len()
                            );
                            if self.save.show_profile_rarest_periods {
                                text_card.push_str(&format!(
                                    "\nRarest today: {s_today} · Week: {s_week} · Month: {s_month} · Year: {s_year}"
                                ));
                            }
                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                if cb.set_text(text_card).is_ok() {
                                    self.share_feedback =
                                        "Summary copied to clipboard!".into();
                                }
                            }
                        }
                    });
                    if !self.share_feedback.is_empty() {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(&self.share_feedback)
                                .size(12.0)
                                .color(t::success()),
                        );
                    }
                });
            if close_modal || modal.should_close() {
                self.share_card_open = false;
                self.share_feedback.clear();
            }
        }
    }

    // ------------------------------------------------------------------
    // Home Screen
    // ------------------------------------------------------------------

    fn home(&mut self, ui: &mut Ui) {
        let (done, total) = progress(&self.data.ores, &self.save.completed, None, None);
        let pct = (ratio(done, total) * 100.0).round() as usize;

        ScrollArea::vertical()
            .id_salt("home-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Hero card with large app logo + REx Companion title
                t::card().inner_margin(Margin::same(22)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if let Some(logo) = &self.logo_texture {
                            ui.add(egui::Image::new(logo).fit_to_exact_size(Vec2::splat(84.0)));
                            ui.add_space(16.0);
                        }
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("REx Companion")
                                    .size(28.0)
                                    .strong()
                                    .color(t::text()),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "REx: Reincarnated Desktop Companion  ·  v{}",
                                    updater::CURRENT_VERSION
                                ))
                                .size(13.5)
                                .color(t::muted()),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(format!(
                                    "Collection progress: {done} / {total} blocks ({pct}%)  ·  {} tracked drops",
                                    self.save.discord_drops.len()
                                ))
                                .size(12.5)
                                .color(t::text().gamma_multiply(0.9)),
                            );
                            ui.add_space(4.0);
                            t::progress_bar(ui, ratio(done, total), t::accent());
                        });
                    });
                });

                ui.add_space(14.0);
                t::section(ui, "Quick Shortcuts");
                let shortcuts: [(Page, &str, &str); 6] = [
                    (
                        Page::Encyclopedia,
                        "Encyclopedia",
                        "Browse & filter every ore, rarity & event",
                    ),
                    (
                        Page::Completionist,
                        "Collection",
                        "Track progress by world, layer & Cave Exclusive",
                    ),
                    (
                        Page::Tracker,
                        "Tracker",
                        "View synced Discord drop cards & stats",
                    ),
                    (
                        Page::Profile,
                        "Profile & Badges",
                        "Customize profile card, badges & rarest periods",
                    ),
                    (
                        Page::Games,
                        "Minigames",
                        "Play Layer Bomb, Quiz Duel, Higher/Lower & Memory Match",
                    ),
                    (
                        Page::Settings,
                        "Settings",
                        "Discord Tracker, Cloud Account, updates & backup",
                    ),
                ];
                let avail_w = ui.available_width();
                let (cols, card_w) = grid(avail_w, 220.0, 10.0);
                for chunk in shortcuts.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        for &(target, title, desc) in chunk {
                            let resp = t::card()
                                .inner_margin(Margin::symmetric(14, 12))
                                .show(ui, |ui| {
                                    ui.set_width((card_w - 30.0).max(120.0));
                                    ui.set_min_height(56.0);
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(title)
                                                .size(14.5)
                                                .strong()
                                                .color(t::text()),
                                        );
                                        ui.add_space(2.0);
                                        ui.label(
                                            RichText::new(desc).size(12.0).color(t::muted()),
                                        );
                                    });
                                })
                                .response
                                .interact(Sense::click())
                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                            if resp.hovered() {
                                ui.painter().rect_stroke(
                                    resp.rect,
                                    CornerRadius::same(10),
                                    Stroke::new(1.2f32, t::accent().gamma_multiply(0.7)),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            if resp.clicked() {
                                self.page = target;
                                self.note.clear();
                            }
                        }
                    });
                    ui.add_space(8.0);
                }

                ui.add_space(8.0);
                // Release Logs
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Release Logs");
                    let logs: [(&str, &[&str]); 22] = [
                        (
                            "v2.4.2",
                            &[
                                "UI & Optimization Update: expanded layouts to fill the full window width across Profile, Tracker, Social (Friends, Group Tracker, Global Track, Leaderboard), Minigames (Layer Bomb, Quiz Duel, Rarity Guesser, World/Layer & Zoomed Quiz), Settings, and Customization.",
                                "Profile upgrades: added a customizable Bio (synced to Cloud & visible on friend profiles), added a Blocks Mined stat tile, and stretched all stat & Rarest Ore tiles across 100% of the row width.",
                                "Fixed Chat PPs for local avatars: avatars picked from disk are now automatically encoded as compact JPEG data URIs and synced to Supabase so every player sees everyone's real circular PP in Chat, Friends & Profiles.",
                                "Cleaned cave names: stripped Discord markdown underscores (e.g. Magnetyx (_Metallic Cave_) -> Magnetyx (Metallic Cave)).",
                                "Tracker search now strictly filters by block name (no longer matching Event or Loadout names).",
                                "Configurable Discord Auto-sync interval (5s–300s + quick presets) in Settings → Discord Tracker.",
                            ],
                        ),
                        (
                            "v2.4.1",
                            &[
                                "Backfill Cave Types on existing drops: clicking 'Sync Full History' or 'Sync Old Tracks' now automatically updates already-saved drops with their cave type (e.g. Illusory Bubblegram (Elemental Cave)) and syncs them to Global Track & Group Tracker.",
                                "Improved cave parsing to also detect parenthesized caves in rarity text and always include the cave type when sharing drops to Global Track / Group Tracker.",
                            ],
                        ),
                        (
                            "v2.4.0",
                            &[
                                "Cave Type & Out-of-Layer display: drops pulled in caves now always display their cave type (e.g. Cosmonolitus (Gilded Cave), Illusory Bubblegram (Elemental Cave)) and show an 'Out of Layer' badge whenever a non-cave-exclusive block is pulled in a cave.",
                                "Global Track & Group Tracker upgrades: now display Rarest Ore (instead of Rarest Global), and always include Ionized / Spectral prefixes plus cave types on drop titles and rarest banners.",
                                "Public Minigame Lobbies: host Public Layer Bomb & Quiz Duel lobbies and join open games in 1 click without needing a room code.",
                                "Full Rich Profiles & Chat Avatars: circular player profile pictures (PPs) now appear in Chat & Friends, and clicking any player opens their full rich Profile (banner, theme, PP, @username, titles, stats, favorite blocks & badges).",
                                "Chat @mentions & Pings: type @ to autocomplete players, highlight messages that ping you, and receive desktop notifications on @mentions.",
                                "Official Full World Names everywhere: W0 • Digita, W1 • Natura, W2 • Caverna, SW1 • Luna Refuge, SW2 • Farlight, SE24 • Aesteria, WU24 • Lucernia, plus uniform Home shortcut card sizing.",
                            ],
                        ),
                        (
                            "v2.3.0",
                            &[
                                "Layer Bomb inline ghost autocomplete: typing any prefix (e.g. 'vitri') previews the remaining suffix ('ol' -> Vitriol) in reduced opacity across ALL blocks, and pressing Enter submits the suggested block directly!",
                                "Host-customizable Layer Bomb rules: replaced fixed gamemodes with live Host settings for Bomb Timer (5–30s), Starting Hearts (1–5), and toggleable Deathmatch (sets all alive players to 1 heart after X seconds).",
                                "Automatic empty lobby deletion: Layer Bomb and Quiz Duel lobbies are automatically deleted as soon as nobody is left (including when closing the app).",
                                "Upgraded Social Chat: categorized Emoji Picker (Faces, REx, Hype, Fun), polished bubbles with avatars, clickable '↗ Voir le message' reply jump with highlight, and a 🔔 unread message indicator next to Social in the sidebar.",
                                "Cleaner Navigation & Categories: separated Tracker and Social, moved Cloud Account & Sync into Settings, and created a dedicated Customization page for Themes, Fonts, Images & Performance, Workbook, and Wiki Icons.",
                            ],
                        ),
                        (
                            "v2.2.3",
                            &[
                                "Added Old Tracks Channel ID in Settings → Discord Tracker (so you and each friend can link your own #old-tracker-<username> channel) + dedicated Sync Old Tracks button (also synced automatically with Sync Full History).",
                                "Fixed Tracker chronological sorting: drops are now sorted by true find date (timestamp) instead of Discord message ID, with a new Oldest sort option so oldest tracks appear at the very top.",
                                "Increased tracked drop history limit from 500 to 5,000 drops with cross-channel deduplication (Original ID + ore/variant/minute signature).",
                            ],
                        ),
                        (
                            "v2.2.2",
                            &[
                                "New Admin Panel (reserved for @gregvreg): built-in Discord .har importer to repost historical REx tracks into #old-tracks with Roblox username filter, date cutoff, duplicate skipping, and live progress.",
                                "Added Title Descriptions to all Community Titles (Global Hunter, Global Legend, Zenith Seeker, Layer Bomb Champion, Pickaxe Collector, Variant Master, World Conqueror, True Completionist) and Profile Rank titles.",
                                "Displayed @ handle on the Player Profile card, Shareable Profile Card, and sidebar profile pill.",
                                "Discord sync now preserves original embed timestamps when reading reposted old tracks.",
                            ],
                        ),
                        (
                            "v2.2.1",
                            &[
                                "Minigame fixes: added ⏹ Quit & ↻ Restart buttons to Layer Bomb Solo and clean reset when switching Classic / Hardcore / Tier Bomb rules.",
                                "Collapsible menus across pages: Community Titles, Custom Goals, Layer Bomb Match History, and Older Release Logs now fold cleanly to reduce visual clutter.",
                                "Fixed Zenith Seeker title so it strictly requires owning or pulling a Zenith-tier block (no longer triggered by Otherworldly/Imaginary).",
                                "Performance optimizations: O(1) reaction lookup index on Global Track & Group Tracker and O(N) Zenith title lookup.",
                            ],
                        ),
                        (
                            "v2.2.0",
                            &[
                                "Leaderboards (Global & Friends) in Social & Cloud: rank players by Completion %, Globals, Rarest Drop, Layer Bomb Solo/Multi Wins, and Blocks Mined.",
                                "Drop Reactions (🔥 💀 🍀 👑) on Global Track & Group Tracker cards + Real-time Online Status (green dot, live activity, Last seen) on Friends & Leaderboards.",
                                "Community Titles (Global Hunter, Zenith Seeker, Layer Bomb Champion, Pickaxe Collector…) + Custom Goals & Challenges with live progress bars on Profile.",
                                "Sound Alerts & special notifications for Globals and Wishlist targets + Pickaxe Comparator (Drops %, Globals & Rarest drop per pickaxe) + 📸 Global Flex Card PNG/Clipboard export.",
                                "Layer Bomb Hardcore Mode (1 life, 8s, Rare+ only), Tier Bomb Mode (Rarity Tier target), toggleable Autocomplete Hints, Multiplayer Match History + new ⚔️ 1v1 Online Quiz Race Duel!",
                            ],
                        ),
                        (
                            "v2.1.2",
                            &[
                                "Seamless 1-click Windows updates: automatically replaces rex-companion.exe in-place from the .zip release without launching an installer wizard.",
                                "Added Global Track channel (🌍 Global Track) in Social & Cloud displaying everyone's tracked REx Globals in Discord-style drop cards (auto-shared on Discord sync).",
                                "Added REx Globals Counter on Profile & Analytics + Globals Curve (Daily/Weekly) and Drops by Pickaxe (%) breakdown from Loadout.",
                                "Removed Farm Sessions & Luck Meter ('luckier than average'); matched Ionized (green) & Spectral (blue) badge size to Rarity Tier badges; added Last Cloud Sync date/time.",
                            ],
                        ),
                        (
                            "v2.1.1",
                            &[
                                "Profile & Badges: the entire page now scrolls smoothly, and Layer Badges automatically scale & wrap onto new rows without overflowing off-screen.",
                                "Automatic Cloud Sync: changes auto-upload to Supabase in the background (3s debounce) and your cloud save auto-downloads every time you launch the app.",
                                "Layer Bomb fixes & optimizations: revision-based sync (no more duplicate/conflicting layer texts), clock-skew-free countdown timer, single-writer timeouts, and clean Leave Room (removes you from the room & transfers host if needed).",
                            ],
                        ),
                        (
                            "v2.1.0",
                            &[
                                "New Layer Bomb minigame (Word Bomb-style): name a block from the target layer before the bomb explodes! 2 lives per player, Solo & Online Multiplayer via friend invites or 6-character room code.",
                                "Redesigned Social Chat: fixed bottom input bar clipping, modern left/right message bubbles, Reply, Delete own messages, Share Block picker, expanded Emoji Picker, and clickable Layer Bomb invites.",
                                "Upgraded World & Layer Badges with unique thematic shapes and inner vector emblems per world & layer.",
                                "Removed Overlay Mode for a cleaner, more focused interface.",
                            ],
                        ),
                        (
                            "v2.0.3",
                            &[
                                "Rate-limit-free updater fallback via github.com/releases/latest (fixes GitHub API HTTP 403 errors).",
                            ],
                        ),
                        (
                            "v2.0.2",
                            &[
                                "Fixed large Cloud Save uploads (curl stdin pipe instead of argv) & duplicate friend HTTP 409 handling.",
                                "Added View Friend Profile modal (badges, progress, rarest drop) & Chat Emoji Picker with HH:MM timestamps.",
                            ],
                        ),
                        (
                            "v2.0.1",
                            &[
                                "Auto-create missing public.profiles rows for existing accounts & automatic PostgREST schema reload in schema.sql.",
                            ],
                        ),
                        (
                            "v2.0.0",
                            &[
                                "New Social & Cloud tab powered by Supabase: create an account and sync your save across PCs.",
                                "Friends system: add friends by @username, accept/decline requests, and compare collections in 1 click.",
                                "Real-time Global Chat & Direct Messages with friends.",
                                "Group Tracker: share your Discord Tracker drops and view a live feed + rarest leaderboard with your friends.",
                            ],
                        ),
                        (
                            "v1.5.0",
                            &[
                                "Tracker Analytics & Luck Meter: Daily/Weekly drop timeline charts, Rarity Tier & World breakdowns, and Blocks Mined Luck Meter.",
                                "Advanced Tracker Filters (World, Rarity Tier, Variant & Newest/Rarest sort) + Farm Session Timer with history.",
                                "Compact Always-On-Top Overlay Mode over Roblox (Latest Drop, Hunting Targets & active Farm Session).",
                                "2 new Minigames: Guess the World / Layer (Endless Streak) & Zoomed / Silhouette Block Quiz.",
                                "Friend Profile Comparison: share a compact REX1 code or import a friend's .json save to compare collections.",
                            ],
                        ),
                        (
                            "v1.4.2",
                            &[
                                "Fixed Arch Linux / Wayland 'Application not responding' when unfocused (disabled blocking OpenGL vsync on Linux & paused unfocused repaints).",
                                "Share Card width aligned across Banner, Badges, Rarest Finds, and 5 Favorite Blocks.",
                                "Minigames now only pick blocks that have an image; Rarity Guesser scoped to 10M – 50B with stricter precision scoring.",
                                "Tracker Ionized & Spectral cards keep their Rarity Tier color/gradient.",
                                "Added Obtained date in Encyclopedia & 6 new REx Rarity Tier App Themes (Transcendent, Enigmatic, Unfathomable, Otherworldly, Imaginary, Zenith).",
                            ],
                        ),
                        (
                            "v1.4.1",
                            &[
                                "Fixed Collection layer columns strictly bounded to window width (no overlapping or right-edge overflow across any world).",
                                "Unlockable custom Profile Themes & backgrounds for every completed World and Layer.",
                                "New Rarity Guesser minigame (logarithmic rarity slider + proximity points).",
                                "Share Card upgraded with Rarest Ore Periods & aligned full-width Badges/Favorite Blocks.",
                                "Erase All Data option in Settings (2-step warning), Arch Linux responsiveness fixes, cleaner logo, Encyclopedia spacing & Windows uninstall.exe.",
                            ],
                        ),
                        (
                            "v1.4.0",
                            &[
                                "New Home screen with large logo, quick shortcuts, release logs & credits.",
                                "New Memory Match minigame (Easy / Medium / Hard) under Minigames, with static ore icons always visible.",
                                "Responsive layer grid in Collection (no horizontal overflow) & resizable Encyclopedia split with larger artwork.",
                                "Profile Rarest Ore Today / This Week / This Month / This Year (toggleable in Edit Profile).",
                                "Fixed Arch Linux / Wayland app icon matching (app_id + absolute icon path).",
                            ],
                        ),
                        (
                            "v1.3.1",
                            &[
                                "Custom app logo, Cave Exclusive layer grouping & 'Cave' suffix formatting.",
                                "Zenith > Imaginary > Otherworldly canonical sorting & centered gradient tier badges.",
                                "Customizable UI fonts, 10 new app & profile themes, redesigned badges & vertical Tracker cards.",
                            ],
                        ),
                        (
                            "v1.3.0",
                            &[
                                "Discord-style Tracker drop cards, obtained timestamps in Collection & Images/Performance modes.",
                            ],
                        ),
                        (
                            "v1.2.0",
                            &[
                                "Built-in GitHub Releases updater in Settings for Windows (.exe) and Linux (.tar.gz).",
                            ],
                        ),
                    ];
                    let render_log = |ui: &mut Ui, ver: &str, items: &[&str]| {
                        ui.label(RichText::new(ver).size(13.5).strong().color(t::accent()));
                        for line in items {
                            ui.label(
                                RichText::new(format!("•  {line}"))
                                    .size(12.0)
                                    .color(t::muted()),
                            );
                        }
                    };
                    for (idx, (ver, items)) in logs.iter().take(2).enumerate() {
                        if idx > 0 {
                            ui.add_space(8.0);
                        }
                        render_log(ui, ver, items);
                    }
                    if logs.len() > 2 {
                        ui.add_space(8.0);
                        egui::CollapsingHeader::new(
                            RichText::new(format!("📜 Older Releases ({} versions)", logs.len() - 2))
                                .size(12.5)
                                .strong()
                                .color(t::muted()),
                        )
                        .id_salt("home-older-releases")
                        .default_open(false)
                        .show(ui, |ui| {
                            ui.add_space(4.0);
                            for (idx, (ver, items)) in logs.iter().skip(2).enumerate() {
                                if idx > 0 {
                                    ui.add_space(8.0);
                                }
                                render_log(ui, ver, items);
                            }
                        });
                    }
                });

                ui.add_space(10.0);
                // Credits
                t::card().inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("Credits")
                                .size(13.0)
                                .strong()
                                .color(t::text()),
                        );
                        ui.label(
                            RichText::new("·  Created by gregvreg  ·  Built with Rust & egui")
                                .size(12.5)
                                .color(t::muted()),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.hyperlink_to(
                                "GitHub Repository",
                                "https://github.com/gregvreg/rex-companion",
                            );
                        });
                    });
                });
            });
    }

    // ------------------------------------------------------------------
    // Encyclopédie
    // ------------------------------------------------------------------

    fn update_detail_image(&mut self, ctx: &egui::Context) {
        if self.save.image_mode == "none" {
            self.image_frames.clear();
            self.image_texture = None;
            self.image_status.clear();
            return;
        }
        let selected_name = self
            .data
            .ores
            .get(self.selected)
            .map(|o| o.name.clone())
            .unwrap_or_default();
        let custom_url = self.save.wiki_pages.get(&selected_name).cloned();
        let source = custom_url.clone().unwrap_or_default();
        let custom_image_url = self.save.custom_images.get(&selected_name).cloned();
        let image_source = custom_image_url.clone().unwrap_or_default();
        if selected_name != self.image_name
            || source != self.image_source
            || image_source != self.image_custom_source
        {
            self.image_name = selected_name.clone();
            self.image_source = source.clone();
            self.image_custom_source = image_source.clone();
            self.image_frames.clear();
            self.image_texture = None;
            self.image_frame = 0;
            self.image_status = "Loading wiki image…".into();
            self.wiki_url_input = source.clone();
            self.custom_image_input = image_source.clone();
            self.wiki_url_error.clear();
            queue_image_fetch(
                &selected_name,
                custom_url.as_deref(),
                custom_image_url.as_deref(),
                ctx,
                &self.image_tx,
                &self.image_inflight,
            );
        }
        while let Ok((name, source, image_source, result)) = self.image_rx.try_recv() {
            if name != self.image_name
                || source != self.image_source
                || image_source != self.image_custom_source
            {
                continue;
            }
            let tx = self.decoded_tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let decoded = result.and_then(|bytes| decode_image(&bytes));
                let _ = tx.send((name, source, image_source, decoded));
                ctx.request_repaint();
            });
        }
        while let Ok((name, source, image_source, result)) = self.decoded_rx.try_recv() {
            if name != self.image_name
                || source != self.image_source
                || image_source != self.image_custom_source
            {
                continue;
            }
            match result {
                Ok(frames) if !frames.is_empty() => {
                    self.image_frames = frames;
                    self.image_frame = 0;
                    let frame = &self.image_frames[0];
                    let image = egui::ColorImage::from_rgba_unmultiplied(frame.size, &frame.rgba);
                    self.image_texture =
                        Some(ctx.load_texture(format!("block-{name}"), image, Default::default()));
                    self.image_deadline = Instant::now() + frame.delay;
                    self.image_status.clear();
                }
                Ok(_) => self.image_status = "Empty image".into(),
                Err(e) => self.image_status = format!("Image unavailable: {e}"),
            }
        }
        if self.image_frames.is_empty()
            && !self.image_name.is_empty()
            && self.image_status.starts_with("Loading")
        {
            let custom_url = self.save.wiki_pages.get(&self.image_name).cloned();
            let custom_image_url = self.save.custom_images.get(&self.image_name).cloned();
            queue_image_fetch(
                &self.image_name,
                custom_url.as_deref(),
                custom_image_url.as_deref(),
                ctx,
                &self.image_tx,
                &self.image_inflight,
            );
        }
        if self.image_frames.len() > 1
            && self.save.image_mode != "static"
            && ctx.input(|i| i.focused)
        {
            if Instant::now() >= self.image_deadline {
                self.image_frame = (self.image_frame + 1) % self.image_frames.len();
                let frame = &self.image_frames[self.image_frame];
                if let Some(texture) = &mut self.image_texture {
                    texture.set(
                        egui::ColorImage::from_rgba_unmultiplied(frame.size, &frame.rgba),
                        Default::default(),
                    );
                }
                self.image_deadline = Instant::now() + frame.delay;
            }
            ctx.request_repaint_after(
                self.image_deadline
                    .saturating_duration_since(Instant::now())
                    .max(Duration::from_millis(10)),
            );
        }
    }

    fn filtered_ids(&self) -> Vec<usize> {
        let mut ids: Vec<usize> = self
            .data
            .ores
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                (self.search.is_empty()
                    || format!("{} {} {}", o.name, o.layer, o.spawn)
                        .to_lowercase()
                        .contains(&self.search.to_lowercase()))
                    && (self.world == "All" || o.world == self.world)
                    && (self.tier == "All" || displayed_tier(o) == self.tier)
                    && (!self.only_events || !o.spawn.is_empty())
            })
            .map(|(i, _)| i)
            .collect();
        let tier_centers = rarity_tier_centers(&self.data);
        match self.sort.as_str() {
            "Rarity ↓" => ids.sort_by(|a, b| {
                let ore_a = &self.data.ores[*a];
                let ore_b = &self.data.ores[*b];
                tier_centers
                    .get(&ore_b.tier)
                    .unwrap_or(&0.0)
                    .total_cmp(tier_centers.get(&ore_a.tier).unwrap_or(&0.0))
                    .then_with(|| ore_b.rarity.total_cmp(&ore_a.rarity))
                    .then_with(|| ore_a.name.cmp(&ore_b.name))
            }),
            "A → Z" => ids.sort_by_key(|i| self.data.ores[*i].name.clone()),
            _ => ids.sort_by(|a, b| {
                let ore_a = &self.data.ores[*a];
                let ore_b = &self.data.ores[*b];
                tier_centers
                    .get(&ore_a.tier)
                    .unwrap_or(&0.0)
                    .total_cmp(tier_centers.get(&ore_b.tier).unwrap_or(&0.0))
                    .then_with(|| ore_a.rarity.total_cmp(&ore_b.rarity))
                    .then_with(|| ore_a.name.cmp(&ore_b.name))
            }),
        }
        ids
    }

    fn prefetch_images(&self, ctx: &egui::Context, ids: &[usize]) {
        if self.save.image_mode == "none" {
            return;
        }
        let tier_centers = rarity_tier_centers(&self.data);
        let mut rare_first = ids.to_vec();
        rare_first.sort_by(|a, b| {
            let ore_a = &self.data.ores[*a];
            let ore_b = &self.data.ores[*b];
            tier_centers
                .get(&ore_b.tier)
                .unwrap_or(&0.0)
                .total_cmp(tier_centers.get(&ore_a.tier).unwrap_or(&0.0))
                .then_with(|| ore_b.rarity.total_cmp(&ore_a.rarity))
        });
        for id in rare_first.iter().take(18) {
            let name = self.data.ores[*id].name.clone();
            let custom_url = self.save.wiki_pages.get(&name).cloned();
            let custom_image_url = self.save.custom_images.get(&name).cloned();
            if fs::read(image_cache_path_for(
                &name,
                custom_url.as_deref(),
                custom_image_url.as_deref(),
            ))
            .is_err()
            {
                queue_image_fetch(
                    &name,
                    custom_url.as_deref(),
                    custom_image_url.as_deref(),
                    ctx,
                    &self.image_tx,
                    &self.image_inflight,
                );
            }
        }
        if let Some(position) = ids.iter().position(|id| *id == self.selected) {
            for id in ids.iter().skip(position + 1).take(18) {
                let name = self.data.ores[*id].name.clone();
                let custom_url = self.save.wiki_pages.get(&name).cloned();
                let custom_image_url = self.save.custom_images.get(&name).cloned();
                if fs::read(image_cache_path_for(
                    &name,
                    custom_url.as_deref(),
                    custom_image_url.as_deref(),
                ))
                .is_err()
                {
                    queue_image_fetch(
                        &name,
                        custom_url.as_deref(),
                        custom_image_url.as_deref(),
                        ctx,
                        &self.image_tx,
                        &self.image_inflight,
                    );
                }
            }
        }
    }

    fn encyclopedia(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.update_detail_image(&ctx);
        let ids = self.filtered_ids();
        self.prefetch_images(&ctx, &ids);
        if !ids.is_empty() && !ids.contains(&self.selected) {
            self.selected = ids[0];
            self.update_detail_image(&ctx);
        }

        let mut focus_search = false;
        if !ctx.wants_keyboard_input() {
            let (slash, up, down, space) = ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::Slash),
                    i.key_pressed(egui::Key::ArrowUp),
                    i.key_pressed(egui::Key::ArrowDown),
                    i.key_pressed(egui::Key::Space),
                )
            });
            if slash {
                focus_search = true;
            } else if !ids.is_empty() {
                if let Some(pos) = ids.iter().position(|&id| id == self.selected) {
                    if down && pos + 1 < ids.len() {
                        self.selected = ids[pos + 1];
                        self.update_detail_image(&ctx);
                    } else if up && pos > 0 {
                        self.selected = ids[pos - 1];
                        self.update_detail_image(&ctx);
                    }
                }
                if space {
                    if let Some(o) = self.data.ores.get(self.selected) {
                        let key = completion_key(&o.world, &o.name);
                        if !self.save.completed.remove(&key) {
                            self.save.completed.insert(key);
                        }
                        self.persist();
                    }
                }
            }
        }

        t::header(
            ui,
            "Encyclopedia",
            &format!(
                "Showing {} of {} ores  ·  Shortcuts: / search, ↑↓ navigate, Space toggle obtained",
                ids.len(),
                self.data.ores.len()
            ),
        );
        let world_list = worlds(&self.data);
        let tier_list = tier_names(&self.data);
        ui.horizontal_wrapped(|ui| {
            let search_resp = search_field(ui, &mut self.search, "Search ores, layers…");
            if focus_search {
                search_resp.request_focus();
            }
            filter_combo(ui, "enc-world", "World", &mut self.world, &world_list);
            filter_combo(ui, "enc-tier", "Tier", &mut self.tier, &tier_list);
            egui::ComboBox::from_id_salt("enc-sort")
                .selected_text(format!("Sort · {}", sort_label(&self.sort)))
                .width(170.0)
                .show_ui(ui, |ui| {
                    for s in ["Rarity ↓", "Rarity ↑", "A → Z"] {
                        ui.selectable_value(&mut self.sort, s.into(), sort_label(s));
                    }
                });
            t::toggle_chip(ui, &mut self.only_events, "Events only");
        });
        ui.add_space(14.0);

        let avail = ui.available_size();
        let splitter_w = 12.0_f32;
        let split_ratio = self.save.enc_split.clamp(0.22, 0.65);
        let min_list = 220.0_f32.min(avail.x * 0.45);
        let max_list = (avail.x - splitter_w - 260.0).max(min_list);
        let list_w = (avail.x * split_ratio).clamp(min_list, max_list);
        let detail_w = (avail.x - list_w - splitter_w).max(200.0);
        let mut clicked = None;
        let mut actions = DetailActions::default();
        let mut split_changed = false;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(
                egui::vec2(list_w, avail.y),
                Layout::top_down(Align::LEFT),
                |ui| {
                    t::card().inner_margin(Margin::same(6)).show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        if ids.is_empty() {
                            ui.add_space(20.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("No matching ores found.").color(t::muted()),
                                );
                            });
                            return;
                        }
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ScrollArea::vertical()
                            .id_salt("enc-list")
                            .auto_shrink([false, false])
                            .show_rows(ui, 46.0, ids.len(), |ui, range| {
                                for row in range {
                                    let i = ids[row];
                                    let o = &self.data.ores[i];
                                    let sub = format!("{} · {}", display_world(&o.world), o.layer);
                                    let rarity = Self::rarity(o.rarity);
                                    let tier = displayed_tier(o);
                                    let resp = Row {
                                        name: &o.name,
                                        subtitle: &sub,
                                        right_top: &rarity,
                                        right_bottom: tier,
                                        right_bottom_color: tier_color(tier),
                                        selected: self.selected == i,
                                        height: 46.0,
                                    }
                                    .show(ui, &self.icons);
                                    if resp.clicked() {
                                        clicked = Some(i);
                                    }
                                }
                            });
                    });
                },
            );

            // Draggable vertical splitter between list and description
            let (srect, sresp) =
                ui.allocate_exact_size(egui::vec2(splitter_w, avail.y), Sense::click_and_drag());
            let sresp = sresp
                .on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
                .on_hover_text("Drag to resize list and description");
            let grip_col = if sresp.dragged() || sresp.hovered() {
                t::accent()
            } else {
                t::border()
            };
            ui.painter().rect_filled(
                Rect::from_center_size(srect.center(), egui::vec2(3.0, 44.0)),
                CornerRadius::same(2),
                grip_col,
            );
            if sresp.dragged() && avail.x > 1.0 {
                let new_w = (list_w + sresp.drag_delta().x).clamp(min_list, max_list);
                self.save.enc_split = (new_w / avail.x).clamp(0.22, 0.65);
                split_changed = true;
            }
            if sresp.double_clicked() {
                self.save.enc_split = 0.38;
                split_changed = true;
            }

            ui.allocate_ui_with_layout(
                egui::vec2(detail_w, avail.y),
                Layout::top_down(Align::LEFT),
                |ui| {
                    t::card().inner_margin(Margin::same(20)).show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        ScrollArea::vertical()
                            .id_salt("enc-detail")
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.detail(ui, &mut actions));
                    });
                },
            );
        });
        if let Some(i) = clicked {
            self.selected = i;
        }
        self.apply_detail_actions(&ctx, actions);
        if split_changed
            || self.save.encyclopedia_search != self.search
            || self.save.encyclopedia_world != self.world
            || self.save.encyclopedia_tier != self.tier
            || self.save.encyclopedia_only_events != self.only_events
            || self.save.encyclopedia_sort != self.sort
        {
            self.save.encyclopedia_search = self.search.clone();
            self.save.encyclopedia_world = self.world.clone();
            self.save.encyclopedia_tier = self.tier.clone();
            self.save.encyclopedia_only_events = self.only_events;
            self.save.encyclopedia_sort = self.sort.clone();
            self.persist();
        }
    }

    fn detail(&mut self, ui: &mut Ui, actions: &mut DetailActions) {
        let Some(o) = self.data.ores.get(self.selected).cloned() else {
            ui.label(RichText::new("No ores loaded.").color(t::muted()));
            return;
        };
        let width = ui.available_width();
        if self.save.image_mode != "none" {
            Frame::new()
                .fill(t::sunken())
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width((width - 28.0).max(120.0));
                    ui.vertical_centered(|ui| {
                        let max = egui::vec2((width - 28.0).clamp(140.0, 480.0), 300.0);
                        if let Some(texture) = &self.image_texture {
                            let size = texture.size_vec2();
                            let scale = (max.x / size.x).min(max.y / size.y);
                            ui.add(egui::Image::new(texture).fit_to_exact_size(size * scale));
                        } else {
                            ui.add_space(34.0);
                            t::ore_icon(ui, &self.icons, &o.name, 132.0);
                            ui.add_space(10.0);
                            let status = if self.image_status.starts_with("Loading") {
                                "Loading image…"
                            } else {
                                self.image_status.as_str()
                            };
                            ui.label(RichText::new(status).size(11.5).color(t::faint()));
                            ui.add_space(20.0);
                        }
                    });
                });
            ui.add_space(16.0);
        }
        let tier = displayed_tier(&o);
        if let Some((c1, c2)) = t::tier_gradient(tier) {
            ui.label(t::gradient_layout_job(
                &o.name,
                FontId::proportional(22.0),
                c1,
                c2,
            ));
        } else {
            ui.label(RichText::new(&o.name).size(22.0).strong().color(t::text()));
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if !tier.is_empty() {
                t::tier_badge(ui, tier, tier_color(tier));
                ui.add_space(10.0);
            }
            ui.label(
                RichText::new(format!("{} · {}", display_world(&o.world), o.layer))
                    .color(t::muted()),
            );
        });
        ui.add_space(14.0);

        let ionized = ionized_rarity(&o).map(Self::rarity).unwrap_or("—".into());
        let spectral = spectral_rarity(&o).map(Self::rarity).unwrap_or("—".into());
        Frame::new()
            .stroke(Stroke::new(1.0f32, t::border()))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(14, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let mut rows = vec![
                    ("Base rarity", Self::rarity(o.rarity)),
                    ("Ionized", ionized),
                    ("Spectral", spectral),
                    ("World", display_world(&o.world)),
                    ("Layer", o.layer.clone()),
                ];
                let ore_key = completion_key(&o.world, &o.name);
                if let Some(ts) = self.save.completed_at.get(&ore_key).filter(|s| !s.is_empty()) {
                    rows.push(("Obtained on", format_obtained_timestamp(ts)));
                }
                let n = rows.len();
                for (k, (label, value)) in rows.into_iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.set_min_height(28.0);
                        ui.label(RichText::new(label).color(t::muted()));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(value).monospace().color(t::text()));
                        });
                    });
                    if k + 1 < n {
                        let y = ui.cursor().top() - 3.0;
                        let x = ui.max_rect().x_range();
                        ui.painter().hline(x, y, Stroke::new(1.0f32, t::border()));
                    }
                }
            });
        ui.add_space(12.0);

        let key = completion_key(&o.world, &o.name);
        let done = self.save.completed.contains(&key);
        let has_ionized = self.save.completed_ionized.contains(&key);
        let has_spectral = self.save.completed_spectral.contains(&key);
        let in_wishlist = self.save.wishlist.contains(&key);
        ui.horizontal_wrapped(|ui| {
            let (label, color, fill) = if done {
                ("✔  Obtained", t::success(), t::success().gamma_multiply(0.10))
            } else {
                ("Mark as obtained", t::text(), t::raised())
            };
            let button = egui::Button::new(RichText::new(label).color(color))
                .fill(fill)
                .stroke(Stroke::new(
                    1.0f32,
                    if done {
                        t::success().gamma_multiply(0.4)
                    } else {
                        t::border()
                    },
                ));
            if ui.add(button).clicked() {
                if done {
                    self.save.completed.remove(&key);
                } else {
                    self.save.completed.insert(key.clone());
                }
                self.persist();
            }

            let ion_color = Color32::from_rgb(245, 200, 65);
            let ion_btn = egui::Button::new(
                RichText::new(if has_ionized { "⚡ Ionized ✔" } else { "⚡ Ionized" }).color(
                    if has_ionized { ion_color } else { t::muted() },
                ),
            )
            .fill(if has_ionized {
                ion_color.gamma_multiply(0.12)
            } else {
                t::raised()
            })
            .stroke(Stroke::new(
                1.0f32,
                if has_ionized {
                    ion_color.gamma_multiply(0.45)
                } else {
                    t::border()
                },
            ));
            if ui.add(ion_btn).clicked() {
                if has_ionized {
                    self.save.completed_ionized.remove(&key);
                } else {
                    self.save.completed_ionized.insert(key.clone());
                    self.save.completed.insert(key.clone());
                }
                self.persist();
            }

            let spec_color = Color32::from_rgb(175, 130, 255);
            let spec_btn = egui::Button::new(
                RichText::new(if has_spectral {
                    "🌌 Spectral ✔"
                } else {
                    "🌌 Spectral"
                })
                .color(if has_spectral { spec_color } else { t::muted() }),
            )
            .fill(if has_spectral {
                spec_color.gamma_multiply(0.12)
            } else {
                t::raised()
            })
            .stroke(Stroke::new(
                1.0f32,
                if has_spectral {
                    spec_color.gamma_multiply(0.45)
                } else {
                    t::border()
                },
            ));
            if ui.add(spec_btn).clicked() {
                if has_spectral {
                    self.save.completed_spectral.remove(&key);
                } else {
                    self.save.completed_spectral.insert(key.clone());
                    self.save.completed.insert(key.clone());
                }
                self.persist();
            }

            let wish_btn = egui::Button::new(
                RichText::new(if in_wishlist {
                    "★ Target"
                } else {
                    "☆ Pin Target"
                })
                .color(if in_wishlist { t::gold() } else { t::muted() }),
            )
            .fill(if in_wishlist {
                t::gold().gamma_multiply(0.12)
            } else {
                t::raised()
            })
            .stroke(Stroke::new(
                1.0f32,
                if in_wishlist {
                    t::gold().gamma_multiply(0.45)
                } else {
                    t::border()
                },
            ));
            if ui.add(wish_btn).clicked() {
                if in_wishlist {
                    self.save.wishlist.retain(|k| k != &key);
                } else {
                    self.save.wishlist.push(key.clone());
                }
                self.persist();
            }
        });

        if !o.spawn.is_empty() {
            ui.add_space(18.0);
            t::section(ui, "Event");
            Frame::new()
                .fill(t::sunken())
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if !o.event.is_empty() {
                        ui.label(RichText::new(&o.event).strong().color(t::text()));
                    }
                    ui.label(
                        RichText::new(&o.spawn)
                            .italics()
                            .color(t::text().gamma_multiply(0.9)),
                    );
                    if let Some(e) = self.data.events.iter().find(|e| e.name == o.event) {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "Duration {} · Rate {} · Rarity {}",
                                e.duration, e.rate, e.rarity
                            ))
                            .size(12.0)
                            .color(t::muted()),
                        );
                        if !e.effects.is_empty() {
                            ui.label(RichText::new(&e.effects).size(12.0).color(t::muted()));
                        }
                    }
                    ui.add_space(6.0);
                    if ui.button("Copy message").clicked() {
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            let _ = cb.set_text(o.spawn.clone());
                        }
                    }
                });
        }

        ui.add_space(18.0);
        egui::CollapsingHeader::new(RichText::new("Image source").color(t::muted()))
            .id_salt("image-links")
            .default_open(false)
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Custom wiki page")
                        .size(12.0)
                        .color(t::muted()),
                );
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.wiki_url_input)
                            .desired_width((ui.available_width() - 100.0).max(160.0))
                            .hint_text("https://rex-reincarnated.fandom.com/wiki/…"),
                    );
                    if ui.button("Apply").clicked() {
                        actions.apply_wiki_url = true;
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new("URL directe de l’image (PNG, WebP ou GIF)")
                        .size(12.0)
                        .color(t::muted()),
                );
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.custom_image_input)
                            .desired_width((ui.available_width() - 100.0).max(160.0))
                            .hint_text("https://…/image.gif"),
                    );
                    if ui.button("Apply").clicked() {
                        actions.apply_custom_image = true;
                    }
                });
                if !self.wiki_url_error.is_empty() {
                    ui.label(RichText::new(&self.wiki_url_error).color(t::danger()));
                }
                ui.label(
                    RichText::new("Leave empty and apply to revert to the wiki image.")
                        .size(11.5)
                        .color(t::faint()),
                );
            });
    }

    fn apply_detail_actions(&mut self, ctx: &egui::Context, actions: DetailActions) {
        let Some(name) = self.data.ores.get(self.selected).map(|o| o.name.clone()) else {
            return;
        };
        let mut changed = false;
        if actions.apply_wiki_url {
            let value = self.wiki_url_input.trim().to_owned();
            if value.is_empty() {
                self.save.wiki_pages.remove(&name);
                self.wiki_url_error.clear();
                changed = true;
            } else if wiki_title_from_url(&value).is_ok() {
                self.save.wiki_pages.insert(name.clone(), value.clone());
                self.wiki_url_input = value;
                self.wiki_url_error.clear();
                changed = true;
            } else {
                self.wiki_url_error = "Colle le lien d’une page de ce wiki Fandom.".into();
            }
        }
        if actions.apply_custom_image {
            let value = self.custom_image_input.trim().to_owned();
            if value.is_empty() {
                self.save.custom_images.remove(&name);
                self.wiki_url_error.clear();
                changed = true;
            } else if valid_image_url(&value) {
                self.save.custom_images.insert(name.clone(), value.clone());
                self.custom_image_input = value;
                self.wiki_url_error.clear();
                changed = true;
            } else {
                self.wiki_url_error = "L’URL d’image doit commencer par http:// ou https://".into();
            }
        }
        if changed {
            self.persist();
            self.image_name.clear();
            self.image_source.clear();
            self.image_custom_source.clear();
            self.image_frames.clear();
            self.image_texture = None;
            let job = self.icon_job(&name);
            self.icons.refresh(ctx, job);
        }
    }

    // ------------------------------------------------------------------
    // Collection
    // ------------------------------------------------------------------

    fn world_card(
        ui: &mut Ui,
        world: &str,
        done: usize,
        total: usize,
        selected: bool,
        width: f32,
    ) -> Response {
        let complete = total > 0 && done == total;
        let frame = Frame::new()
            .fill(if selected { t::accent_soft() } else { t::card_bg() })
            .stroke(Stroke::new(
                1.0f32,
                if selected {
                    t::accent().gamma_multiply(0.6)
                } else {
                    t::border()
                },
            ))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(14, 12));
        let resp = frame
            .show(ui, |ui| {
                ui.set_width(width - 30.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(display_world(world)).strong().color(t::text()));
                        if complete {
                            ui.label(RichText::new("✔").color(t::gold()));
                        }
                    });
                    ui.label(
                        RichText::new(format!("{done} / {total}"))
                            .size(12.0)
                            .color(t::muted()),
                    );
                    ui.add_space(2.0);
                    t::progress_bar(ui, ratio(done, total), if complete { t::gold() } else { t::accent() });
                });
            })
            .response;
        resp.interact(Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    fn completionist(&mut self, ui: &mut Ui) {
        t::header(
            ui,
            "Collection",
            "Check off obtained blocks, track Ionized/Spectral variants, and plan your next hunt.",
        );
        let (done, total) = progress(&self.data.ores, &self.save.completed, None, None);
        let ion_count = self.save.completed_ionized.len();
        let spec_count = self.save.completed_spectral.len();
        t::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(done.to_string())
                        .size(26.0)
                        .strong()
                        .color(t::text()),
                );
                ui.label(RichText::new(format!("/ {total} blocks obtained")).color(t::muted()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{:.0} %", ratio(done, total) * 100.0))
                            .size(15.0)
                            .color(t::muted()),
                    );
                    if spec_count > 0 {
                        ui.label(
                            RichText::new(format!("🌌 {spec_count}"))
                                .size(13.0)
                                .color(Color32::from_rgb(175, 130, 255)),
                        );
                    }
                    if ion_count > 0 {
                        ui.label(
                            RichText::new(format!("⚡ {ion_count}"))
                                .size(13.0)
                                .color(Color32::from_rgb(245, 200, 65)),
                        );
                    }
                });
            });
            ui.add_space(4.0);
            t::progress_bar(ui, ratio(done, total), t::accent());
        });

        // Hunting Targets (Wishlist)
        if !self.save.wishlist.is_empty() {
            ui.add_space(8.0);
            let mut remove_wish: Option<String> = None;
            let mut check_wish: Option<String> = None;
            t::card().inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("★ Hunting Targets")
                            .size(12.5)
                            .strong()
                            .color(t::gold()),
                    );
                    ui.add_space(4.0);
                    for key in &self.save.wishlist {
                        let ore = self
                            .data
                            .ores
                            .iter()
                            .find(|o| completion_key(&o.world, &o.name) == *key);
                        let obtained = self.save.completed.contains(key);
                        Frame::new()
                            .fill(t::raised())
                            .stroke(Stroke::new(
                                1.0f32,
                                if obtained {
                                    t::success().gamma_multiply(0.5)
                                } else {
                                    t::border()
                                },
                            ))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if let Some(o) = ore {
                                        t::ore_icon(ui, &self.icons, &o.name, 18.0);
                                        ui.label(
                                            RichText::new(&o.name)
                                                .size(12.5)
                                                .strong()
                                                .color(if obtained {
                                                    t::success()
                                                } else {
                                                    t::text()
                                                }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · {} · {}",
                                                display_world(&o.world),
                                                o.layer,
                                                Self::rarity(o.rarity)
                                            ))
                                            .size(11.0)
                                            .color(t::muted()),
                                        );
                                    } else {
                                        ui.label(RichText::new(key).size(12.0).color(t::muted()));
                                    }
                                    if !obtained
                                        && ui
                                            .small_button("✔")
                                            .on_hover_text("Mark obtained")
                                            .clicked()
                                    {
                                        check_wish = Some(key.clone());
                                    }
                                    if ui
                                        .small_button("✕")
                                        .on_hover_text("Remove target")
                                        .clicked()
                                    {
                                        remove_wish = Some(key.clone());
                                    }
                                });
                            });
                    }
                });
            });
            if let Some(k) = check_wish {
                self.save.completed.insert(k.clone());
                self.save.wishlist.retain(|w| w != &k);
                self.persist();
            }
            if let Some(k) = remove_wish {
                self.save.wishlist.retain(|w| w != &k);
                self.persist();
            }
        }

        ui.add_space(10.0);
        let world_list = worlds(&self.data);
        let world_avail = (ui.available_width() - 4.0).max(200.0);
        let (w_cols, card_w) = grid(world_avail, 170.0, 8.0);
        let card_w = card_w.floor();
        for chunk in world_list.chunks(w_cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                for w in chunk {
                    let (d, tt) = progress(&self.data.ores, &self.save.completed, Some(w), None);
                    let selected = self.world == *w;
                    if Self::world_card(ui, w, d, tt, selected, card_w).clicked() {
                        self.world = if selected { "All".into() } else { w.clone() };
                    }
                }
            });
            ui.add_space(6.0);
        }

        // Best Layers to Hunt recommendation
        ui.add_space(4.0);
        egui::CollapsingHeader::new(
            RichText::new("🧭 Best Layers to Hunt")
                .size(12.5)
                .color(t::muted()),
        )
        .id_salt("best-layers-hunt")
        .show(ui, |ui| {
            let mut layer_stats: Vec<(String, String, usize, usize, Option<(String, f64)>)> =
                Vec::new();
            for (w, l) in layers(&self.data, &self.world) {
                let (d, tt) = progress(&self.data.ores, &self.save.completed, Some(&w), Some(&l));
                let missing = tt.saturating_sub(d);
                if missing == 0 {
                    continue;
                }
                let easiest = self
                    .data
                    .ores
                    .iter()
                    .filter(|o| {
                        o.world == w
                            && o.layer == l
                            && !self.save.completed.contains(&completion_key(&o.world, &o.name))
                    })
                    .min_by(|a, b| a.rarity.total_cmp(&b.rarity))
                    .map(|o| (o.name.clone(), o.rarity));
                layer_stats.push((w, l, missing, tt, easiest));
            }
            layer_stats.sort_by(|a, b| {
                b.2.cmp(&a.2).then_with(|| {
                    let ra = a.4.as_ref().map(|x| x.1).unwrap_or(f64::MAX);
                    let rb = b.4.as_ref().map(|x| x.1).unwrap_or(f64::MAX);
                    ra.total_cmp(&rb)
                })
            });
            if layer_stats.is_empty() {
                ui.label(
                    RichText::new("All layers complete in this selection!")
                        .size(12.0)
                        .color(t::success()),
                );
            } else {
                ui.horizontal_wrapped(|ui| {
                    for (w, l, missing, tt, easiest) in layer_stats.into_iter().take(6) {
                        Frame::new()
                            .fill(t::card_bg())
                            .stroke(Stroke::new(1.0f32, t::border()))
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(format!("{w} · {l}"))
                                            .size(12.5)
                                            .strong()
                                            .color(t::text()),
                                    );
                                    let ease = easiest
                                        .map(|(n, r)| format!(" · easiest: {n} ({})", Self::rarity(r)))
                                        .unwrap_or_default();
                                    ui.label(
                                        RichText::new(format!("{missing}/{tt} left{ease}"))
                                            .size(11.5)
                                            .color(t::muted()),
                                    );
                                });
                            });
                    }
                });
            }
        });

        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            search_field(ui, &mut self.search, "Search…");
            filter_combo(ui, "comp-world", "World", &mut self.world, &world_list);
            t::toggle_chip(ui, &mut self.hide_done, "Hide obtained");
            if self.discord_configured() {
                let ctx = ui.ctx().clone();
                let label = if self.discord_syncing {
                    "Syncing…"
                } else {
                    "Sync Discord"
                };
                if ui
                    .add_enabled(!self.discord_syncing, egui::Button::new(label))
                    .clicked()
                {
                    self.start_discord_sync(&ctx, discord::SyncMode::Incremental);
                }
                if !self.discord_status.is_empty() {
                    let color = if self.discord_error {
                        t::danger()
                    } else {
                        t::muted()
                    };
                    ui.label(RichText::new(&self.discord_status).size(12.0).color(color));
                }
            }
        });
        ui.add_space(10.0);

        let query = self.search.to_lowercase();
        let entries: Vec<_> = completion_entries(&self.data)
            .into_iter()
            .filter(|entry| {
                (self.world == "All" || entry.world == self.world)
                    && (!self.hide_done || !self.save.completed.contains(&entry.key))
                    && (query.is_empty()
                        || format!("{} {} {}", entry.name, entry.world, entry.layers.join(" "))
                            .to_lowercase()
                            .contains(&query))
            })
            .collect();
        let mut toggles = Vec::new();
        if self.world != "All" {
            // World selected: strictly bounded responsive grid of layer columns, rarest at top, guaranteed never to overflow horizontally.
            let world_layers: Vec<String> = layers(&self.data, &self.world)
                .into_iter()
                .map(|(_, l)| l)
                .collect();
            let gap = 10.0_f32;
            ScrollArea::vertical()
                .id_salt(("comp-layer-grid-v", &self.world))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let avail_w = (ui.available_width() - 16.0).max(220.0);
                    let (cols, raw_col_w) = grid(avail_w, 245.0, gap);
                    let col_w = raw_col_w.floor().max(180.0);
                    let inner_w = (col_w - 22.0).max(150.0);

                    ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
                    for chunk in world_layers.chunks(cols) {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for layer_name in chunk {
                                let col_entries: Vec<&CompletionEntry> = entries
                                    .iter()
                                    .filter(|e| e.badge_layers.contains(layer_name))
                                    .collect();
                                let (ldone, ltot) = progress(
                                    &self.data.ores,
                                    &self.save.completed,
                                    Some(&self.world),
                                    Some(layer_name),
                                );
                                ui.allocate_ui_with_layout(
                                    egui::vec2(col_w, 0.0),
                                    Layout::top_down(Align::LEFT),
                                    |ui| {
                                        ui.set_min_width(col_w);
                                        ui.set_max_width(col_w);
                                        t::card()
                                            .inner_margin(Margin::same(10))
                                            .show(ui, |ui| {
                                                ui.set_min_width(inner_w);
                                                ui.set_max_width(inner_w);

                                                // Strictly bounded header row: [badge] [truncated name] [count]
                                                ui.allocate_ui_with_layout(
                                                    egui::vec2(inner_w, 24.0),
                                                    Layout::left_to_right(Align::Center),
                                                    |ui| {
                                                        ui.set_max_width(inner_w);
                                                        let (br, _) = ui.allocate_exact_size(
                                                            Vec2::splat(22.0),
                                                            Sense::hover(),
                                                        );
                                                        badges::paint_layer_badge(
                                                            ui,
                                                            br,
                                                            &self.world,
                                                            layer_name,
                                                            ltot > 0 && ldone == ltot,
                                                        );
                                                        let count_str = format!("{ldone}/{ltot}");
                                                        let name_max_w = (inner_w - 22.0 - 54.0).max(60.0);
                                                        ui.allocate_ui_with_layout(
                                                            egui::vec2(name_max_w, 22.0),
                                                            Layout::left_to_right(Align::Center),
                                                            |ui| {
                                                                ui.set_max_width(name_max_w);
                                                                ui.add(
                                                                    egui::Label::new(
                                                                        RichText::new(layer_name)
                                                                            .size(13.5)
                                                                            .strong()
                                                                            .color(t::text()),
                                                                    )
                                                                    .truncate(),
                                                                );
                                                            },
                                                        );
                                                        ui.with_layout(
                                                            Layout::right_to_left(Align::Center),
                                                            |ui| {
                                                                ui.label(
                                                                    RichText::new(count_str)
                                                                        .size(11.5)
                                                                        .color(if ltot > 0 && ldone == ltot {
                                                                            t::success()
                                                                        } else {
                                                                            t::muted()
                                                                        }),
                                                                );
                                                            },
                                                        );
                                                    },
                                                );
                                                ui.add_space(4.0);
                                                t::progress_bar(
                                                    ui,
                                                    ratio(ldone, ltot),
                                                    if ltot > 0 && ldone == ltot {
                                                        t::success()
                                                    } else {
                                                        t::accent()
                                                    },
                                                );
                                                ui.add_space(8.0);
                                                if col_entries.is_empty() {
                                                    ui.label(
                                                        RichText::new("All obtained / filtered out")
                                                            .size(11.5)
                                                            .color(t::faint()),
                                                    );
                                                } else {
                                                    ui.spacing_mut().item_spacing.y = 4.0;
                                                    for entry in col_entries {
                                                        let checked =
                                                            self.save.completed.contains(&entry.key);
                                                        let has_ion = self
                                                            .save
                                                            .completed_ionized
                                                            .contains(&entry.key);
                                                        let has_spec = self
                                                            .save
                                                            .completed_spectral
                                                            .contains(&entry.key);
                                                        let variant_tag = match (has_ion, has_spec) {
                                                            (true, true) => "⚡🌌 · ",
                                                            (true, false) => "⚡ · ",
                                                            (false, true) => "🌌 · ",
                                                            (false, false) => "",
                                                        };
                                                        let obtained_str = if checked {
                                                            self.save
                                                                .completed_at
                                                                .get(&entry.key)
                                                                .filter(|ts| !ts.is_empty())
                                                                .map(|ts| {
                                                                    format!(
                                                                        "Obtained on {}",
                                                                        format_obtained_timestamp(ts)
                                                                    )
                                                                })
                                                        } else {
                                                            None
                                                        };
                                                        let sub = if let Some(ref ts) = obtained_str {
                                                            if layer_name == "Cave Exclusive" {
                                                                format!(
                                                                    "{variant_tag}{} · {ts}",
                                                                    entry.layers.join(", ")
                                                                )
                                                            } else {
                                                                format!("{variant_tag}{ts}")
                                                            }
                                                        } else if layer_name == "Cave Exclusive" {
                                                            format!(
                                                                "{variant_tag}{} · {}",
                                                                entry.layers.join(", "),
                                                                Self::rarity(entry.rarity)
                                                            )
                                                        } else {
                                                            format!(
                                                                "{variant_tag}{}",
                                                                Self::rarity(entry.rarity)
                                                            )
                                                        };
                                                        let resp = Row {
                                                            name: &entry.name,
                                                            subtitle: &sub,
                                                            right_top: "",
                                                            right_bottom: "",
                                                            right_bottom_color: t::muted(),
                                                            selected: checked,
                                                            height: 48.0,
                                                        }
                                                        .show(ui, &self.icons);
                                                        paint_check(ui, resp.rect, checked);
                                                        if resp.clicked() {
                                                            toggles.push((entry.key.clone(), checked));
                                                        }
                                                    }
                                                }
                                            });
                                    },
                                );
                            }
                        });
                    }
                });
        } else {
            let avail_w = (ui.available_width() - 16.0).max(220.0);
            let (cols, raw_col_w) = grid(avail_w, 280.0, 8.0);
            let col_w = raw_col_w.floor();
            let rows = entries.len().div_ceil(cols);
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
            ScrollArea::vertical()
                .id_salt("comp-list")
                .auto_shrink([false, false])
                .show_rows(ui, 54.0, rows, |ui, range| {
                    for r in range {
                        ui.horizontal(|ui| {
                            for c in 0..cols {
                                let Some(entry) = entries.get(r * cols + c) else {
                                    break;
                                };
                                let checked = self.save.completed.contains(&entry.key);
                                let has_ion = self.save.completed_ionized.contains(&entry.key);
                                let has_spec = self.save.completed_spectral.contains(&entry.key);
                                let variant_tag = match (has_ion, has_spec) {
                                    (true, true) => "⚡🌌 · ",
                                    (true, false) => "⚡ · ",
                                    (false, true) => "🌌 · ",
                                    (false, false) => "",
                                };
                                let obtained_str = if checked {
                                    self.save
                                        .completed_at
                                        .get(&entry.key)
                                        .filter(|ts| !ts.is_empty())
                                        .map(|ts| {
                                            format!(
                                                "Obtained on {}",
                                                format_obtained_timestamp(ts)
                                            )
                                        })
                                } else {
                                    None
                                };
                                ui.allocate_ui(egui::vec2(col_w, 54.0), |ui| {
                                    let sub = if let Some(ref ts) = obtained_str {
                                        format!("{variant_tag}{} · {ts}", display_world(&entry.world))
                                    } else {
                                        format!(
                                            "{variant_tag}{} · {}",
                                            display_world(&entry.world),
                                            entry.layers.join(" · ")
                                        )
                                    };
                                    let resp = Row {
                                        name: &entry.name,
                                        subtitle: &sub,
                                        right_top: "",
                                        right_bottom: "",
                                        right_bottom_color: t::muted(),
                                        selected: checked,
                                        height: 54.0,
                                    }
                                    .show(ui, &self.icons);
                                    paint_check(ui, resp.rect, checked);
                                    if resp.clicked() {
                                        toggles.push((entry.key.clone(), checked));
                                    }
                                });
                            }
                        });
                    }
                });
        }
        if !toggles.is_empty() {
            for (key, checked) in toggles {
                if checked {
                    self.save.completed.remove(&key);
                } else {
                    self.save.completed.insert(key);
                }
            }
            self.persist();
        }
    }

    // ------------------------------------------------------------------
    // Tracker (Discord Drop Cards)
    // ------------------------------------------------------------------

    fn tracker(&mut self, ui: &mut Ui) {
        t::header(
            ui,
            "Tracker",
            "Live feed of your tracked Discord drops styled like Discord embeds.",
        );

        let rarest_str = self
            .rarest_discord_drop()
            .map(|d| {
                let badge = if d.variant == discord::Variant::Normal {
                    String::new()
                } else {
                    format!("{} ", d.variant.badge())
                };
                format!("{badge}{} · {}", d.ore_name, d.rarity_text)
            })
            .unwrap_or_else(|| "—".into());
        let blocks_str = if self.save.max_blocks_mined > 0 {
            format_u64_grouped(self.save.max_blocks_mined)
        } else {
            "—".into()
        };
        let variants_str = format!(
            "⚡ {}  ·  🌌 {}",
            self.save.completed_ionized.len(),
            self.save.completed_spectral.len()
        );
        let tiles = [
            ("Tracked Drops", self.save.discord_drops.len().to_string()),
            ("Globals", self.count_globals().to_string()),
            ("Rarest Find", rarest_str),
            ("Blocks Mined", blocks_str),
            ("Variants Unlocked", variants_str),
        ];
        let (cols, w) = grid(ui.available_width(), 175.0, 8.0);
        for chunk in tiles.chunks(cols) {
            ui.horizontal(|ui| {
                for (label, value) in chunk {
                    t::stat_tile(ui, label, value, w - 2.0);
                }
            });
            ui.add_space(6.0);
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            t::segmented(
                ui,
                &mut self.tracker_tab,
                &[
                    (v15::TrackerTab::Feed, "Drops Feed"),
                    (v15::TrackerTab::Analytics, "Analytics"),
                ],
            );
            if self.discord_configured() {
                ui.add_space(8.0);
                let ctx = ui.ctx().clone();
                if ui
                    .add_enabled(
                        !self.discord_syncing,
                        egui::Button::new(if self.discord_syncing {
                            "Syncing…"
                        } else {
                            "Sync Now"
                        }),
                    )
                    .clicked()
                {
                    self.start_discord_sync(&ctx, discord::SyncMode::Incremental);
                }
                if !self.discord_status.is_empty() {
                    let color = if self.discord_error {
                        t::danger()
                    } else {
                        t::muted()
                    };
                    ui.label(RichText::new(&self.discord_status).size(12.0).color(color));
                }
            }
        });
        ui.add_space(10.0);

        match self.tracker_tab {
            v15::TrackerTab::Analytics => {
                self.tracker_analytics(ui);
                return;
            }
            v15::TrackerTab::Feed => {}
        }

        let world_list = worlds(&self.data);
        let tier_list = tier_names(&self.data);
        let variant_opts = vec!["Normal".into(), "Ionized".into(), "Spectral".into()];
        ui.horizontal_wrapped(|ui| {
            search_field(
                ui,
                &mut self.drop_search,
                "Search by block name…",
            );
            filter_combo(ui, "trk-world", "World", &mut self.tracker_world, &world_list);
            filter_combo(ui, "trk-tier", "Tier", &mut self.tracker_tier, &tier_list);
            filter_combo(
                ui,
                "trk-var",
                "Variant",
                &mut self.tracker_variant,
                &variant_opts,
            );
            egui::ComboBox::from_id_salt("trk-sort")
                .selected_text(format!("Sort · {}", self.tracker_sort))
                .width(135.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.tracker_sort, "Newest".into(), "Newest");
                    ui.selectable_value(&mut self.tracker_sort, "Oldest".into(), "Oldest");
                    ui.selectable_value(&mut self.tracker_sort, "Rarest".into(), "Rarest");
                });
        });
        ui.add_space(10.0);

        if self.save.discord_drops.is_empty() {
            t::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(
                        "No Discord drops tracked yet. Configure your bot in Settings → Discord Tracker and run Sync Full History.",
                    )
                    .color(t::muted()),
                );
            });
            return;
        }

        let ore_tiers: HashMap<String, String> = self
            .data
            .ores
            .iter()
            .map(|o| (completion_key(&o.world, &o.name), displayed_tier(o).to_owned()))
            .collect();

        let dq = self.drop_search.trim().to_lowercase();
        let mut filtered: Vec<&discord::DiscordDrop> = self
            .save
            .discord_drops
            .iter()
            .filter(|d| {
                let tier = ore_tiers
                    .get(&d.ore_key)
                    .map(String::as_str)
                    .unwrap_or("");
                let world_ok = self.tracker_world == "All" || d.world == self.tracker_world;
                let tier_ok = self.tracker_tier == "All" || tier == self.tracker_tier;
                let var_ok = match self.tracker_variant.as_str() {
                    "Normal" => d.variant == discord::Variant::Normal,
                    "Ionized" => d.variant == discord::Variant::Ionized,
                    "Spectral" => d.variant == discord::Variant::Spectral,
                    _ => true,
                };
                let search_ok = dq.is_empty()
                    || d.ore_name.to_lowercase().contains(&dq)
                    || d.display_name().to_lowercase().contains(&dq);
                world_ok && tier_ok && var_ok && search_ok
            })
            .collect();
        match self.tracker_sort.as_str() {
            "Rarest" => filtered.sort_by(|a, b| {
                b.rarity_value
                    .total_cmp(&a.rarity_value)
                    .then_with(|| b.timestamp.cmp(&a.timestamp))
            }),
            "Oldest" => filtered.sort_by(|a, b| {
                a.timestamp
                    .cmp(&b.timestamp)
                    .then_with(|| discord::snowflake_cmp(&a.message_id, &b.message_id))
            }),
            _ => filtered.sort_by(|a, b| {
                b.timestamp
                    .cmp(&a.timestamp)
                    .then_with(|| discord::snowflake_cmp(&b.message_id, &a.message_id))
            }),
        }

        if filtered.is_empty() {
            t::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("No drops match your filters.").color(t::muted()));
            });
            return;
        }

        // Full-width drop cards
        let card_w = (ui.available_width() - 8.0).max(280.0);
        let mut flex_pick: Option<(discord::DiscordDrop, String)> = None;
        ScrollArea::vertical()
            .id_salt("tracker-cards")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                for (idx, drop) in filtered.iter().enumerate() {
                    let tier = ore_tiers
                        .get(&drop.ore_key)
                        .map(String::as_str)
                        .unwrap_or("");
                    if self.paint_discord_drop_card(ui, idx, drop, tier, card_w) {
                        flex_pick = Some(((*drop).clone(), tier.to_owned()));
                    }
                }
            });
        if let Some(pick) = flex_pick {
            self.flex_card_drop = Some(pick);
            self.share_feedback.clear();
        }
    }

    fn paint_discord_drop_card(
        &self,
        ui: &mut Ui,
        idx: usize,
        drop: &discord::DiscordDrop,
        tier: &str,
        width: f32,
    ) -> bool {
        let mut flex_clicked = false;
        let stripe_gradient = t::tier_gradient(tier);
        let stripe_color = if tier.is_empty() {
            t::accent()
        } else {
            tier_color(tier)
        };

        let frame_resp = Frame::new()
            .fill(t::card_bg())
            .stroke(Stroke::new(1.0f32, t::border()))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin {
                left: 16,
                right: 14,
                top: 12,
                bottom: 12,
            })
            .show(ui, |ui| {
                ui.set_width((width - 32.0).max(260.0));
                ui.vertical(|ui| {
                    // Header: icon + title + variant + tier + timestamp + Flex Card button
                    ui.horizontal(|ui| {
                        t::ore_icon(ui, &self.icons, &drop.ore_name, 34.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.horizontal_wrapped(|ui| {
                                let full_title = drop.display_name();
                                let cave = drop.cave_label();
                                let is_ool = cave.is_some()
                                    && self
                                        .data
                                        .ores
                                        .iter()
                                        .find(|o| o.name.eq_ignore_ascii_case(&drop.ore_name))
                                        .map(|o| !is_cave_exclusive_ore(o))
                                        .unwrap_or(false);
                                if let Some((c1, c2)) = t::tier_gradient(tier) {
                                    ui.label(t::gradient_layout_job(
                                        &full_title,
                                        FontId::proportional(15.5),
                                        c1,
                                        c2,
                                    ));
                                } else {
                                    ui.label(
                                        RichText::new(full_title)
                                            .size(15.5)
                                            .strong()
                                            .color(t::text()),
                                    );
                                }
                                if !tier.is_empty() {
                                    t::tier_badge(ui, tier, tier_color(tier));
                                }
                                if drop.variant != discord::Variant::Normal {
                                    t::variant_badge(ui, drop.variant);
                                }
                                if is_ool {
                                    let ool_col = Color32::from_rgb(245, 165, 55);
                                    Frame::new()
                                        .fill(ool_col.gamma_multiply(0.18))
                                        .corner_radius(CornerRadius::same(255))
                                        .inner_margin(Margin::symmetric(7, 2))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new("Out of Layer")
                                                    .size(10.5)
                                                    .strong()
                                                    .color(ool_col),
                                            );
                                        });
                                }
                                if ui
                                    .small_button("📸 Flex Card")
                                    .on_hover_text("Export a Discord-ready Global Flex Card image")
                                    .clicked()
                                {
                                    flex_clicked = true;
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(display_world(&drop.world))
                                        .size(12.5)
                                        .color(t::muted()),
                                );
                                if !drop.timestamp.is_empty() {
                                    ui.label(
                                        RichText::new(format!(
                                            "·  Obtained on {}",
                                            format_obtained_timestamp(&drop.timestamp)
                                        ))
                                        .size(11.5)
                                        .color(t::faint()),
                                    );
                                }
                            });
                        });
                    });

                    ui.add_space(10.0);

                    // Clean 3-column grid for Rarity | Blocks Mined | Event
                    egui::Grid::new(("drop-fields", idx))
                        .num_columns(3)
                        .spacing([28.0, 2.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("Rarity").size(11.5).strong().color(t::muted()));
                            if drop.blocks_mined.is_some() {
                                ui.label(
                                    RichText::new("Blocks Mined")
                                        .size(11.5)
                                        .strong()
                                        .color(t::muted()),
                                );
                            }
                            if !drop.event.is_empty() {
                                ui.label(
                                    RichText::new("Event").size(11.5).strong().color(t::muted()),
                                );
                            }
                            ui.end_row();

                            ui.label(
                                RichText::new(&drop.rarity_text)
                                    .size(13.0)
                                    .monospace()
                                    .color(t::text()),
                            );
                            if let Some(bm) = drop.blocks_mined {
                                ui.label(
                                    RichText::new(format_u64_grouped(bm))
                                        .size(13.0)
                                        .monospace()
                                        .color(t::text()),
                                );
                            }
                            if !drop.event.is_empty() {
                                ui.label(RichText::new(&drop.event).size(13.0).color(t::text()));
                            }
                            ui.end_row();
                        });

                    // Loadout clearly separated below
                    if !drop.loadout.is_empty() {
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new("Loadout")
                                .size(11.5)
                                .strong()
                                .color(t::muted()),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(&drop.loadout)
                                .size(12.5)
                                .color(t::text().gamma_multiply(0.9)),
                        );
                    }
                });
            });

        // Paint left Discord embed accent stripe
        let r = frame_resp.response.rect;
        let stripe = Rect::from_min_max(
            egui::pos2(r.left() + 1.0, r.top() + 3.0),
            egui::pos2(r.left() + 5.0, r.bottom() - 3.0),
        );
        if let Some((c1, c2)) = stripe_gradient {
            t::paint_gradient_bar(ui, stripe, c1, c2, true);
        } else {
            ui.painter()
                .rect_filled(stripe, CornerRadius::same(2), stripe_color);
        }
        flex_clicked
    }

    // ------------------------------------------------------------------
    // Profil
    // ------------------------------------------------------------------

    fn profile(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        t::header(
            ui,
            "Profile & Badges",
            "Customize your profile and collect layer and world badges.",
        );
        let world_list = worlds(&self.data);
        let (done, total) = progress(&self.data.ores, &self.save.completed, None, None);

        let world_statuses: Vec<(String, usize, usize, bool)> = world_list
            .iter()
            .map(|w| {
                let (d, t) = progress(&self.data.ores, &self.save.completed, Some(w), None);
                (w.clone(), d, t, t > 0 && d == t)
            })
            .collect();
        let worlds_done = world_statuses.iter().filter(|w| w.3).count();

        let all_layers = layers(&self.data, "All");
        let layer_statuses: Vec<(String, String, usize, usize, bool)> = all_layers
            .iter()
            .map(|(w, l)| {
                let (d, t) = progress(&self.data.ores, &self.save.completed, Some(w), Some(l));
                (w.clone(), l.clone(), d, t, t > 0 && d == t)
            })
            .collect();
        let layer_badges_done = layer_statuses.iter().filter(|l| l.4).count();

        let display_name = if self.save.profile_name.trim().is_empty() {
            "Explorer"
        } else {
            self.save.profile_name.trim()
        }
        .to_owned();

        let avatar_tex = if let Some(ore_name) = self.save.profile_avatar.strip_prefix("ore:") {
            self.icons.get(ore_name).cloned()
        } else {
            self.avatar_texture.clone()
        };
        let ptheme = badges::profile_theme(&self.save.profile_theme);

        ScrollArea::vertical()
            .id_salt("profile")
            .auto_shrink([false, false])
            .show(ui, |ui| {
        // Carte de profil style Discord
        Frame::new()
            .fill(ptheme.card_tint)
            .stroke(Stroke::new(1.5_f32, ptheme.border))
            .corner_radius(CornerRadius::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let card_w = ui.available_width();

                // Bannière supérieure avec thème de profil
                let (banner_rect, _) =
                    ui.allocate_exact_size(egui::vec2(card_w, 60.0), Sense::hover());
                badges::paint_profile_banner(ui, banner_rect, 12, ptheme);

                // Corps du profil (avatar + pseudo + barre de badges Discord)
                Frame::new()
                    .inner_margin(Margin::symmetric(18, 14))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (av_rect, av_resp) =
                                ui.allocate_exact_size(Vec2::splat(72.0), Sense::click());
                            badges::paint_avatar(
                                ui,
                                av_rect,
                                avatar_tex.as_ref(),
                                &display_name,
                                ptheme.accent,
                            );
                            if av_resp
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text("Edit Profile")
                                .clicked()
                            {
                                self.profile_editing = !self.profile_editing;
                            }

                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                let title_info = badges::player_title(
                                    worlds_done,
                                    world_list.len(),
                                    layer_badges_done,
                                );
                                let cloud_handle = if !self.save.cloud_username.trim().is_empty() {
                                    format!(
                                        "@{}",
                                        self.save.cloud_username.trim().trim_start_matches('@')
                                    )
                                } else {
                                    format!("@{}", display_name.trim_start_matches('@'))
                                };
                                let show_separate_handle = !self
                                    .save
                                    .cloud_username
                                    .trim()
                                    .is_empty()
                                    && !display_name
                                        .trim_start_matches('@')
                                        .eq_ignore_ascii_case(
                                            self.save.cloud_username.trim().trim_start_matches('@'),
                                        );
                                ui.horizontal(|ui| {
                                    let heading = if show_separate_handle {
                                        display_name.clone()
                                    } else {
                                        cloud_handle.clone()
                                    };
                                    ui.label(
                                        RichText::new(&heading)
                                            .size(20.0)
                                            .strong()
                                            .color(Color32::from_rgb(238, 240, 245)),
                                    );
                                    if show_separate_handle {
                                        ui.label(
                                            RichText::new(&cloud_handle)
                                                .size(13.0)
                                                .color(Color32::from_rgb(156, 166, 184)),
                                        );
                                    }
                                    let pill_resp = Frame::new()
                                        .fill(ptheme.accent.gamma_multiply(0.20))
                                        .corner_radius(CornerRadius::same(255))
                                        .inner_margin(Margin::symmetric(8, 2))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(title_info.name)
                                                    .size(11.0)
                                                    .strong()
                                                    .color(ptheme.accent),
                                            );
                                        })
                                        .response;
                                    pill_resp.on_hover_text(format!(
                                        "{} — {}\nRequirement: {}",
                                        title_info.name,
                                        title_info.description,
                                        title_info.requirement
                                    ));
                                });

                                ui.label(
                                    RichText::new(title_info.description)
                                        .size(11.5)
                                        .italics()
                                        .color(Color32::from_rgb(156, 166, 184)),
                                );

                                if !self.save.profile_bio.trim().is_empty() {
                                    ui.add_space(3.0);
                                    ui.label(
                                        RichText::new(self.save.profile_bio.trim())
                                            .size(12.5)
                                            .color(Color32::from_rgb(220, 226, 238)),
                                    );
                                }

                                let pct = (ratio(done, total) * 100.0).round() as usize;
                                ui.label(
                                    RichText::new(format!(
                                        "{done}/{total} blocks ({pct}%) · {worlds_done} world(s) · {layer_badges_done} layer(s)"
                                    ))
                                    .size(12.0)
                                    .color(Color32::from_rgb(176, 182, 194)),
                                );
                                ui.add_space(4.0);

                                // Barre de badges style Discord
                                let earned_worlds: Vec<&str> = world_statuses
                                    .iter()
                                    .filter(|w| w.3)
                                    .map(|w| w.0.as_str())
                                    .collect();
                                let earned_layers: Vec<(&str, &str)> = layer_statuses
                                    .iter()
                                    .filter(|l| l.4)
                                    .map(|l| (l.0.as_str(), l.1.as_str()))
                                    .collect();

                                Frame::new()
                                    .fill(Color32::from_rgb(14, 16, 21))
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        ptheme.border.gamma_multiply(0.5),
                                    ))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::symmetric(8, 5))
                                    .show(ui, |ui| {
                                        if earned_worlds.is_empty() && earned_layers.is_empty() {
                                            ui.label(
                                                RichText::new(
                                                    "No badges unlocked — complete a layer in Collection",
                                                )
                                                .size(11.5)
                                                .color(t::faint()),
                                            );
                                        } else {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
                                                for w in &earned_worlds {
                                                    let (rect, resp) = ui.allocate_exact_size(
                                                        Vec2::splat(30.0),
                                                        Sense::hover(),
                                                    );
                                                    badges::paint_world_badge(ui, rect, w, true);
                                                    resp.on_hover_text(format!(
                                                        "World Badge (completed) · {w}"
                                                    ));
                                                }
                                                if !earned_worlds.is_empty()
                                                    && !earned_layers.is_empty()
                                                {
                                                    ui.separator();
                                                }
                                                for (w, l) in &earned_layers {
                                                    let (rect, resp) = ui.allocate_exact_size(
                                                        Vec2::splat(22.0),
                                                        Sense::hover(),
                                                    );
                                                    badges::paint_layer_badge(ui, rect, w, l, true);
                                                    resp.on_hover_text(format!(
                                                        "Layer Badge · {l} ({w})"
                                                    ));
                                                }
                                            });
                                        }
                                    });

                                // Blocs préférés affichés sur le profil
                                if !self.save.favorite_ores.is_empty() {
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
                                        ui.label(
                                            RichText::new("Favorite blocks:")
                                                .size(11.5)
                                                .color(Color32::from_rgb(168, 174, 186)),
                                        );
                                        for ore_name in &self.save.favorite_ores {
                                            let tier = self
                                                .data
                                                .ores
                                                .iter()
                                                .find(|o| &o.name == ore_name)
                                                .map(|o| displayed_tier(o))
                                                .unwrap_or("");
                                            Frame::new()
                                                .fill(Color32::from_rgb(18, 21, 28))
                                                .stroke(Stroke::new(
                                                    1.0_f32,
                                                    tier_color(tier).gamma_multiply(0.45),
                                                ))
                                                .corner_radius(CornerRadius::same(6))
                                                .inner_margin(Margin::symmetric(7, 3))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        t::ore_icon(
                                                            ui,
                                                            &self.icons,
                                                            ore_name,
                                                            18.0,
                                                        );
                                                        ui.label(
                                                            RichText::new(ore_name)
                                                                .size(11.5)
                                                                .color(Color32::from_rgb(
                                                                    230, 234, 240,
                                                                )),
                                                        );
                                                    });
                                                });
                                        }
                                    });
                                }
                            });

                            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                                let label = if self.profile_editing {
                                    "Close"
                                } else {
                                    "Edit Profile"
                                };
                                if ui.button(label).clicked() {
                                    self.profile_editing = !self.profile_editing;
                                    if self.profile_editing {
                                        self.profile_name_input = display_name.clone();
                                        self.profile_bio_input = self.save.profile_bio.clone();
                                        self.profile_avatar_input =
                                            self.save.profile_avatar.clone();
                                    }
                                }
                                if t::primary_button(ui, "Share Card").clicked() {
                                    self.share_card_open = true;
                                    self.share_feedback.clear();
                                }
                                if ui.button("Compare").clicked() {
                                    self.friend_compare_open = true;
                                }
                            });
                        });

                        // Panneau d'édition du profil
                        if self.profile_editing {
                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(8.0);
                            t::section(ui, "Profile Customization");
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Username").size(13.0).color(t::muted()));
                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.profile_name_input)
                                        .char_limit(32)
                                        .desired_width(220.0)
                                        .hint_text("Your username…"),
                                );
                                let enter = resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                if t::primary_button(ui, "Save").clicked() || enter {
                                    let trimmed = self.profile_name_input.trim().to_owned();
                                    self.save.profile_name = if trimmed.is_empty() {
                                        "Explorer".to_owned()
                                    } else {
                                        trimmed
                                    };
                                    self.profile_name_input = self.save.profile_name.clone();
                                    self.persist();
                                }
                            });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Bio").size(13.0).color(t::muted()));
                                let bio_resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.profile_bio_input)
                                        .char_limit(160)
                                        .desired_width((ui.available_width() - 120.0).clamp(220.0, 520.0))
                                        .hint_text("Write a short bio about yourself…"),
                                );
                                let bio_enter = bio_resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                if t::primary_button(ui, "Save Bio").clicked() || bio_enter {
                                    self.save.profile_bio =
                                        self.profile_bio_input.trim().to_owned();
                                    self.profile_bio_input = self.save.profile_bio.clone();
                                    self.persist();
                                }
                            });

                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new("Profile Theme")
                                        .size(13.0)
                                        .color(t::muted()),
                                );
                                let active_id = if self.save.profile_theme.is_empty() {
                                    "cobalt".to_owned()
                                } else {
                                    self.save.profile_theme.clone()
                                };
                                for pt in &badges::PROFILE_THEMES {
                                    let active = active_id == pt.id;
                                    let btn = egui::Button::new(
                                        RichText::new(pt.label).size(12.0).color(if active {
                                            Color32::from_rgb(16, 18, 22)
                                        } else {
                                            Color32::from_rgb(225, 228, 234)
                                        }),
                                    )
                                    .fill(if active {
                                        pt.accent
                                    } else {
                                        pt.banner_bottom
                                    })
                                    .stroke(Stroke::new(
                                        if active { 1.5_f32 } else { 1.0_f32 },
                                        pt.accent,
                                    ))
                                    .corner_radius(CornerRadius::same(255));
                                    if ui.add(btn).clicked() {
                                        self.save.profile_theme = pt.id.to_owned();
                                        self.persist();
                                    }
                                }
                            });

                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Profile Picture").size(13.0).color(t::muted()));
                                if ui
                                    .add_enabled(
                                        !self.picker_open,
                                        egui::Button::new(if self.picker_open {
                                            "Selecting…"
                                        } else {
                                            "Choose File…"
                                        }),
                                    )
                                    .clicked()
                                {
                                    self.open_avatar_picker(&ctx);
                                }
                                let url_resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.profile_avatar_input)
                                        .desired_width(260.0)
                                        .hint_text("Local path or image URL…"),
                                );
                                let apply_enter = url_resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                if ui.button("Apply").clicked() || apply_enter {
                                    let src = self.profile_avatar_input.trim().to_owned();
                                    self.save.profile_avatar = src.clone();
                                    self.persist();
                                    self.load_avatar(&ctx, &src);
                                }
                                if !self.save.profile_avatar.is_empty()
                                    && ui.button("Default").clicked()
                                {
                                    self.save.profile_avatar.clear();
                                    self.profile_avatar_input.clear();
                                    self.persist();
                                    self.load_avatar(&ctx, "");
                                }
                            });

                            if self.profile_avatar_loading {
                                ui.label(
                                    RichText::new("Loading image…")
                                        .size(12.0)
                                        .color(t::muted()),
                                );
                            } else if !self.profile_avatar_error.is_empty() {
                                ui.label(
                                    RichText::new(&self.profile_avatar_error)
                                        .size(12.0)
                                        .color(t::danger()),
                                );
                            }

                            // Blocs préférés (jusqu'à 5)
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new("Favorite blocks (max 5)")
                                        .size(13.0)
                                        .color(t::muted()),
                                );
                                let mut remove_idx: Option<usize> = None;
                                for (idx, fav) in self.save.favorite_ores.iter().enumerate() {
                                    if ui.button(format!("{fav}  ✕")).clicked() {
                                        remove_idx = Some(idx);
                                    }
                                }
                                if let Some(idx) = remove_idx {
                                    self.save.favorite_ores.remove(idx);
                                    self.persist();
                                }
                            });
                            if self.save.favorite_ores.len() < 5 {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.fav_ore_search)
                                            .desired_width(180.0)
                                            .hint_text("Add a block…"),
                                    );
                                    let q = self.fav_ore_search.trim().to_lowercase();
                                    let mut suggestions: Vec<String> = Vec::new();
                                    for o in &self.data.ores {
                                        if !self.save.favorite_ores.contains(&o.name)
                                            && !suggestions.contains(&o.name)
                                            && (q.is_empty() || o.name.to_lowercase().contains(&q))
                                        {
                                            suggestions.push(o.name.clone());
                                            if suggestions.len() >= 6 {
                                                break;
                                            }
                                        }
                                    }
                                    for name in suggestions {
                                        if ui.button(format!("+ {name}")).clicked() {
                                            self.save.favorite_ores.push(name);
                                            self.persist();
                                        }
                                    }
                                });
                            }

                            // Raccourci : choisir un minerai comme avatar
                            let mut preset_ores: Vec<String> = Vec::new();
                            for o in &self.data.ores {
                                if !preset_ores.contains(&o.name) && self.icons.get(&o.name).is_some()
                                {
                                    preset_ores.push(o.name.clone());
                                    if preset_ores.len() >= 10 {
                                        break;
                                    }
                                }
                            }
                            if !preset_ores.is_empty() {
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new("Or ore icon:")
                                            .size(12.0)
                                            .color(t::faint()),
                                    );
                                    for ore_name in &preset_ores {
                                        let key = format!("ore:{ore_name}");
                                        let selected = self.save.profile_avatar == key;
                                        let (rect, resp) = ui.allocate_exact_size(
                                            Vec2::splat(26.0),
                                            Sense::click(),
                                        );
                                        if selected {
                                            ui.painter().circle_stroke(
                                                rect.center(),
                                                14.0,
                                                Stroke::new(2.0_f32, t::accent()),
                                            );
                                        }
                                        t::paint_icon(ui, &self.icons, ore_name, rect);
                                        if resp
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .on_hover_text(ore_name)
                                            .clicked()
                                        {
                                            self.save.profile_avatar = key.clone();
                                            self.profile_avatar_input = key.clone();
                                            self.persist();
                                            self.load_avatar(&ctx, &key);
                                        }
                                    }
                                });
                            }
                            ui.add_space(6.0);
                            let prev_show = self.save.show_profile_rarest_periods;
                            t::toggle_chip(
                                ui,
                                &mut self.save.show_profile_rarest_periods,
                                "Show Rarest Ore Periods (Today / Week / Month / Year)",
                            );
                            if self.save.show_profile_rarest_periods != prev_show {
                                self.persist();
                            }
                        }
                    });
            });

        ui.add_space(12.0);
        let rarest_find = self
            .rarest_discord_drop()
            .map(|d| format!("{} ({})", d.display_name(), d.rarity_text));
        let mut tiles: Vec<(&str, String)> = vec![
            ("Blocks Obtained", format!("{done} / {total}")),
            ("Globals", self.count_globals().to_string()),
            (
                "Blocks Mined",
                if self.save.max_blocks_mined > 0 {
                    format_u64_grouped(self.save.max_blocks_mined)
                } else {
                    "—".into()
                },
            ),
            ("World Badges", format!("{worlds_done} / {}", world_list.len())),
            (
                "Layer Badges",
                format!("{layer_badges_done} / {}", all_layers.len()),
            ),
        ];
        if let Some(rf) = rarest_find {
            tiles.push(("Rarest Ore", rf));
        }
        let avail_stat_w = ui.available_width();
        let (max_cols, _) = grid(avail_stat_w, 165.0, 8.0);
        let cols = max_cols.min(tiles.len().max(1));
        for chunk in tiles.chunks(cols) {
            let n = chunk.len() as f32;
            let w = ((avail_stat_w - 8.0 * (n - 1.0)) / n).max(120.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                for (label, value) in chunk {
                    t::stat_tile(ui, label, value, w);
                }
            });
            ui.add_space(6.0);
        }

        if self.save.show_profile_rarest_periods {
            let (r_today, r_week, r_month, r_year) = self.rarest_drop_periods();
            let fmt_drop = |d: Option<&discord::DiscordDrop>| -> String {
                match d {
                    Some(drop) => format!("{} ({})", drop.display_name(), drop.rarity_text),
                    None => "—".into(),
                }
            };
            let period_tiles = [
                ("Rarest ore today", fmt_drop(r_today)),
                ("Rarest ore this week", fmt_drop(r_week)),
                ("Rarest ore this month", fmt_drop(r_month)),
                ("Rarest ore this year", fmt_drop(r_year)),
            ];
            ui.add_space(4.0);
            let (pmax, _) = grid(avail_stat_w, 220.0, 8.0);
            let pcols = pmax.min(period_tiles.len());
            for chunk in period_tiles.chunks(pcols) {
                let n = chunk.len() as f32;
                let pw = ((avail_stat_w - 8.0 * (n - 1.0)) / n).max(140.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (label, value) in chunk {
                        t::stat_tile(ui, label, value, pw);
                    }
                });
                ui.add_space(6.0);
            }
        }
        ui.add_space(6.0);
        self.profile_titles_section(ui);
        ui.add_space(10.0);
        self.profile_goals_section(ui);
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            t::segmented(
                ui,
                &mut self.badge_filter,
                &[(0, "All"), (1, "World Badges"), (2, "Layer Badges")],
            );
        });
        ui.add_space(10.0);

                // Section Trophées de monde (grands badges)
                if self.badge_filter == 0 || self.badge_filter == 1 {
                    t::section(ui, "World Badges (Big Trophies)");
                    let (wcols, wcol_w) = grid(ui.available_width(), 220.0, 10.0);
                    let wrows = world_statuses.len().div_ceil(wcols);
                    for r in 0..wrows {
                        ui.horizontal(|ui| {
                            for c in 0..wcols {
                                let Some((world, d, tt, complete)) = world_statuses.get(r * wcols + c)
                                else {
                                    break;
                                };
                                let complete = *complete;
                                ui.allocate_ui(egui::vec2(wcol_w, 86.0), |ui| {
                                    Frame::new()
                                        .fill(if complete {
                                            t::gold().gamma_multiply(0.08)
                                        } else {
                                            t::card_bg()
                                        })
                                        .stroke(Stroke::new(
                                            1.0f32,
                                            if complete {
                                                t::gold().gamma_multiply(0.55)
                                            } else {
                                                t::border()
                                            },
                                        ))
                                        .corner_radius(CornerRadius::same(10))
                                        .inner_margin(Margin::symmetric(12, 10))
                                        .show(ui, |ui| {
                                            ui.set_width(wcol_w - 26.0);
                                            ui.horizontal(|ui| {
                                                let (brect, _) = ui.allocate_exact_size(
                                                    Vec2::splat(54.0),
                                                    Sense::hover(),
                                                );
                                                badges::paint_world_badge(
                                                    ui, brect, world, complete,
                                                );
                                                ui.add_space(8.0);
                                                ui.vertical(|ui| {
                                                    ui.label(
                                                        RichText::new(display_world(world))
                                                            .size(14.5)
                                                            .strong()
                                                            .color(if complete {
                                                                t::gold()
                                                            } else {
                                                                t::text()
                                                            }),
                                                    );
                                                    ui.label(
                                                        RichText::new(if complete {
                                                            "✔ World completed".to_owned()
                                                        } else {
                                                            format!("{d} / {tt} blocks")
                                                        })
                                                        .size(12.0)
                                                        .color(if complete {
                                                            t::gold()
                                                        } else {
                                                            t::muted()
                                                        }),
                                                    );
                                                    ui.add_space(4.0);
                                                    t::progress_bar(
                                                        ui,
                                                        ratio(*d, *tt),
                                                        if complete { t::gold() } else { t::accent() },
                                                    );
                                                });
                                            });
                                        });
                                });
                            }
                        });
                        ui.add_space(6.0);
                    }
                    ui.add_space(10.0);
                }

                // Section Badges de couches par monde
                if self.badge_filter == 0 || self.badge_filter == 2 {
                    t::section(ui, "Layer Badges by World");
                    for (world, d, tt, complete) in &world_statuses {
                        let complete = *complete;
                        t::card().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (wrect, _) =
                                    ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                                badges::paint_world_badge(ui, wrect, world, complete);
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(display_world(world))
                                        .size(16.0)
                                        .strong()
                                        .color(t::text()),
                                );
                                if complete {
                                    ui.label(
                                        RichText::new("✔ World completed").size(12.0).color(t::gold()),
                                    );
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(RichText::new(format!("{d} / {tt}")).color(t::muted()));
                                });
                            });
                            ui.add_space(4.0);
                            t::progress_bar(
                                ui,
                                ratio(*d, *tt),
                                if complete { t::gold() } else { t::accent() },
                            );
                            ui.add_space(10.0);

                            let chips: Vec<(String, String, usize, usize, bool)> =
                                layers(&self.data, world)
                                    .into_iter()
                                    .map(|(_, layer)| {
                                        let (ld, lt) = progress(
                                            &self.data.ores,
                                            &self.save.completed,
                                            Some(world),
                                            Some(&layer),
                                        );
                                        let got = lt > 0 && ld == lt;
                                        let text = if got {
                                            layer.clone()
                                        } else {
                                            format!("{layer}  {ld}/{lt}")
                                        };
                                        (layer, text, ld, lt, got)
                                    })
                                    .collect();

                            let avail_w = ui.available_width().max(180.0);
                            let (lcols, lcol_w) = grid(avail_w, 175.0, 8.0);
                            let inner_w = (lcol_w - 22.0).max(90.0);
                            for row in chips.chunks(lcols) {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                                    for (layer, text, ld, lt, got) in row {
                                        let got = *got;
                                        let accent = badges::layer_accent(world, layer);
                                        let resp = Frame::new()
                                            .fill(if got {
                                                accent.gamma_multiply(0.12)
                                            } else {
                                                t::sunken()
                                            })
                                            .stroke(Stroke::new(
                                                1.0f32,
                                                if got {
                                                    accent.gamma_multiply(0.55)
                                                } else {
                                                    t::border()
                                                },
                                            ))
                                            .corner_radius(CornerRadius::same(8))
                                            .inner_margin(Margin::symmetric(10, 6))
                                            .show(ui, |ui| {
                                                ui.set_width(inner_w);
                                                ui.horizontal(|ui| {
                                                    let (lrect, _) = ui.allocate_exact_size(
                                                        Vec2::splat(24.0),
                                                        Sense::hover(),
                                                    );
                                                    badges::paint_layer_badge(
                                                        ui, lrect, world, layer, got,
                                                    );
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(text).size(12.0).color(
                                                                if got {
                                                                    t::text()
                                                                } else {
                                                                    t::muted()
                                                                },
                                                            ),
                                                        )
                                                        .truncate(),
                                                    );
                                                });
                                            })
                                            .response;
                                        resp.on_hover_text(if got {
                                            format!("Badge unlocked · {layer} ({world})")
                                        } else {
                                            format!("{layer} ({world}): {ld} / {lt} blocks")
                                        });
                                    }
                                });
                                ui.add_space(6.0);
                            }
                        });
                        ui.add_space(10.0);
                    }
                }
            });
    }

    // ------------------------------------------------------------------
    // Minigames
    // ------------------------------------------------------------------

    fn games(&mut self, ui: &mut Ui) {
        t::header(ui, "Minigames", "");
        ui.horizontal_wrapped(|ui| {
            t::segmented(
                ui,
                &mut self.minigame,
                &[
                    (MiniGame::Higher, "Higher or Lower"),
                    (MiniGame::Memory, "Memory Match"),
                    (MiniGame::Guesser, "Rarity Guesser"),
                    (MiniGame::WorldLayer, "World / Layer"),
                    (MiniGame::Zoomed, "Zoomed Quiz"),
                    (MiniGame::LayerBomb, "Layer Bomb"),
                    (MiniGame::Duel, "⚔️ 1v1 Duel"),
                ],
            );
        });
        ui.add_space(12.0);
        match self.minigame {
            MiniGame::Higher => self.higher_game(ui),
            MiniGame::Memory => self.memory_game(ui),
            MiniGame::Guesser => self.guesser_game(ui),
            MiniGame::WorldLayer => self.world_layer_quiz(ui),
            MiniGame::Zoomed => self.zoomed_quiz(ui),
            MiniGame::LayerBomb => self.layer_bomb_game(ui),
            MiniGame::Duel => self.quiz_duel_game(ui),
        }
    }

    fn versus_card(&self, ui: &mut Ui, ore: &Ore, reveal: bool, width: f32) {
        t::card().inner_margin(Margin::same(16)).show(ui, |ui| {
            ui.set_width((width - 34.0).max(110.0));
            ui.vertical_centered(|ui| {
                t::ore_icon_force(ui, &self.icons, &ore.name, 96.0);
                ui.add_space(10.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(&ore.name).size(17.0).strong().color(t::text()),
                    )
                    .truncate(),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("{} · {}", ore.world, ore.layer))
                            .size(12.0)
                            .color(t::muted()),
                    )
                    .truncate(),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(if reveal {
                        Self::rarity(ore.rarity)
                    } else {
                        "?".into()
                    })
                    .size(20.0)
                    .monospace()
                    .color(if reveal { t::text() } else { t::faint() }),
                );
            });
        });
    }

    fn higher_game(&mut self, ui: &mut Ui) {
        if self.data.ores.len() < 2 {
            ui.label(RichText::new("Not enough ores.").color(t::muted()));
            return;
        }
        if !self.revealed && self.icons.loaded() >= 2 {
            let left_ok = self
                .data
                .ores
                .get(self.left)
                .is_some_and(|o| self.icons.has_image(&o.name));
            let right_ok = self
                .data
                .ores
                .get(self.right)
                .is_some_and(|o| self.icons.has_image(&o.name));
            if !left_ok || !right_ok {
                self.next_higher_round();
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("Streak {}", self.higher_streak)).color(t::text()));
            ui.label(
                RichText::new(format!(
                    "Best {}",
                    self.save.records.get("higher").unwrap_or(&0)
                ))
                .color(t::muted()),
            );
        });
        ui.add_space(10.0);
        ui.label(RichText::new("Which ore is rarer?").color(t::muted()));
        ui.add_space(8.0);
        let a = self.data.ores[self.left].clone();
        let b = self.data.ores[self.right].clone();
        let w = ((ui.available_width() - 56.0) / 2.0).clamp(140.0, 340.0);
        ui.horizontal_top(|ui| {
            self.versus_card(ui, &a, true, w);
            ui.allocate_ui_with_layout(
                egui::vec2(36.0, 230.0),
                Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| ui.label(RichText::new("vs").color(t::faint())),
            );
            self.versus_card(ui, &b, self.revealed, w);
        });
        ui.add_space(14.0);
        ui.horizontal_wrapped(|ui| {
            if !self.revealed {
                if ui.button("◀  Left").clicked() {
                    self.higher(false);
                }
                if ui.button("Right  ▶").clicked() {
                    self.higher(true);
                }
            } else if t::primary_button(ui, "Next Round").clicked() {
                self.next_higher_round();
            }
        });
        ui.add_space(10.0);
        note_label(ui, &self.note);
    }

    fn memory_game(&mut self, ui: &mut Ui) {
        if self.data.ores.len() < 6 {
            ui.label(RichText::new("Not enough ores to play Memory Match.").color(t::muted()));
            return;
        }
        if self.memory_cards.is_empty() {
            self.start_memory_game();
        } else if self.memory_moves == 0 && self.memory_started.is_none() {
            let (cols, rows) = self.memory_diff.grid();
            let pairs = (cols * rows) / 2;
            if self.icons.loaded() >= pairs {
                let any_missing = self.memory_cards.iter().any(|c| {
                    self.data
                        .ores
                        .get(c.ore_idx)
                        .is_none_or(|o| !self.icons.has_image(&o.name))
                });
                if any_missing {
                    self.start_memory_game();
                }
            }
        }

        // Auto-hide mismatched pair after 0.75s
        if let Some(deadline) = self.memory_hide_at {
            let now = Instant::now();
            if now >= deadline {
                self.memory_flipped.clear();
                self.memory_hide_at = None;
            } else if ui.ctx().input(|i| i.focused) {
                ui.ctx().request_repaint_after(deadline - now);
            }
        }

        let prev_diff = self.memory_diff;
        let mut restart = false;
        ui.horizontal_wrapped(|ui| {
            t::segmented(
                ui,
                &mut self.memory_diff,
                &[
                    (MemoryDifficulty::Easy, "Easy (4×3)"),
                    (MemoryDifficulty::Medium, "Medium (4×4)"),
                    (MemoryDifficulty::Hard, "Hard (6×4)"),
                ],
            );
            ui.add_space(8.0);
            if ui.button("New Game").clicked() {
                restart = true;
            }
        });
        if self.memory_diff != prev_diff || restart {
            self.start_memory_game();
        }

        let total_pairs = self.memory_cards.len() / 2;
        let matched_pairs = self.memory_cards.iter().filter(|c| c.matched).count() / 2;
        let all_matched = total_pairs > 0 && matched_pairs == total_pairs;
        let elapsed_secs = if let Some(s) = self.memory_finished_secs {
            s
        } else if let Some(started) = self.memory_started {
            if ui.ctx().input(|i| i.focused) {
                ui.ctx().request_repaint_after(Duration::from_millis(500));
            }
            started.elapsed().as_secs()
        } else {
            0
        };
        let best_moves = self
            .save
            .records
            .get(self.memory_diff.record_key())
            .copied()
            .unwrap_or(0);

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("Pairs  {matched_pairs}/{total_pairs}"))
                    .strong()
                    .color(t::text()),
            );
            ui.label(RichText::new("·").color(t::faint()));
            ui.label(
                RichText::new(format!("Moves  {}", self.memory_moves)).color(t::text()),
            );
            ui.label(RichText::new("·").color(t::faint()));
            ui.label(
                RichText::new(format!(
                    "Time  {:02}:{:02}",
                    elapsed_secs / 60,
                    elapsed_secs % 60
                ))
                .monospace()
                .color(t::muted()),
            );
            if best_moves > 0 {
                ui.label(RichText::new("·").color(t::faint()));
                ui.label(
                    RichText::new(format!("Best  {best_moves} moves")).color(t::accent()),
                );
            }
        });

        if all_matched {
            ui.add_space(10.0);
            t::card()
                .stroke(Stroke::new(1.2_f32, t::success()))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "Completed in {} moves ({:02}:{:02})!",
                                self.memory_moves,
                                elapsed_secs / 60,
                                elapsed_secs % 60
                            ))
                            .size(14.0)
                            .strong()
                            .color(t::success()),
                        );
                        ui.add_space(8.0);
                        if t::primary_button(ui, "Play Again").clicked() {
                            self.start_memory_game();
                        }
                    });
                });
        }

        ui.add_space(10.0);

        let (cols, rows) = self.memory_diff.grid();
        let gap = 8.0;
        let avail_w = ui.available_width().max(240.0);
        let avail_h = ui.available_height().max(260.0);
        let card_w = ((avail_w - gap * (cols as f32 - 1.0)) / cols as f32).clamp(64.0, 148.0);
        let card_h = ((avail_h - gap * (rows as f32 - 1.0) - 8.0) / rows as f32).clamp(74.0, 136.0);
        let icon_sz = (card_w.min(card_h) - 36.0).clamp(32.0, 76.0);

        let mut clicked_idx: Option<usize> = None;

        ScrollArea::vertical()
            .id_salt("memory_board")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for r in 0..rows {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for c in 0..cols {
                            let idx = r * cols + c;
                            let Some(card) = self.memory_cards.get(idx) else {
                                continue;
                            };
                            let face_up = card.matched || self.memory_flipped.contains(&idx);
                            let (fill, stroke) = if card.matched {
                                (
                                    t::success().gamma_multiply(0.14),
                                    Stroke::new(1.3_f32, t::success().gamma_multiply(0.65)),
                                )
                            } else if face_up {
                                (
                                    t::raised(),
                                    Stroke::new(1.3_f32, t::accent()),
                                )
                            } else {
                                (t::card_bg(), Stroke::new(1.0_f32, t::border()))
                            };

                            let (rect, resp) = ui.allocate_exact_size(
                                egui::vec2(card_w, card_h),
                                Sense::click(),
                            );
                            let hovered = resp.hovered() && !face_up;
                            ui.painter().rect(
                                rect,
                                CornerRadius::same(10),
                                if hovered { t::raised() } else { fill },
                                if hovered {
                                    Stroke::new(1.2_f32, t::accent())
                                } else {
                                    stroke
                                },
                                egui::StrokeKind::Inside,
                            );

                            if face_up {
                                if let Some(ore) = self.data.ores.get(card.ore_idx) {
                                    let inner = rect.shrink2(egui::vec2(6.0, 6.0));
                                    ui.allocate_new_ui(
                                        egui::UiBuilder::new().max_rect(inner),
                                        |ui| {
                                            ui.vertical_centered(|ui| {
                                                ui.add_space(
                                                    ((inner.height() - icon_sz - 18.0) * 0.5)
                                                        .max(0.0),
                                                );
                                                t::ore_icon_force(
                                                    ui,
                                                    &self.icons,
                                                    &ore.name,
                                                    icon_sz,
                                                );
                                                ui.add_space(4.0);
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&ore.name)
                                                            .size(11.0)
                                                            .strong()
                                                            .color(t::text()),
                                                    )
                                                    .truncate(),
                                                );
                                            });
                                        },
                                    );
                                }
                            } else {
                                ui.painter().text(
                                    rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    "?",
                                    egui::FontId::proportional(24.0),
                                    if hovered { t::accent() } else { t::faint() },
                                );
                            }

                            if resp.clicked() && !face_up {
                                clicked_idx = Some(idx);
                            }
                        }
                    });
                    if r + 1 < rows {
                        ui.add_space(gap);
                    }
                }
            });

        if let Some(idx) = clicked_idx {
            // If two mismatched cards were still showing, hide them immediately on next click
            if self.memory_hide_at.is_some() {
                self.memory_flipped.clear();
                self.memory_hide_at = None;
            }
            if self.memory_started.is_none() {
                self.memory_started = Some(Instant::now());
            }
            if !self.memory_flipped.contains(&idx) && self.memory_flipped.len() < 2 {
                self.memory_flipped.push(idx);
                if self.memory_flipped.len() == 2 {
                    self.memory_moves += 1;
                    let a = self.memory_flipped[0];
                    let b = self.memory_flipped[1];
                    if self.memory_cards[a].ore_idx == self.memory_cards[b].ore_idx {
                        self.memory_cards[a].matched = true;
                        self.memory_cards[b].matched = true;
                        self.memory_flipped.clear();
                        if self.memory_cards.iter().all(|c| c.matched) {
                            let secs = self
                                .memory_started
                                .map(|s| s.elapsed().as_secs())
                                .unwrap_or(0);
                            self.memory_finished_secs = Some(secs);
                            let key = self.memory_diff.record_key().to_owned();
                            let best = self.save.records.get(&key).copied().unwrap_or(0);
                            if best == 0 || self.memory_moves < best {
                                self.save.records.insert(key, self.memory_moves);
                            }
                            self.persist();
                        }
                    } else {
                        self.memory_hide_at = Some(Instant::now() + Duration::from_millis(750));
                        ui.ctx().request_repaint_after(Duration::from_millis(750));
                    }
                }
            }
        }
    }

    fn guesser_game(&mut self, ui: &mut Ui) {
        const MIN_RARITY: f64 = 10_000_000.0;
        const MAX_RARITY: f64 = 50_000_000_000.0;
        const MIN_LOG: f64 = 7.0; // log10(10M)
        let max_log: f64 = MAX_RARITY.log10(); // ~10.69897
        let log_span: f64 = max_log - MIN_LOG;

        if self.data.ores.is_empty() {
            ui.label(RichText::new("No ores loaded.").color(t::muted()));
            return;
        }
        if self.guesser_ore >= self.data.ores.len() {
            self.start_guesser_game();
        }
        // Ensure current ore is in 10M..=50B and has an image once icons are loaded
        if !self.guesser_revealed {
            let cur_ok = self.data.ores.get(self.guesser_ore).is_some_and(|o| {
                o.rarity >= MIN_RARITY
                    && o.rarity <= MAX_RARITY
                    && (self.icons.loaded() < 6 || self.icons.has_image(&o.name))
            });
            if !cur_ok {
                self.next_guesser_round();
            }
        }
        self.guesser_log = self.guesser_log.clamp(MIN_LOG, max_log);

        const MAX_ROUNDS: u32 = 5;
        let best = self.save.records.get("guesser").copied().unwrap_or(0);

        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("Round {} / {MAX_ROUNDS}", self.guesser_round))
                    .strong()
                    .color(t::text()),
            );
            ui.label(RichText::new("·").color(t::faint()));
            ui.label(
                RichText::new(format!("Score  {}", self.guesser_score))
                    .strong()
                    .color(t::accent()),
            );
            if best > 0 {
                ui.label(RichText::new("·").color(t::faint()));
                ui.label(
                    RichText::new(format!("Best  {best} / {}", MAX_ROUNDS as u64 * 1000))
                        .color(t::gold()),
                );
            }
            ui.add_space(8.0);
            if ui.button("New Session").clicked() {
                self.start_guesser_game();
            }
        });
        ui.add_space(10.0);

        let max_w = (ui.available_width() - 8.0).max(320.0);
        let ore = self.data.ores[self.guesser_ore].clone();
        let guessed_val = 10_f64.powf(self.guesser_log);

        ScrollArea::vertical()
            .id_salt("guesser-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(max_w);
                t::card().inner_margin(Margin::same(18)).show(ui, |ui| {
                    ui.set_width((max_w - 38.0).max(200.0));
                    ui.vertical_centered(|ui| {
                        t::ore_icon_force(ui, &self.icons, &ore.name, 104.0);
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(&ore.name)
                                .size(20.0)
                                .strong()
                                .color(t::text()),
                        );
                        ui.label(
                            RichText::new(format!("{} · {}", ore.world, ore.layer))
                                .size(13.0)
                                .color(t::muted()),
                        );
                        if self.guesser_revealed {
                            ui.add_space(6.0);
                            let tier = displayed_tier(&ore);
                            if !tier.is_empty() {
                                t::tier_badge(ui, tier, tier_color(tier));
                            }
                        }
                    });

                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("Slide to estimate this ore's rarity (10M – 50B, precision matters!):")
                            .size(13.0)
                            .color(t::muted()),
                    );
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Your guess:  {}", Self::rarity(guessed_val)))
                                .size(16.0)
                                .monospace()
                                .strong()
                                .color(t::accent()),
                        );
                    });
                    ui.add_space(6.0);

                    // Full-width logarithmic rarity slider (10M to 50B)
                    let slider_w = ui.available_width().max(160.0);
                    ui.spacing_mut().slider_width = (slider_w - 10.0).max(120.0);
                    ui.add_enabled(
                        !self.guesser_revealed,
                        egui::Slider::new(&mut self.guesser_log, MIN_LOG..=max_log)
                            .step_by(0.005)
                            .show_value(false),
                    );

                    // Scale ticks (10M to 50B)
                    let (tick_rect, _) =
                        ui.allocate_exact_size(egui::vec2(slider_w, 16.0), Sense::hover());
                    let ticks = [
                        (7.0_f64, "10M"),
                        (50_000_000.0_f64.log10(), "50M"),
                        (250_000_000.0_f64.log10(), "250M"),
                        (9.0_f64, "1B"),
                        (10.0_f64, "10B"),
                        (max_log, "50B"),
                    ];
                    for (logv, lbl) in ticks {
                        let frac = ((logv - MIN_LOG) / log_span) as f32;
                        let x = tick_rect.left() + frac * tick_rect.width();
                        let align = if logv <= MIN_LOG + 0.01 {
                            Align2::LEFT_CENTER
                        } else if logv >= max_log - 0.01 {
                            Align2::RIGHT_CENTER
                        } else {
                            Align2::CENTER_CENTER
                        };
                        ui.painter().text(
                            egui::pos2(x, tick_rect.center().y),
                            align,
                            lbl,
                            FontId::monospace(10.5),
                            t::faint(),
                        );
                    }

                    if self.guesser_revealed {
                        ui.add_space(12.0);
                        let actual_log = ore.rarity.clamp(MIN_RARITY, MAX_RARITY).log10();
                        let (bar_rect, _) =
                            ui.allocate_exact_size(egui::vec2(slider_w, 20.0), Sense::hover());
                        let p = ui.painter();
                        p.rect_filled(bar_rect, CornerRadius::same(6), t::sunken());
                        let gx = bar_rect.left()
                            + (((self.guesser_log - MIN_LOG) / log_span).clamp(0.0, 1.0) as f32)
                                * bar_rect.width();
                        let ax = bar_rect.left()
                            + (((actual_log - MIN_LOG) / log_span).clamp(0.0, 1.0) as f32)
                                * bar_rect.width();
                        // Highlight distance span between guess and actual
                        let span = Rect::from_min_max(
                            egui::pos2(gx.min(ax), bar_rect.top() + 5.0),
                            egui::pos2(gx.max(ax), bar_rect.bottom() - 5.0),
                        );
                        p.rect_filled(span, CornerRadius::same(3), t::accent().gamma_multiply(0.35));
                        // Guess marker (accent) & Actual marker (success)
                        p.circle_filled(egui::pos2(gx, bar_rect.center().y), 6.0, t::accent());
                        p.circle_filled(egui::pos2(ax, bar_rect.center().y), 7.0, t::success());

                        ui.add_space(8.0);
                        let pts_color = if self.guesser_last_pts >= 800 {
                            t::success()
                        } else if self.guesser_last_pts >= 450 {
                            t::gold()
                        } else {
                            t::danger()
                        };
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!("Actual rarity:  {}", Self::rarity(ore.rarity)))
                                    .size(15.0)
                                    .monospace()
                                    .strong()
                                    .color(t::success()),
                            );
                            ui.label(RichText::new("·").color(t::faint()));
                            ui.label(
                                RichText::new(format!("+{} pts", self.guesser_last_pts))
                                    .size(15.0)
                                    .strong()
                                    .color(pts_color),
                            );
                        });
                    }

                    ui.add_space(14.0);
                    ui.horizontal_wrapped(|ui| {
                        if !self.guesser_revealed {
                            if t::primary_button(ui, "Lock In Guess").clicked() {
                                let actual_log = ore.rarity.clamp(MIN_RARITY, MAX_RARITY).log10();
                                let diff = (self.guesser_log - actual_log).abs();
                                // Strict precision curve: <=0.03 log diff = 1000 pts, >=0.85 log diff = 0 pts
                                let norm = ((diff - 0.03).max(0.0) / 0.82).min(1.0);
                                let pts = (1000.0 * (1.0 - norm).powf(1.8)).round() as u64;
                                self.guesser_last_pts = pts;
                                self.guesser_score += pts;
                                self.guesser_revealed = true;
                                if self.guesser_round >= MAX_ROUNDS {
                                    self.guesser_finished = true;
                                    let prev = self.save.records.get("guesser").copied().unwrap_or(0);
                                    if self.guesser_score > prev {
                                        self.save.records.insert("guesser".into(), self.guesser_score);
                                        self.persist();
                                    }
                                }
                            }
                        } else if self.guesser_finished {
                            ui.label(
                                RichText::new(format!(
                                    "Session complete! Final score: {} / {}",
                                    self.guesser_score,
                                    MAX_ROUNDS as u64 * 1000
                                ))
                                .size(14.0)
                                .strong()
                                .color(t::gold()),
                            );
                            ui.add_space(8.0);
                            if t::primary_button(ui, "Play Again").clicked() {
                                self.start_guesser_game();
                            }
                        } else if t::primary_button(ui, "Next Ore  ▶").clicked() {
                            self.guesser_round += 1;
                            self.next_guesser_round();
                        }
                    });
                });
            });
    }

    // ------------------------------------------------------------------
    // Paramètres
    // ------------------------------------------------------------------

    fn customization(&mut self, ui: &mut Ui) {
        t::header(
            ui,
            "Customization",
            "App themes, custom fonts, image performance, workbook (.xlsx), and wiki icons.",
        );
        let ctx = ui.ctx().clone();
        ScrollArea::vertical()
            .id_salt("customization")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 8.0).max(320.0));
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "App Theme");
                    ui.horizontal_wrapped(|ui| {
                        let current_id = t::palette().id;
                        for th in &t::APP_THEMES {
                            let active = current_id == th.id;
                            let btn = egui::Button::new(
                                RichText::new(th.label).size(13.0).color(if active {
                                    Color32::from_rgb(16, 18, 22)
                                } else {
                                    th.text
                                }),
                            )
                            .fill(if active { th.accent } else { th.card })
                            .stroke(Stroke::new(
                                if active { 1.5_f32 } else { 1.0_f32 },
                                if active { th.accent } else { th.border },
                            ))
                            .corner_radius(CornerRadius::same(8));
                            if ui.add(btn).clicked() && !active {
                                t::set_app_theme(th.id);
                                t::apply(&ctx);
                                self.save.app_theme = th.id.to_owned();
                                self.persist();
                            }
                        }
                    });
                });
                ui.add_space(10.0);
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Font");
                    ui.label(
                        RichText::new("Customize the interface font or load any .ttf / .otf file.")
                            .size(12.5)
                            .color(t::muted()),
                    );
                    ui.add_space(8.0);
                    let current_font = if self.save.app_font.is_empty() {
                        "default".to_owned()
                    } else {
                        self.save.app_font.clone()
                    };
                    let presets = t::available_system_fonts();
                    ui.horizontal_wrapped(|ui| {
                        for (spec, label) in &presets {
                            let active = current_font == *spec;
                            let btn = egui::Button::new(
                                RichText::new(label).size(13.0).color(if active {
                                    Color32::from_rgb(16, 18, 22)
                                } else {
                                    t::text()
                                }),
                            )
                            .fill(if active { t::accent() } else { t::raised() })
                            .corner_radius(CornerRadius::same(7));
                            if ui.add(btn).clicked() && !active {
                                self.save.app_font = spec.clone();
                                t::apply_font(&ctx, spec);
                                self.persist();
                            }
                        }
                        if ui
                            .add_enabled(
                                !self.picker_open,
                                egui::Button::new("Choose .ttf / .otf…"),
                            )
                            .clicked()
                        {
                            self.open_font_picker(&ctx);
                        }
                    });
                    if current_font != "default"
                        && current_font != "monospace"
                        && !presets.iter().any(|(s, _)| *s == current_font)
                    {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!("Custom font: {current_font}"))
                                .size(11.5)
                                .monospace()
                                .color(t::muted()),
                        );
                    }
                });
                ui.add_space(10.0);
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Images & Performance");
                    ui.label(
                        RichText::new(
                            "Choose how block images and animated GIFs are displayed.",
                        )
                        .size(12.5)
                        .color(t::muted()),
                    );
                    ui.add_space(8.0);
                    let mut mode = match self.save.image_mode.as_str() {
                        "none" => "none",
                        "static" => "static",
                        _ => "classic",
                    };
                    if t::segmented(
                        ui,
                        &mut mode,
                        &[
                            ("classic", "Classic (Animated GIFs)"),
                            ("static", "Static GIFs"),
                            ("none", "No Images (Fastest)"),
                        ],
                    ) {
                        self.save.image_mode = mode.to_owned();
                        t::set_images_enabled(mode != "none");
                        if mode == "none" {
                            self.image_frames.clear();
                            self.image_texture = None;
                            self.image_status.clear();
                        } else if mode == "static" && !self.image_frames.is_empty() {
                            self.image_frame = 0;
                            let frame = &self.image_frames[0];
                            if let Some(tex) = &mut self.image_texture {
                                tex.set(
                                    egui::ColorImage::from_rgba_unmultiplied(
                                        frame.size,
                                        &frame.rgba,
                                    ),
                                    Default::default(),
                                );
                            }
                        }
                        self.persist();
                    }
                });
                ui.add_space(10.0);
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Workbook (.xlsx)");
                    ui.label(
                        RichText::new(if self.data.source.is_empty() {
                            "(no workbook loaded)"
                        } else {
                            &self.data.source
                        })
                        .monospace()
                        .color(t::text()),
                    );
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add_enabled(!self.picker_open, egui::Button::new("Choose .xlsx…"))
                            .clicked()
                        {
                            self.open_workbook_picker(&ctx);
                        }
                        if ui.button("Reload Workbook").clicked() {
                            self.reload_workbook(&ctx);
                        }
                        if ui.button("Use Bundled Default").clicked() {
                            if let Some(default_path) = discover_default_workbook() {
                                self.load_workbook_from(&ctx, default_path);
                            } else {
                                self.note = format!(
                                    "No default workbook found in data/ or {}.",
                                    config_dir().display()
                                );
                            }
                        }
                    });
                    if !self.note.is_empty() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(&self.note).color(t::muted()));
                    }
                });
                ui.add_space(10.0);
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Wiki Icons");
                    ui.label(
                        RichText::new(format!(
                            "{} / {} loaded · {} not found",
                            self.icons.loaded(),
                            self.icons.total(),
                            self.icons.failed()
                        ))
                        .color(t::text()),
                    );
                    let icons_cache = dirs::cache_dir()
                        .unwrap_or_else(|| PathBuf::from("."))
                        .join("rex-reincarnated")
                        .join("icons");
                    ui.label(
                        RichText::new(format!(
                            "Source: rex-reincarnated.fandom.com · cached in {}",
                            icons_cache.display()
                        ))
                        .size(12.0)
                        .color(t::muted()),
                    );
                    ui.add_space(8.0);
                    if ui.button("Redownload Icons").clicked() {
                        let jobs = Self::icon_jobs(&self.data, &self.save);
                        self.icons.reload_all(&ctx, jobs);
                    }
                });
            });
    }

    fn settings(&mut self, ui: &mut Ui) {
        t::header(
            ui,
            "Settings",
            "Cloud account & sync, Discord Tracker, updates, backups, and data reset.",
        );
        let ctx = ui.ctx().clone();
        ScrollArea::vertical()
            .id_salt("settings")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 8.0).max(320.0));
                self.social_account_card(ui, &ctx);
                ui.add_space(10.0);
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Updates");
                    ui.label(
                        RichText::new(format!("Current version: v{}", updater::CURRENT_VERSION))
                            .color(t::text()),
                    );
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        let check_label = if self.update_busy {
                            "Working…"
                        } else {
                            "Check for Updates"
                        };
                        if ui
                            .add_enabled(!self.update_busy, egui::Button::new(check_label))
                            .clicked()
                        {
                            self.check_for_updates(&ctx);
                        }
                        if let Some(info) = self.update_available.clone() {
                            if ui
                                .add_enabled(
                                    !self.update_busy,
                                    egui::Button::new(
                                        RichText::new(format!("Update to {}", info.tag))
                                            .strong()
                                            .color(Color32::from_rgb(16, 18, 22)),
                                    )
                                    .fill(t::accent()),
                                )
                                .clicked()
                            {
                                self.install_update(&ctx);
                            }
                            if !info.html_url.is_empty() {
                                ui.hyperlink_to("Release notes", &info.html_url);
                            }
                        }
                    });
                    if !self.update_status.is_empty() {
                        ui.add_space(6.0);
                        let color = if self.update_error {
                            t::danger()
                        } else if self.update_available.is_some() {
                            t::success()
                        } else {
                            t::muted()
                        };
                        ui.label(RichText::new(&self.update_status).size(12.5).color(color));
                    }
                });
                ui.add_space(10.0);
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Discord Tracker");
                    ui.label(
                        RichText::new(
                            "Automatically check off blocks in Collection from your Discord tracker channel.",
                        )
                        .size(12.5)
                        .color(t::muted()),
                    );
                    ui.add_space(8.0);
                    let mut changed = false;
                    let mut reset_cursor = false;
                    egui::Grid::new("discord-settings-grid")
                        .num_columns(2)
                        .spacing([12.0, 8.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("Bot Token").color(t::muted()));
                            ui.horizontal(|ui| {
                                let res = ui.add(
                                    egui::TextEdit::singleline(&mut self.save.discord_bot_token)
                                        .password(!self.discord_show_token)
                                        .desired_width(340.0)
                                        .hint_text("Paste Discord bot token…"),
                                );
                                if res.changed() {
                                    changed = true;
                                }
                                let toggle_label = if self.discord_show_token {
                                    "Hide"
                                } else {
                                    "Show"
                                };
                                if ui.button(toggle_label).clicked() {
                                    self.discord_show_token = !self.discord_show_token;
                                }
                            });
                            ui.end_row();

                            ui.label(RichText::new("Channel ID").color(t::muted()));
                            let ch_res = ui.add(
                                egui::TextEdit::singleline(&mut self.save.discord_channel_id)
                                    .desired_width(240.0)
                                    .hint_text("e.g. 1234567890123456789"),
                            );
                            if ch_res.changed() {
                                changed = true;
                                reset_cursor = true;
                            }
                            ui.end_row();

                            ui.label(RichText::new("Old Tracks Channel ID").color(t::muted()));
                            let old_ch_res = ui.add(
                                egui::TextEdit::singleline(&mut self.save.discord_old_channel_id)
                                    .desired_width(240.0)
                                    .hint_text("Optional #old-tracker-<username> ID"),
                            );
                            if old_ch_res.changed() {
                                changed = true;
                            }
                            ui.end_row();

                            ui.label(RichText::new("Roblox Username").color(t::muted()));
                            let pl_res = ui.add(
                                egui::TextEdit::singleline(&mut self.save.discord_player_name)
                                    .desired_width(240.0)
                                    .hint_text("e.g. gregosinges (leave empty for all)"),
                            );
                            if pl_res.changed() {
                                changed = true;
                                reset_cursor = true;
                            }
                            ui.end_row();
                        });
                    ui.add_space(8.0);
                    let prev_auto = self.save.discord_auto_sync;
                    let prev_interval = self.save.discord_sync_interval_secs;
                    let prev_notif = self.save.discord_notifications;
                    let prev_sound = self.save.sound_alerts;
                    if self.save.discord_sync_interval_secs == 0 {
                        self.save.discord_sync_interval_secs = 20;
                    }
                    let auto_lbl = format!(
                        "Auto-sync (every {}s)",
                        self.save.discord_sync_interval_secs
                    );
                    ui.horizontal_wrapped(|ui| {
                        t::toggle_chip(
                            ui,
                            &mut self.save.discord_auto_sync,
                            &auto_lbl,
                        );
                        t::toggle_chip(
                            ui,
                            &mut self.save.discord_notifications,
                            "Desktop notifications",
                        );
                        t::toggle_chip(
                            ui,
                            &mut self.save.sound_alerts,
                            "🔊 Sound alerts (Globals & Wishlist)",
                        );
                        let can_sync = self.discord_configured() && !self.discord_syncing;
                        let can_sync_old =
                            self.discord_old_channel_configured() && !self.discord_syncing;
                        if ui
                            .add_enabled(can_sync, egui::Button::new("Sync Now"))
                            .clicked()
                        {
                            self.start_discord_sync(&ctx, discord::SyncMode::Incremental);
                        }
                        if ui
                            .add_enabled(can_sync, egui::Button::new("Sync Full History"))
                            .clicked()
                        {
                            self.start_discord_sync(&ctx, discord::SyncMode::FullHistory);
                        }
                        if ui
                            .add_enabled(can_sync_old, egui::Button::new("Sync Old Tracks"))
                            .clicked()
                        {
                            self.start_discord_sync(&ctx, discord::SyncMode::OldTracksOnly);
                        }
                    });
                    if self.save.discord_auto_sync {
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("Auto-sync interval:")
                                    .size(12.0)
                                    .color(t::muted()),
                            );
                            ui.add(
                                egui::Slider::new(
                                    &mut self.save.discord_sync_interval_secs,
                                    5..=300,
                                )
                                .suffix("s"),
                            );
                            for preset in [10_u64, 20, 30, 60, 120] {
                                let sel = self.save.discord_sync_interval_secs == preset;
                                if ui
                                    .selectable_label(sel, format!("{preset}s"))
                                    .clicked()
                                {
                                    self.save.discord_sync_interval_secs = preset;
                                }
                            }
                        });
                    }
                    if self.save.sound_alerts {
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("Custom sound (.wav/.oga, optional):")
                                    .size(12.0)
                                    .color(t::muted()),
                            );
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut self.save.custom_sound_path)
                                        .desired_width(240.0)
                                        .hint_text("Leave empty for built-in chime"),
                                )
                                .changed()
                            {
                                changed = true;
                            }
                            if ui.small_button("🔊 Test Sound").clicked() {
                                discord::play_alert_sound(&self.save.custom_sound_path, true);
                            }
                        });
                    }
                    if self.save.discord_auto_sync != prev_auto
                        || self.save.discord_sync_interval_secs != prev_interval
                    {
                        changed = true;
                        if self.save.discord_auto_sync {
                            self.discord_next_sync = Instant::now()
                                + Duration::from_secs(
                                    self.save.discord_sync_interval_secs.clamp(5, 300),
                                );
                        }
                    }
                    if self.save.discord_notifications != prev_notif
                        || self.save.sound_alerts != prev_sound
                    {
                        changed = true;
                    }
                    if changed {
                        if reset_cursor {
                            self.save.discord_last_message_id.clear();
                        }
                        self.persist();
                    }
                    if !self.discord_status.is_empty() {
                        ui.add_space(6.0);
                        let color = if self.discord_error {
                            t::danger()
                        } else {
                            t::muted()
                        };
                        ui.label(RichText::new(&self.discord_status).size(12.5).color(color));
                    }
                    ui.add_space(6.0);
                    egui::CollapsingHeader::new(
                        RichText::new("How to set up").size(12.0).color(t::faint()),
                    )
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(
                                "1. Open discord.com/developers/applications → New Application → Bot.\n\
                                 2. Enable \"Message Content Intent\" under Privileged Gateway Intents and copy the Bot Token.\n\
                                 3. Under OAuth2 → URL Generator, select scope \"bot\" with permissions \"View Channels\" & \"Read Message History\", then invite it to your server.\n\
                                 4. Right-click your tracker channel in Discord (Developer Mode enabled) → Copy Channel ID.",
                            )
                            .size(12.0)
                            .color(t::muted()),
                        );
                    });
                });
                ui.add_space(10.0);
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Backup & Restore");
                    ui.label(
                        RichText::new(
                            "Export or import your collection, variants, wishlist, Discord drops, and settings.",
                        )
                        .size(12.0)
                        .color(t::muted()),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(!self.picker_open, egui::Button::new("Export Save…"))
                            .clicked()
                        {
                            self.open_export_save_picker(&ctx);
                        }
                        if ui
                            .add_enabled(!self.picker_open, egui::Button::new("Import Save…"))
                            .clicked()
                        {
                            self.open_import_save_picker(&ctx);
                        }
                    });
                    if !self.backup_status.is_empty() {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(&self.backup_status)
                                .size(12.0)
                                .color(t::muted()),
                        );
                    }
                });
                ui.add_space(10.0);
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Reset & Danger Zone");
                    ui.horizontal_wrapped(|ui| {
                        if t::danger_button(ui, "Reset Mini-Game Records").clicked() {
                            self.confirm_records = true;
                        }
                        if t::danger_button(ui, "ERASE ALL DATA").clicked() {
                            self.erase_all_step = 1;
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!("Auto-saved to {}", self.save_path.display()))
                            .size(12.0)
                            .color(t::faint()),
                    );
                });
            });
    }

    fn admin_panel(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        t::header(
            ui,
            "🛡 Admin Panel",
            "Restricted to @gregvreg — Import historical .har tracks into Discord #old-tracks",
        );
        ui.add_space(12.0);

        if !self.is_admin() {
            t::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("Access denied: this panel is reserved for @gregvreg.")
                        .size(13.5)
                        .strong()
                        .color(t::danger()),
                );
            });
            return;
        }

        ScrollArea::vertical()
            .id_salt("admin-panel")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Discord Bot & Destination");

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Bot Token")
                                .size(13.0)
                                .color(t::muted()),
                        );
                        ui.add_space(16.0);
                        ui.add_enabled(
                            !self.admin_running,
                            egui::TextEdit::singleline(&mut self.admin_bot_token)
                                .password(!self.admin_show_token)
                                .desired_width(320.0)
                                .hint_text("Discord Bot Token…"),
                        );
                        if ui
                            .button(if self.admin_show_token { "Hide" } else { "Show" })
                            .clicked()
                        {
                            self.admin_show_token = !self.admin_show_token;
                        }
                        if !self.save.discord_bot_token.is_empty()
                            && self.admin_bot_token != self.save.discord_bot_token
                            && ui.button("Use Settings Token").clicked()
                        {
                            self.admin_bot_token = self.save.discord_bot_token.clone();
                        }
                    });

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("#old-tracks ID")
                                .size(13.0)
                                .color(t::muted()),
                        );
                        let resp = ui.add_enabled(
                            !self.admin_running,
                            egui::TextEdit::singleline(&mut self.save.admin_old_tracks_channel_id)
                                .desired_width(240.0)
                                .hint_text("Numeric Discord Channel ID…"),
                        );
                        if resp.changed() {
                            self.persist();
                        }
                    });
                });

                ui.add_space(10.0);

                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "HAR File & Roblox Player");

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(".har File")
                                .size(13.0)
                                .color(t::muted()),
                        );
                        ui.add_space(22.0);
                        ui.add_enabled(
                            !self.admin_running,
                            egui::TextEdit::singleline(&mut self.admin_har_path)
                                .desired_width(340.0)
                                .hint_text("Select a Discord search .har file…"),
                        );
                        if ui
                            .add_enabled(
                                !self.admin_running && !self.picker_open,
                                egui::Button::new("Browse .har…"),
                            )
                            .clicked()
                        {
                            self.open_admin_har_picker(&ctx);
                        }
                    });

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Roblox User")
                                .size(13.0)
                                .color(t::muted()),
                        );
                        ui.add_space(4.0);
                        ui.add_enabled(
                            !self.admin_running,
                            egui::TextEdit::singleline(&mut self.admin_roblox_user)
                                .desired_width(240.0)
                                .hint_text("e.g. gregosinges (empty = all players)"),
                        );
                    });

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Before Date")
                                .size(13.0)
                                .color(t::muted()),
                        );
                        ui.add_space(4.0);
                        ui.add_enabled(
                            !self.admin_running,
                            egui::TextEdit::singleline(&mut self.admin_before_date)
                                .desired_width(160.0)
                                .hint_text("Optional YYYY-MM-DD"),
                        );
                        ui.label(
                            RichText::new("Optional cutoff so you don't overlap live tracks")
                                .size(11.5)
                                .color(t::faint()),
                        );
                    });

                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        let has_har = !self.admin_har_path.trim().is_empty();
                        let can_send = !self.admin_running
                            && has_har
                            && !self.admin_bot_token.trim().is_empty()
                            && !self.save.admin_old_tracks_channel_id.trim().is_empty();

                        if ui
                            .add_enabled(
                                !self.admin_running && has_har,
                                egui::Button::new("🔍 Analyze .har"),
                            )
                            .clicked()
                        {
                            self.refresh_admin_har_preview();
                        }

                        if ui
                            .add_enabled(
                                can_send,
                                egui::Button::new(
                                    RichText::new("🚀 Send to #old-tracks")
                                        .strong()
                                        .color(Color32::from_rgb(16, 20, 28)),
                                )
                                .fill(t::accent()),
                            )
                            .clicked()
                        {
                            self.admin_running = true;
                            self.admin_error = false;
                            self.admin_progress = (0, 0);
                            self.admin_last_label.clear();
                            self.admin_status = "Starting import…".into();
                            self.admin_cancel =
                                Arc::new(std::sync::atomic::AtomicBool::new(false));
                            discord::spawn_har_repost(
                                self.admin_bot_token.clone(),
                                self.save.admin_old_tracks_channel_id.clone(),
                                self.admin_har_path.clone(),
                                self.admin_roblox_user.clone(),
                                self.admin_before_date.clone(),
                                Arc::clone(&self.admin_cancel),
                                self.admin_tx.clone(),
                                ctx.clone(),
                            );
                        }

                        if self.admin_running && t::danger_button(ui, "⏹ Stop").clicked() {
                            self.admin_cancel
                                .store(true, std::sync::atomic::Ordering::Relaxed);
                            self.admin_status = "Stopping after current message…".into();
                        }
                    });
                });

                if self.admin_running || !self.admin_status.is_empty() || self.admin_preview.is_some()
                {
                    ui.add_space(10.0);
                    t::card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        t::section(ui, "Status & Preview");

                        if !self.admin_status.is_empty() {
                            let col = if self.admin_error {
                                t::danger()
                            } else if self.admin_running {
                                t::accent()
                            } else {
                                t::success()
                            };
                            ui.label(RichText::new(&self.admin_status).size(13.0).color(col));
                        }

                        if self.admin_running && self.admin_progress.1 > 0 {
                            ui.add_space(6.0);
                            let (sent, total) = self.admin_progress;
                            let frac = (sent as f32 / total as f32).clamp(0.0, 1.0);
                            ui.add(
                                egui::ProgressBar::new(frac)
                                    .text(format!("{sent} / {total}"))
                                    .animate(true),
                            );
                            if !self.admin_last_label.is_empty() {
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!("Last: {}", self.admin_last_label))
                                        .size(11.5)
                                        .color(t::muted()),
                                );
                            }
                        }

                        if let Some(prev) = &self.admin_preview {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(format!(
                                    "Total in .har: {} · Matching filter: {} · Range: {} -> {}",
                                    prev.total_in_har,
                                    prev.matched,
                                    prev.oldest_date,
                                    prev.newest_date
                                ))
                                .size(12.5)
                                .strong()
                                .color(t::text()),
                            );
                            if !prev.samples.is_empty() {
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new("First matching tracks:")
                                        .size(11.5)
                                        .color(t::muted()),
                                );
                                for s in &prev.samples {
                                    ui.label(
                                        RichText::new(format!("  • {s}"))
                                            .size(11.5)
                                            .color(t::faint()),
                                    );
                                }
                            }
                        }
                    });
                }
            });
    }

    pub(super) fn load_workbook_from(&mut self, ctx: &egui::Context, p: PathBuf) {
        self.spawn_workbook_load(ctx, p);
    }

    fn reload_workbook(&mut self, ctx: &egui::Context) {
        let Some(p) = discover(&self.save) else {
            self.note = "No workbook found.".into();
            return;
        };
        self.load_workbook_from(ctx, p);
    }
}
