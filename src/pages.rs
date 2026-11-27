//! Interface : navigation et pages.

use super::icons::{IconJob, Icons};
use super::theme::{self as t, Row};
use super::*;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Rect, Response,
    RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

const PAGES: [(Page, &str); 6] = [
    (Page::Encyclopedia, "Encyclopédie"),
    (Page::Completionist, "Collection"),
    (Page::Profile, "Profil & badges"),
    (Page::Games, "Mini-jeux"),
    (Page::Inventory, "Inventaire"),
    (Page::Settings, "Paramètres"),
];

#[derive(Default)]
struct DetailActions {
    apply_wiki_url: bool,
    apply_custom_image: bool,
}

fn nav_item(ui: &mut Ui, selected: bool, label: &str) -> Response {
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
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn filter_combo(ui: &mut Ui, id: &str, prefix: &str, value: &mut String, options: &[String]) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(format!("{prefix} · {value}"))
        .width(170.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(value, "Tous".into(), "Tous");
            for option in options {
                ui.selectable_value(value, option.clone(), option);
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
        "Rareté ↑" => "Moins rares",
        "A → Z" => "Alphabétique",
        _ => "Plus rares",
    }
}

fn note_label(ui: &mut Ui, note: &str) {
    if note.is_empty() {
        return;
    }
    let color = if note.starts_with("Bonne") {
        t::success()
    } else if note.starts_with("Raté") {
        t::danger()
    } else if note.contains("Drop rare") {
        t::gold()
    } else {
        t::muted()
    };
    ui.label(RichText::new(note).color(color));
}

/// Nombre de colonnes et largeur d'une colonne pour une grille.
fn grid(avail: f32, min_col: f32, gap: f32) -> (usize, f32) {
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

fn choice_button(ui: &mut Ui, icons: &Icons, name: &str, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    p.rect_filled(
        rect,
        CornerRadius::same(8),
        if resp.hovered() { t::hover() } else { t::raised() },
    );
    p.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0f32, t::border()),
        egui::StrokeKind::Inside,
    );
    let icon = Rect::from_min_size(
        egui::pos2(rect.left() + 12.0, rect.center().y - 18.0),
        Vec2::splat(36.0),
    );
    t::paint_icon(ui, icons, name, icon);
    let g = t::truncated(
        ui,
        name,
        FontId::proportional(15.0),
        t::text(),
        rect.right() - icon.right() - 24.0,
    );
    let h = g.size().y;
    ui.painter().galley(
        egui::pos2(icon.right() + 12.0, rect.center().y - h / 2.0),
        g,
        t::text(),
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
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
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(
                            RichText::new("REx Companion")
                                .size(16.0)
                                .strong()
                                .color(t::text()),
                        );
                        ui.label(RichText::new("Reincarnated").size(12.0).color(t::muted()));
                    });
                });
                ui.add_space(24.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                for (page, label) in PAGES {
                    if nav_item(ui, self.page == page, label).clicked() {
                        self.page = page;
                        self.note.clear();
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let (loaded, failed, total) =
                        (self.icons.loaded(), self.icons.failed(), self.icons.total());
                    let icon_text = if loaded + failed < total {
                        format!("Icônes : {loaded} / {total}…")
                    } else {
                        format!("{loaded} icônes du wiki")
                    };
                    ui.label(RichText::new(icon_text).size(11.5).color(t::faint()));
                    ui.label(
                        RichText::new(format!(
                            "{} minerais · {} mondes",
                            self.data.ores.len(),
                            worlds(&self.data).len()
                        ))
                        .size(11.5)
                        .color(t::faint()),
                    );
                    ui.add_space(6.0);
                    let display_name = if self.save.profile_name.trim().is_empty() {
                        "Explorateur"
                    } else {
                        self.save.profile_name.trim()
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
                                        RichText::new(display_name)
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
                    .inner_margin(Margin::symmetric(28, 22)),
            )
            .show(ctx, |ui| match self.page {
                Page::Encyclopedia => self.encyclopedia(ui),
                Page::Completionist => self.completionist(ui),
                Page::Profile => self.profile(ui),
                Page::Games => self.games(ui),
                Page::Inventory => self.inventory(ui),
                Page::Settings => self.settings(ui),
            });
        self.modals(ctx);
        if self.auto && self.page == Page::Games && self.game == Game::Mining {
            self.mine();
            ctx.request_repaint_after(Duration::from_millis(240));
        }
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
                        if t::danger_button(ui, "Réinitialiser").clicked() {
                            accepted = true;
                        }
                        if ui.button("Annuler").clicked() {
                            cancelled = true;
                        }
                    });
                });
            (accepted, cancelled || modal.should_close())
        };
        if self.confirm_inventory {
            let (ok, close) = confirm(
                ctx,
                "confirm-inventory",
                "Réinitialiser l’inventaire ?",
                "L’inventaire, le nombre de tirages et l’historique des drops seront supprimés.",
            );
            if ok {
                self.save.inventory.clear();
                self.save.drops.clear();
                self.save.rolls = 0;
                self.last_drop = None;
                self.persist();
            }
            if ok || close {
                self.confirm_inventory = false;
            }
        }
        if self.confirm_records {
            let (ok, close) = confirm(
                ctx,
                "confirm-records",
                "Réinitialiser les records ?",
                "Tous les records des mini-jeux seront supprimés.",
            );
            if ok {
                self.save.records.clear();
                self.persist();
            }
            if ok || close {
                self.confirm_records = false;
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
            let earned_layers: Vec<(String, String)> = layers(&self.data, "Tous")
                .into_iter()
                .filter(|(w, l)| {
                    let (d, tt) =
                        progress(&self.data.ores, &self.save.completed, Some(w), Some(l));
                    tt > 0 && d == tt
                })
                .collect();
            let display_name = if self.save.profile_name.trim().is_empty() {
                "Explorateur"
            } else {
                self.save.profile_name.trim()
            }
            .to_owned();
            let avatar_tex = if let Some(ore_name) = self.save.profile_avatar.strip_prefix("ore:") {
                self.icons.get(ore_name).cloned()
            } else {
                self.avatar_texture.clone()
            };
            let rank = if earned_worlds.len() == world_list.len() && !world_list.is_empty() {
                "Complétionniste"
            } else if !earned_worlds.is_empty() {
                "Maître de monde"
            } else if !earned_layers.is_empty() {
                "Collectionneur"
            } else {
                "Mineur"
            };

            let mut close_modal = false;
            let modal = egui::Modal::new(egui::Id::new("share-profile-card"))
                .frame(t::card().inner_margin(Margin::same(20)))
                .show(ctx, |ui| {
                    ui.set_width(500.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Carte de profil à partager")
                                .size(17.0)
                                .strong()
                                .color(t::text()),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Fermer").clicked() {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(10.0);

                    // Carte exportable (cette Frame exacte est capturée en image)
                    let card_resp = Frame::new()
                        .fill(ptheme.card_tint)
                        .stroke(Stroke::new(1.5_f32, ptheme.border))
                        .corner_radius(CornerRadius::same(14))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let w = ui.available_width();
                            let (brect, _) =
                                ui.allocate_exact_size(egui::vec2(w, 64.0), Sense::hover());
                            let top_rect = Rect::from_min_max(
                                brect.min,
                                egui::pos2(brect.right(), brect.center().y),
                            );
                            let bot_rect = Rect::from_min_max(
                                egui::pos2(brect.left(), brect.center().y),
                                brect.max,
                            );
                            ui.painter().rect_filled(
                                top_rect,
                                CornerRadius {
                                    nw: 14,
                                    ne: 14,
                                    sw: 0,
                                    se: 0,
                                },
                                ptheme.banner_top,
                            );
                            ui.painter()
                                .rect_filled(bot_rect, CornerRadius::ZERO, ptheme.banner_bottom);
                            ui.painter().text(
                                egui::pos2(brect.right() - 14.0, brect.center().y),
                                Align2::RIGHT_CENTER,
                                format!("Thème · {}", ptheme.label),
                                FontId::proportional(11.0),
                                Color32::WHITE.gamma_multiply(0.65),
                            );

                            Frame::new()
                                .inner_margin(Margin::symmetric(18, 14))
                                .show(ui, |ui| {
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
                                                ui.label(
                                                    RichText::new(&display_name)
                                                        .size(20.0)
                                                        .strong()
                                                        .color(Color32::from_rgb(238, 240, 245)),
                                                );
                                                Frame::new()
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
                                                    });
                                            });
                                            let pct = (ratio(done, total) * 100.0).round() as usize;
                                            ui.label(
                                                RichText::new(format!(
                                                    "{done}/{total} blocs ({pct}%) · {} monde(s) · {} couche(s)",
                                                    earned_worlds.len(),
                                                    earned_layers.len()
                                                ))
                                                .size(12.0)
                                                .color(Color32::from_rgb(176, 182, 194)),
                                            );
                                        });
                                    });

                                    ui.add_space(10.0);
                                    // Badges sur la carte
                                    Frame::new()
                                        .fill(Color32::from_rgb(14, 16, 21))
                                        .stroke(Stroke::new(
                                            1.0_f32,
                                            ptheme.border.gamma_multiply(0.55),
                                        ))
                                        .corner_radius(CornerRadius::same(8))
                                        .inner_margin(Margin::symmetric(10, 8))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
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
                                                    RichText::new("Aucun badge débloqué pour l'instant")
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
                                                    for (w, l) in earned_layers.iter().take(18) {
                                                        let (r, _) = ui.allocate_exact_size(
                                                            Vec2::splat(22.0),
                                                            Sense::hover(),
                                                        );
                                                        badges::paint_layer_badge(
                                                            ui, r, w, l, true,
                                                        );
                                                    }
                                                    if earned_layers.len() > 18 {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "+{}",
                                                                earned_layers.len() - 18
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

                                    // Blocs préférés sur la carte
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
                                                ui.set_width(ui.available_width());
                                                ui.label(
                                                    RichText::new("BLOCS PRÉFÉRÉS")
                                                        .size(10.5)
                                                        .strong()
                                                        .color(ptheme.accent),
                                                );
                                                ui.add_space(4.0);
                                                ui.horizontal_wrapped(|ui| {
                                                    ui.spacing_mut().item_spacing =
                                                        egui::vec2(8.0, 6.0);
                                                    for ore_name in &self.save.favorite_ores {
                                                        let tier = self
                                                            .data
                                                            .ores
                                                            .iter()
                                                            .find(|o| &o.name == ore_name)
                                                            .map(|o| displayed_tier(o))
                                                            .unwrap_or("");
                                                        Frame::new()
                                                            .fill(Color32::from_rgb(24, 27, 34))
                                                            .stroke(Stroke::new(
                                                                1.0_f32,
                                                                tier_color(tier)
                                                                    .gamma_multiply(0.45),
                                                            ))
                                                            .corner_radius(CornerRadius::same(7))
                                                            .inner_margin(Margin::symmetric(8, 5))
                                                            .show(ui, |ui| {
                                                                ui.horizontal(|ui| {
                                                                    t::ore_icon(
                                                                        ui,
                                                                        &self.icons,
                                                                        ore_name,
                                                                        20.0,
                                                                    );
                                                                    ui.label(
                                                                        RichText::new(ore_name)
                                                                            .size(12.0)
                                                                            .strong()
                                                                            .color(
                                                                                Color32::from_rgb(
                                                                                    232, 235, 240,
                                                                                ),
                                                                            ),
                                                                    );
                                                                });
                                                            });
                                                    }
                                                });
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
                        if t::primary_button(ui, "Copier l'image").clicked() {
                            self.share_pending_action = Some(ShareAction::CopyImage);
                            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                                egui::UserData::default(),
                            ));
                        }
                        if ui.button("Enregistrer PNG").clicked() {
                            self.share_pending_action = Some(ShareAction::SavePng);
                            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                                egui::UserData::default(),
                            ));
                        }
                        if ui.button("Copier en texte").clicked() {
                            let favs = if self.save.favorite_ores.is_empty() {
                                "Aucun".to_owned()
                            } else {
                                self.save.favorite_ores.join(", ")
                            };
                            let text_card = format!(
                                "**{display_name}** ({rank}) — REx: Reincarnated\nProgression : {done}/{total} blocs\nBadges : {} monde(s) · {} couche(s)\nBlocs préférés : {favs}",
                                earned_worlds.len(),
                                earned_layers.len()
                            );
                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                if cb.set_text(text_card).is_ok() {
                                    self.share_feedback =
                                        "Résumé copié dans le presse-papier !".into();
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
    // Encyclopédie
    // ------------------------------------------------------------------

    fn update_detail_image(&mut self, ctx: &egui::Context) {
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
            self.image_status = "Chargement de l’image du wiki…".into();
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
                Ok(_) => self.image_status = "Image vide".into(),
                Err(e) => self.image_status = format!("Image indisponible : {e}"),
            }
        }
        if self.image_frames.is_empty()
            && !self.image_name.is_empty()
            && self.image_status.starts_with("Chargement")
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
        if self.image_frames.len() > 1 {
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
                    && (self.world == "Tous" || o.world == self.world)
                    && (self.tier == "Tous" || displayed_tier(o) == self.tier)
                    && (!self.only_events || !o.spawn.is_empty())
            })
            .map(|(i, _)| i)
            .collect();
        let tier_centers = rarity_tier_centers(&self.data);
        match self.sort.as_str() {
            "Rareté ↓" => ids.sort_by(|a, b| {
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

        t::header(
            ui,
            "Encyclopédie",
            &format!(
                "{} minerais affichés sur {}",
                ids.len(),
                self.data.ores.len()
            ),
        );
        let world_list = worlds(&self.data);
        let tier_list = tier_names(&self.data);
        ui.horizontal_wrapped(|ui| {
            search_field(ui, &mut self.search, "Rechercher un minerai, une couche…");
            filter_combo(ui, "enc-world", "Monde", &mut self.world, &world_list);
            filter_combo(ui, "enc-tier", "Tier", &mut self.tier, &tier_list);
            egui::ComboBox::from_id_salt("enc-sort")
                .selected_text(format!("Tri · {}", sort_label(&self.sort)))
                .width(170.0)
                .show_ui(ui, |ui| {
                    for s in ["Rareté ↓", "Rareté ↑", "A → Z"] {
                        ui.selectable_value(&mut self.sort, s.into(), sort_label(s));
                    }
                });
            t::toggle_chip(ui, &mut self.only_events, "Événements uniquement");
        });
        ui.add_space(14.0);

        let avail = ui.available_size();
        let list_w = (avail.x * 0.44).clamp(300.0, 460.0);
        let mut clicked = None;
        let mut actions = DetailActions::default();
        ui.horizontal_top(|ui| {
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
                                    RichText::new("Aucun minerai ne correspond.").color(t::muted()),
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
                                    let sub = format!("{} · {}", o.world, o.layer);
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
            ui.add_space(14.0);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), avail.y),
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
        if self.save.encyclopedia_search != self.search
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
            ui.label(RichText::new("Aucun minerai chargé.").color(t::muted()));
            return;
        };
        let width = ui.available_width();
        Frame::new()
            .fill(t::sunken())
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(width - 28.0);
                ui.vertical_centered(|ui| {
                    let max = egui::vec2((width - 28.0).min(300.0), 190.0);
                    if let Some(texture) = &self.image_texture {
                        let size = texture.size_vec2();
                        let scale = (max.x / size.x).min(max.y / size.y);
                        ui.add(egui::Image::new(texture).fit_to_exact_size(size * scale));
                    } else {
                        ui.add_space(30.0);
                        t::ore_icon(ui, &self.icons, &o.name, 96.0);
                        ui.add_space(8.0);
                        let status = if self.image_status.starts_with("Chargement") {
                            "Chargement de l’image…"
                        } else {
                            self.image_status.as_str()
                        };
                        ui.label(RichText::new(status).size(11.5).color(t::faint()));
                        ui.add_space(20.0);
                    }
                });
            });
        ui.add_space(16.0);
        ui.label(RichText::new(&o.name).size(22.0).strong().color(t::text()));
        ui.horizontal(|ui| {
            let tier = displayed_tier(&o);
            if !tier.is_empty() {
                t::tier_chip(ui, tier);
            }
            ui.label(RichText::new(format!("{} · {}", o.world, o.layer)).color(t::muted()));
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
                let rows = [
                    ("Rareté de base", Self::rarity(o.rarity)),
                    ("Ionized", ionized),
                    ("Spectral", spectral),
                    ("Monde", o.world.clone()),
                    ("Couche", o.layer.clone()),
                ];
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
        ui.horizontal(|ui| {
            let (label, color, fill) = if done {
                ("✔  Obtenu", t::success(), t::success().gamma_multiply(0.10))
            } else {
                ("Marquer comme obtenu", t::text(), t::raised())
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
            if let Some(q) = self.save.inventory.get(&o.name) {
                ui.label(RichText::new(format!("×{q} dans l’inventaire")).color(t::muted()));
            }
        });

        if !o.spawn.is_empty() {
            ui.add_space(18.0);
            t::section(ui, "Événement");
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
                                "Durée {} · Taux {} · Rareté {}",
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
                    if ui.button("Copier le message").clicked() {
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            let _ = cb.set_text(o.spawn.clone());
                        }
                    }
                });
        }

        ui.add_space(18.0);
        egui::CollapsingHeader::new(RichText::new("Source de l’image").color(t::muted()))
            .id_salt("image-links")
            .default_open(false)
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Page wiki personnalisée")
                        .size(12.0)
                        .color(t::muted()),
                );
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.wiki_url_input)
                            .desired_width((ui.available_width() - 100.0).max(160.0))
                            .hint_text("https://rex-reincarnated.fandom.com/wiki/…"),
                    );
                    if ui.button("Appliquer").clicked() {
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
                    if ui.button("Appliquer").clicked() {
                        actions.apply_custom_image = true;
                    }
                });
                if !self.wiki_url_error.is_empty() {
                    ui.label(RichText::new(&self.wiki_url_error).color(t::danger()));
                }
                ui.label(
                    RichText::new("Laisse vide et applique pour revenir à l’image du wiki.")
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
                        ui.label(RichText::new(world).strong().color(t::text()));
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
            "Coche les blocs obtenus. La progression et les badges sont sauvegardés localement.",
        );
        let (done, total) = progress(&self.data.ores, &self.save.completed, None, None);
        t::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(done.to_string())
                        .size(26.0)
                        .strong()
                        .color(t::text()),
                );
                ui.label(RichText::new(format!("/ {total} blocs obtenus")).color(t::muted()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{:.0} %", ratio(done, total) * 100.0))
                            .size(15.0)
                            .color(t::muted()),
                    );
                });
            });
            ui.add_space(4.0);
            t::progress_bar(ui, ratio(done, total), t::accent());
        });
        ui.add_space(10.0);
        let world_list = worlds(&self.data);
        let (cols, card_w) = grid(ui.available_width(), 170.0, 8.0);
        for chunk in world_list.chunks(cols) {
            ui.horizontal(|ui| {
                for w in chunk {
                    let (d, tt) = progress(&self.data.ores, &self.save.completed, Some(w), None);
                    let selected = self.world == *w;
                    if Self::world_card(ui, w, d, tt, selected, card_w).clicked() {
                        self.world = if selected { "Tous".into() } else { w.clone() };
                    }
                }
            });
        }
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            search_field(ui, &mut self.search, "Rechercher…");
            filter_combo(ui, "comp-world", "Monde", &mut self.world, &world_list);
            t::toggle_chip(ui, &mut self.hide_done, "Masquer les obtenus");
        });
        ui.add_space(10.0);

        let query = self.search.to_lowercase();
        let entries: Vec<_> = completion_entries(&self.data)
            .into_iter()
            .filter(|entry| {
                (self.world == "Tous" || entry.world == self.world)
                    && (!self.hide_done || !self.save.completed.contains(&entry.key))
                    && (query.is_empty()
                        || format!("{} {} {}", entry.name, entry.world, entry.layers.join(" "))
                            .to_lowercase()
                            .contains(&query))
            })
            .collect();
        let (cols, col_w) = grid(ui.available_width(), 270.0, 8.0);
        let rows = entries.len().div_ceil(cols);
        let mut toggles = Vec::new();
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 4.0);
        ScrollArea::vertical()
            .id_salt("comp-list")
            .auto_shrink([false, false])
            .show_rows(ui, 46.0, rows, |ui, range| {
                for r in range {
                    ui.horizontal(|ui| {
                        for c in 0..cols {
                            let Some(entry) = entries.get(r * cols + c) else {
                                break;
                            };
                            let checked = self.save.completed.contains(&entry.key);
                            ui.allocate_ui(egui::vec2(col_w, 46.0), |ui| {
                                let sub = format!("{} · {}", entry.world, entry.layers.join(" · "));
                                let resp = Row {
                                    name: &entry.name,
                                    subtitle: &sub,
                                    right_top: "",
                                    right_bottom: "",
                                    right_bottom_color: t::muted(),
                                    selected: checked,
                                    height: 46.0,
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
    // Profil
    // ------------------------------------------------------------------

    fn profile(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        t::header(
            ui,
            "Profil & badges",
            "Personnalise ton profil et collectionne les badges de couches et de mondes.",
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

        let all_layers = layers(&self.data, "Tous");
        let layer_statuses: Vec<(String, String, usize, usize, bool)> = all_layers
            .iter()
            .map(|(w, l)| {
                let (d, t) = progress(&self.data.ores, &self.save.completed, Some(w), Some(l));
                (w.clone(), l.clone(), d, t, t > 0 && d == t)
            })
            .collect();
        let layer_badges_done = layer_statuses.iter().filter(|l| l.4).count();

        let display_name = if self.save.profile_name.trim().is_empty() {
            "Explorateur"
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
                let top_rect = Rect::from_min_max(
                    banner_rect.min,
                    egui::pos2(banner_rect.right(), banner_rect.center().y),
                );
                let bot_rect = Rect::from_min_max(
                    egui::pos2(banner_rect.left(), banner_rect.center().y),
                    banner_rect.max,
                );
                ui.painter().rect_filled(
                    top_rect,
                    CornerRadius {
                        nw: 12,
                        ne: 12,
                        sw: 0,
                        se: 0,
                    },
                    ptheme.banner_top,
                );
                ui.painter()
                    .rect_filled(bot_rect, CornerRadius::ZERO, ptheme.banner_bottom);
                // Ligne décorative discrète en bas de bannière
                ui.painter().line_segment(
                    [
                        egui::pos2(banner_rect.left(), banner_rect.bottom()),
                        egui::pos2(banner_rect.right(), banner_rect.bottom()),
                    ],
                    Stroke::new(1.0_f32, ptheme.border.gamma_multiply(0.6)),
                );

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
                                .on_hover_text("Modifier le profil")
                                .clicked()
                            {
                                self.profile_editing = !self.profile_editing;
                            }

                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&display_name)
                                            .size(20.0)
                                            .strong()
                                            .color(Color32::from_rgb(238, 240, 245)),
                                    );
                                    let rank = if worlds_done == world_list.len()
                                        && !world_list.is_empty()
                                    {
                                        "Complétionniste"
                                    } else if worlds_done > 0 {
                                        "Maître de monde"
                                    } else if layer_badges_done > 0 {
                                        "Collectionneur"
                                    } else {
                                        "Mineur"
                                    };
                                    Frame::new()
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
                                        });
                                });

                                let pct = (ratio(done, total) * 100.0).round() as usize;
                                ui.label(
                                    RichText::new(format!(
                                        "{done}/{total} blocs ({pct}%) · {worlds_done} monde(s) · {layer_badges_done} couche(s)"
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
                                                    "Aucun badge débloqué — complète une couche dans Collection",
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
                                                        "Badge de monde (complété) · {w}"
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
                                                        "Badge de couche · {l} ({w})"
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
                                            RichText::new("Blocs préférés :")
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
                                    "Fermer"
                                } else {
                                    "Éditer le profil"
                                };
                                if ui.button(label).clicked() {
                                    self.profile_editing = !self.profile_editing;
                                    if self.profile_editing {
                                        self.profile_name_input = display_name.clone();
                                        self.profile_avatar_input =
                                            self.save.profile_avatar.clone();
                                    }
                                }
                                if t::primary_button(ui, "Partager la carte").clicked() {
                                    self.share_card_open = true;
                                    self.share_feedback.clear();
                                }
                            });
                        });

                        // Panneau d'édition du profil
                        if self.profile_editing {
                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(8.0);
                            t::section(ui, "Personnalisation du profil");
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Pseudo").size(13.0).color(t::muted()));
                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.profile_name_input)
                                        .char_limit(32)
                                        .desired_width(220.0)
                                        .hint_text("Ton pseudo…"),
                                );
                                let enter = resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                if t::primary_button(ui, "Enregistrer").clicked() || enter {
                                    let trimmed = self.profile_name_input.trim().to_owned();
                                    self.save.profile_name = if trimmed.is_empty() {
                                        "Explorateur".to_owned()
                                    } else {
                                        trimmed
                                    };
                                    self.profile_name_input = self.save.profile_name.clone();
                                    self.persist();
                                }
                            });

                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new("Thème de profil")
                                        .size(13.0)
                                        .color(t::muted()),
                                );
                                for pt in &badges::PROFILE_THEMES {
                                    let active = ptheme.id == pt.id;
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
                                ui.label(RichText::new("Photo de profil").size(13.0).color(t::muted()));
                                if ui
                                    .add_enabled(
                                        !self.picker_open,
                                        egui::Button::new(if self.picker_open {
                                            "Sélection…"
                                        } else {
                                            "Choisir un fichier…"
                                        }),
                                    )
                                    .clicked()
                                {
                                    self.open_avatar_picker(&ctx);
                                }
                                let url_resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.profile_avatar_input)
                                        .desired_width(260.0)
                                        .hint_text("Chemin local ou URL d'image…"),
                                );
                                let apply_enter = url_resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                if ui.button("Appliquer").clicked() || apply_enter {
                                    let src = self.profile_avatar_input.trim().to_owned();
                                    self.save.profile_avatar = src.clone();
                                    self.persist();
                                    self.load_avatar(&ctx, &src);
                                }
                                if !self.save.profile_avatar.is_empty()
                                    && ui.button("Par défaut").clicked()
                                {
                                    self.save.profile_avatar.clear();
                                    self.profile_avatar_input.clear();
                                    self.persist();
                                    self.load_avatar(&ctx, "");
                                }
                            });

                            if self.profile_avatar_loading {
                                ui.label(
                                    RichText::new("Chargement de l'image…")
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
                                    RichText::new("Blocs préférés (max 5)")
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
                                            .hint_text("Ajouter un bloc…"),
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
                                        RichText::new("Ou icône de minerai :")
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
                        }
                    });
            });

        ui.add_space(12.0);
        let (cols, w) = grid(ui.available_width(), 180.0, 8.0);
        let w = if cols >= 3 {
            (ui.available_width() - 16.0) / 3.0
        } else {
            w
        };
        ui.horizontal(|ui| {
            t::stat_tile(ui, "Blocs obtenus", &format!("{done} / {total}"), w - 2.0);
            t::stat_tile(
                ui,
                "Badges de monde",
                &format!("{worlds_done} / {}", world_list.len()),
                w - 2.0,
            );
            t::stat_tile(
                ui,
                "Badges de couche",
                &format!("{layer_badges_done} / {}", all_layers.len()),
                w - 2.0,
            );
        });
        ui.add_space(12.0);

        ui.horizontal(|ui| {
            t::segmented(
                ui,
                &mut self.badge_filter,
                &[(0, "Tout"), (1, "Badges de monde"), (2, "Badges de couche")],
            );
        });
        ui.add_space(10.0);

        ScrollArea::vertical()
            .id_salt("profile")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Section Trophées de monde (grands badges)
                if self.badge_filter == 0 || self.badge_filter == 1 {
                    t::section(ui, "Badges de monde (grands trophées)");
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
                                                        RichText::new(world)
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
                                                            "✔ Monde complété".to_owned()
                                                        } else {
                                                            format!("{d} / {tt} blocs")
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
                    t::section(ui, "Badges de couche par monde");
                    for (world, d, tt, complete) in &world_statuses {
                        let complete = *complete;
                        t::card().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (wrect, _) =
                                    ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                                badges::paint_world_badge(ui, wrect, world, complete);
                                ui.add_space(6.0);
                                ui.label(RichText::new(world).size(16.0).strong().color(t::text()));
                                if complete {
                                    ui.label(
                                        RichText::new("✔ Monde complété").size(12.0).color(t::gold()),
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

                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                                for (layer, text, ld, lt, got) in &chips {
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
                                            ui.horizontal(|ui| {
                                                let (lrect, _) = ui.allocate_exact_size(
                                                    Vec2::splat(24.0),
                                                    Sense::hover(),
                                                );
                                                badges::paint_layer_badge(
                                                    ui, lrect, world, layer, got,
                                                );
                                                ui.label(
                                                    RichText::new(text).size(12.5).color(if got {
                                                        t::text()
                                                    } else {
                                                        t::muted()
                                                    }),
                                                );
                                            });
                                        })
                                        .response;
                                    resp.on_hover_text(if got {
                                        format!("Badge débloqué · {layer} ({world})")
                                    } else {
                                        format!("{layer} ({world}) : {ld} / {lt} blocs")
                                    });
                                }
                            });
                        });
                        ui.add_space(10.0);
                    }
                }
            });
    }

    // ------------------------------------------------------------------
    // Mini-jeux
    // ------------------------------------------------------------------

    fn games(&mut self, ui: &mut Ui) {
        t::header(ui, "Mini-jeux", "");
        let mut game = self.game;
        if t::segmented(
            ui,
            &mut game,
            &[
                (Game::Quiz, "Devine le bloc"),
                (Game::Higher, "Plus ou moins"),
                (Game::Mining, "Simulateur de minage"),
            ],
        ) {
            self.game = game;
        }
        ui.add_space(18.0);
        match self.game {
            Game::Quiz => self.quiz(ui),
            Game::Higher => self.higher_game(ui),
            Game::Mining => self.mining(ui),
        }
    }

    fn quiz(&mut self, ui: &mut Ui) {
        let key = if self.quiz_mode == 0 { "qcm" } else { "libre" };
        ui.horizontal(|ui| {
            let mut mode = self.quiz_mode;
            if t::segmented(ui, &mut mode, &[(0, "QCM"), (1, "Saisie libre")]) {
                self.quiz_mode = mode;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "Record {}",
                        self.save.records.get(key).unwrap_or(&0)
                    ))
                    .color(t::muted()),
                );
                ui.label(RichText::new(format!("Série {}", self.streak)).color(t::text()));
            });
        });
        ui.add_space(12.0);
        let Some(o) = self.data.ores.get(self.quiz_idx).cloned() else {
            return;
        };
        t::card().inner_margin(Margin::same(22)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            t::section(ui, "À quel minerai correspond ce message ?");
            ui.add_space(6.0);
            ui.label(RichText::new(&o.spawn).size(17.0).italics().color(t::text()));
        });
        ui.add_space(12.0);
        let mut pick = None;
        if self.quiz_mode == 0 {
            let opts = self.quiz_options.clone();
            let w = ((ui.available_width() - 8.0) / 2.0).min(380.0);
            for chunk in opts.chunks(2) {
                ui.horizontal(|ui| {
                    for i in chunk {
                        if let Some(x) = self.data.ores.get(*i) {
                            if choice_button(ui, &self.icons, &x.name, egui::vec2(w, 58.0))
                                .clicked()
                            {
                                pick = Some(*i);
                            }
                        }
                    }
                });
            }
        } else {
            let mut submit = false;
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.answer)
                        .hint_text("Nom du minerai…")
                        .desired_width(320.0)
                        .margin(Margin::symmetric(10, 6)),
                );
                if t::primary_button(ui, "Valider").clicked() {
                    submit = true;
                }
            });
            if submit {
                pick = self
                    .data
                    .ores
                    .iter()
                    .position(|x| x.name.eq_ignore_ascii_case(&self.answer));
            }
            let q = self.answer.to_lowercase();
            if !q.is_empty() {
                let suggestions: Vec<usize> = self
                    .data
                    .ores
                    .iter()
                    .enumerate()
                    .filter(|(_, x)| x.name.to_lowercase().contains(&q))
                    .map(|(i, _)| i)
                    .take(6)
                    .collect();
                if !suggestions.is_empty() {
                    ui.add_space(6.0);
                    ui.allocate_ui(egui::vec2(330.0, 0.0), |ui| {
                        t::card().inner_margin(Margin::same(4)).show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for i in suggestions {
                                let x = &self.data.ores[i];
                                let resp = Row {
                                    name: &x.name,
                                    subtitle: "",
                                    right_top: "",
                                    right_bottom: "",
                                    right_bottom_color: t::muted(),
                                    selected: false,
                                    height: 36.0,
                                }
                                .show(ui, &self.icons);
                                if resp.clicked() {
                                    pick = Some(i);
                                }
                            }
                        });
                    });
                }
            }
        }
        if let Some(i) = pick {
            self.quiz_answer(i);
        }
        ui.add_space(10.0);
        note_label(ui, &self.note);
    }

    fn versus_card(&self, ui: &mut Ui, ore: &Ore, reveal: bool, width: f32) {
        t::card().inner_margin(Margin::same(18)).show(ui, |ui| {
            ui.set_width(width - 38.0);
            ui.vertical_centered(|ui| {
                t::ore_icon(ui, &self.icons, &ore.name, 88.0);
                ui.add_space(10.0);
                ui.label(RichText::new(&ore.name).size(17.0).strong().color(t::text()));
                ui.label(
                    RichText::new(format!("{} · {}", ore.world, ore.layer))
                        .size(12.0)
                        .color(t::muted()),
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
            ui.label(RichText::new("Pas assez de minerais.").color(t::muted()));
            return;
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Série {}", self.higher_streak)).color(t::text()));
            ui.label(
                RichText::new(format!(
                    "Record {}",
                    self.save.records.get("higher").unwrap_or(&0)
                ))
                .color(t::muted()),
            );
        });
        ui.add_space(10.0);
        ui.label(RichText::new("Lequel est le plus rare ?").color(t::muted()));
        ui.add_space(8.0);
        let a = self.data.ores[self.left].clone();
        let b = self.data.ores[self.right].clone();
        let w = ((ui.available_width() - 60.0) / 2.0).min(340.0);
        ui.horizontal_top(|ui| {
            self.versus_card(ui, &a, true, w);
            ui.allocate_ui_with_layout(
                egui::vec2(40.0, 230.0),
                Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| ui.label(RichText::new("vs").color(t::faint())),
            );
            self.versus_card(ui, &b, self.revealed, w);
        });
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if !self.revealed {
                if ui.button("◀  Gauche").clicked() {
                    self.higher(false);
                }
                if ui.button("Droite  ▶").clicked() {
                    self.higher(true);
                }
            } else if t::primary_button(ui, "Manche suivante").clicked() {
                self.next_higher_round();
            }
        });
        ui.add_space(10.0);
        note_label(ui, &self.note);
    }

    fn mining(&mut self, ui: &mut Ui) {
        let world_list = worlds(&self.data);
        t::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    t::section(ui, "Chance");
                    let mut luck = self.luck;
                    t::segmented(
                        ui,
                        &mut luck,
                        &[
                            (1, "1×"),
                            (2, "2×"),
                            (5, "5×"),
                            (10, "10×"),
                            (50, "50×"),
                            (250, "250×"),
                        ],
                    );
                    self.luck = luck;
                });
                ui.add_space(14.0);
                ui.vertical(|ui| {
                    t::section(ui, "Lot");
                    let mut batch = self.batch;
                    t::segmented(
                        ui,
                        &mut batch,
                        &[(1, "×1"), (10, "×10"), (100, "×100"), (500, "×500")],
                    );
                    self.batch = batch;
                });
                ui.add_space(14.0);
                ui.vertical(|ui| {
                    t::section(ui, "Monde");
                    filter_combo(ui, "mine-world", "Monde", &mut self.world, &world_list);
                });
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if t::primary_button(ui, "Miner").clicked() {
                    self.mine();
                }
                t::toggle_chip(ui, &mut self.auto, "Auto-roll");
            });
        });
        ui.add_space(12.0);
        let unique = self
            .data
            .ores
            .iter()
            .filter(|o| self.save.inventory.contains_key(&o.name))
            .map(|o| o.name.as_str())
            .collect::<HashSet<_>>()
            .len();
        let distinct = self
            .data
            .ores
            .iter()
            .map(|o| o.name.as_str())
            .collect::<HashSet<_>>()
            .len();
        let w = ((ui.available_width() - 16.0) / 3.0).floor();
        ui.horizontal_top(|ui| {
            t::stat_tile(ui, "Tirages", &self.save.rolls.to_string(), w - 2.0);
            t::stat_tile(
                ui,
                "Minerais uniques",
                &format!("{unique} / {distinct}"),
                w - 2.0,
            );
            t::card()
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.set_width(w - 30.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Dernier drop").size(11.5).color(t::muted()));
                        if let Some(o) = self.last_drop.and_then(|i| self.data.ores.get(i)) {
                            ui.horizontal(|ui| {
                                t::ore_icon(ui, &self.icons, &o.name, 24.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&o.name).size(15.0).strong().color(t::text()),
                                    )
                                    .truncate(),
                                );
                            });
                        } else {
                            ui.label(RichText::new("—").size(18.0).color(t::faint()));
                        }
                    });
                });
        });
        ui.add_space(8.0);
        note_label(ui, &self.note);
        ui.add_space(14.0);
        t::section(ui, "Drops rares récents");
        if self.save.drops.is_empty() {
            ui.label(
                RichText::new("Aucun drop rare pour l’instant (≥ 1/10 000 ou événement).")
                    .color(t::faint()),
            );
            return;
        }
        t::card().inner_margin(Margin::same(6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::vertical().id_salt("drops").show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for d in &self.save.drops {
                    let (name, rest) = d.split_once(" — ").unwrap_or((d.as_str(), ""));
                    Row {
                        name,
                        subtitle: "",
                        right_top: rest,
                        right_bottom: "",
                        right_bottom_color: t::muted(),
                        selected: false,
                        height: 38.0,
                    }
                    .show(ui, &self.icons);
                }
            });
        });
    }

    // ------------------------------------------------------------------
    // Inventaire
    // ------------------------------------------------------------------

    fn inventory(&mut self, ui: &mut Ui) {
        t::header(
            ui,
            "Inventaire & statistiques",
            "Résultats du simulateur de minage.",
        );
        let by_name: HashMap<&str, &Ore> = self
            .data
            .ores
            .iter()
            .map(|o| (o.name.as_str(), o))
            .collect();
        let rarest = by_name
            .values()
            .filter(|o| self.save.inventory.contains_key(&o.name))
            .max_by(|a, b| a.rarity.total_cmp(&b.rarity))
            .map(|o| format!("{} · {}", o.name, Self::rarity(o.rarity)))
            .unwrap_or_else(|| "—".into());
        let discovered = by_name
            .keys()
            .filter(|n| self.save.inventory.contains_key(**n))
            .count();
        let tiles = [
            ("Tirages", self.save.rolls.to_string()),
            ("Découverts", format!("{} / {}", discovered, by_name.len())),
            ("Plus rare obtenu", rarest),
            (
                "Record QCM",
                self.save.records.get("qcm").unwrap_or(&0).to_string(),
            ),
            (
                "Record saisie libre",
                self.save.records.get("libre").unwrap_or(&0).to_string(),
            ),
            (
                "Record Plus ou moins",
                self.save.records.get("higher").unwrap_or(&0).to_string(),
            ),
        ];
        let (cols, w) = grid(ui.available_width(), 190.0, 8.0);
        for chunk in tiles.chunks(cols) {
            ui.horizontal(|ui| {
                for (label, value) in chunk {
                    t::stat_tile(ui, label, value, w - 2.0);
                }
            });
        }
        ui.add_space(14.0);
        ui.horizontal_wrapped(|ui| {
            search_field(ui, &mut self.search, "Rechercher dans l’inventaire…");
            let mut by_rarity = self.inv_sort == "Rareté";
            if t::segmented(ui, &mut by_rarity, &[(false, "Quantité"), (true, "Rareté")]) {
                self.inv_sort = if by_rarity { "Rareté" } else { "Quantité" }.into();
            }
        });
        ui.add_space(10.0);
        let query = self.search.to_lowercase();
        let mut items: Vec<(&String, &u64)> = self
            .save
            .inventory
            .iter()
            .filter(|(n, _)| n.to_lowercase().contains(&query))
            .collect();
        if self.inv_sort == "Rareté" {
            items.sort_by(|a, b| {
                rarity_for(&self.data, b.0).total_cmp(&rarity_for(&self.data, a.0))
            });
        } else {
            items.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
        }
        if items.is_empty() {
            t::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(if self.save.inventory.is_empty() {
                        "Inventaire vide — lance le simulateur de minage dans Mini-jeux."
                    } else {
                        "Aucun résultat."
                    })
                    .color(t::muted()),
                );
            });
            return;
        }
        let (cols, col_w) = grid(ui.available_width(), 260.0, 8.0);
        let rows = items.len().div_ceil(cols);
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 4.0);
        ScrollArea::vertical()
            .id_salt("inventory")
            .auto_shrink([false, false])
            .show_rows(ui, 46.0, rows, |ui, range| {
                for r in range {
                    ui.horizontal(|ui| {
                        for c in 0..cols {
                            let Some((name, qty)) = items.get(r * cols + c) else {
                                break;
                            };
                            let ore = by_name.get(name.as_str());
                            let sub = ore
                                .map(|o| format!("{} · {}", o.world, Self::rarity(o.rarity)))
                                .unwrap_or_default();
                            let tier = ore.map(|o| displayed_tier(o)).unwrap_or("");
                            let qty = format!("×{qty}");
                            ui.allocate_ui(egui::vec2(col_w, 46.0), |ui| {
                                Frame::new()
                                    .fill(t::card_bg())
                                    .stroke(Stroke::new(1.0f32, t::border()))
                                    .corner_radius(CornerRadius::same(8))
                                    .show(ui, |ui| {
                                        Row {
                                            name,
                                            subtitle: &sub,
                                            right_top: &qty,
                                            right_bottom: tier,
                                            right_bottom_color: tier_color(tier),
                                            selected: false,
                                            height: 44.0,
                                        }
                                        .show(ui, &self.icons);
                                    });
                            });
                        }
                    });
                }
            });
    }

    // ------------------------------------------------------------------
    // Paramètres
    // ------------------------------------------------------------------

    fn settings(&mut self, ui: &mut Ui) {
        t::header(ui, "Paramètres", "");
        let ctx = ui.ctx().clone();
        ScrollArea::vertical()
            .id_salt("settings")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(720.0);
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Thème de l'application");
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
                    t::section(ui, "Classeur");
                    ui.label(
                        RichText::new(if self.data.source.is_empty() {
                            "Introuvable"
                        } else {
                            &self.data.source
                        })
                        .monospace()
                        .color(t::text()),
                    );
                    ui.add_space(8.0);
                    if ui.button("Recharger le classeur").clicked() {
                        self.reload_workbook(&ctx);
                    }
                    if !self.note.is_empty() {
                        ui.label(RichText::new(&self.note).color(t::muted()));
                    }
                });
                ui.add_space(10.0);
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Icônes du wiki");
                    ui.label(
                        RichText::new(format!(
                            "{} / {} chargées · {} introuvables",
                            self.icons.loaded(),
                            self.icons.total(),
                            self.icons.failed()
                        ))
                        .color(t::text()),
                    );
                    ui.label(
                        RichText::new(
                            "Source : rex-reincarnated.fandom.com · cache dans ~/.cache/rex-reincarnated/icons",
                        )
                        .size(12.0)
                        .color(t::muted()),
                    );
                    ui.add_space(8.0);
                    if ui.button("Retélécharger les icônes").clicked() {
                        let jobs = Self::icon_jobs(&self.data, &self.save);
                        self.icons.reload_all(&ctx, jobs);
                    }
                });
                ui.add_space(10.0);
                t::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "Réinitialisation");
                    ui.horizontal(|ui| {
                        if t::danger_button(ui, "Inventaire et historique").clicked() {
                            self.confirm_inventory = true;
                        }
                        if t::danger_button(ui, "Records des mini-jeux").clicked() {
                            self.confirm_records = true;
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "Sauvegarde automatique dans ~/.local/share/rex-reincarnated/save.json",
                        )
                        .size(12.0)
                        .color(t::faint()),
                    );
                });
            });
    }

    fn reload_workbook(&mut self, ctx: &egui::Context) {
        let Some(p) = discover(&self.save) else {
            self.note = "Aucun classeur trouvé.".into();
            return;
        };
        match parse(&p) {
            Ok(d) => {
                self.data = d;
                if let Ok(meta) = fs::metadata(&p) {
                    self.save.workbook = p.display().to_string();
                    self.save.modified = meta
                        .modified()
                        .ok()
                        .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    self.save.bytes = meta.len();
                    if let Ok(bytes) = serde_json::to_vec(&self.data) {
                        let _ = fs::write(config_dir().join("data-cache.json"), bytes);
                    }
                }
                self.selected = 0;
                self.left = 0;
                self.right = self.data.ores.len().saturating_sub(1);
                self.last_drop = None;
                self.icons = Icons::new(ctx, Self::icon_jobs(&self.data, &self.save));
                self.persist();
                self.next_quiz();
                self.note = "Classeur rechargé.".into();
            }
            Err(e) => self.note = e,
        }
    }
}
