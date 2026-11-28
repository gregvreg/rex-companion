//! v2.0.0 Social & Cloud UI: Accounts, Cloud Save Sync, Friends, 1-click Compare, Chat, and Group Tracker.

use super::cloud::{self, AuthSession, CloudEvent, CloudProfile, GroupDrop};
use super::theme as t;
use super::*;
use eframe::egui::{
    self, Align, CornerRadius, FontId, Frame, Layout, Margin, Rect, RichText, ScrollArea, Stroke,
    Ui,
};

#[derive(PartialEq, Clone, Copy)]
pub(super) enum SocialTab {
    Account,
    Friends,
    Chat,
    GlobalTrack,
    GroupTracker,
    Leaderboard,
}

#[derive(PartialEq, Clone, Copy)]
pub(super) enum LeaderboardSort {
    Completion,
    Globals,
    Rarest,
    BombSolo,
    BombMulti,
    BlocksMined,
}

impl App {
    pub(super) fn cloud_logged_in(&self) -> bool {
        !self.save.cloud_access_token.is_empty() && !self.save.cloud_user_id.is_empty()
    }

    pub(super) fn cloud_session(&self) -> AuthSession {
        AuthSession {
            access_token: self.save.cloud_access_token.clone(),
            refresh_token: self.save.cloud_refresh_token.clone(),
            user_id: self.save.cloud_user_id.clone(),
            email: self.save.cloud_email.clone(),
            username: self.save.cloud_username.clone(),
        }
    }

    pub(super) fn poll_cloud(&mut self, ctx: &egui::Context) {
        let mut signed_in_now = false;
        let mut auto_upload_initial = false;
        while let Ok(ev) = self.cloud_rx.try_recv() {
            match ev {
                CloudEvent::SignedIn(sess) => {
                    self.cloud_busy = false;
                    self.save.cloud_access_token = sess.access_token;
                    self.save.cloud_refresh_token = sess.refresh_token;
                    self.save.cloud_user_id = sess.user_id;
                    self.save.cloud_email = sess.email;
                    self.save.cloud_username = sess.username;
                    self.cloud_password_input.clear();
                    self.cloud_error = false;
                    self.cloud_status = format!("Signed in as @{} — syncing…", self.save.cloud_username);
                    self.cloud_applying_remote.set(true);
                    self.persist();
                    self.cloud_applying_remote.set(false);
                    signed_in_now = true;
                }
                CloudEvent::TokenRefreshed {
                    access_token,
                    refresh_token,
                } => {
                    self.save.cloud_access_token = access_token;
                    self.save.cloud_refresh_token = refresh_token;
                    self.cloud_applying_remote.set(true);
                    self.persist();
                    self.cloud_applying_remote.set(false);
                }
                CloudEvent::Status(msg) => {
                    self.cloud_busy = false;
                    self.cloud_error = false;
                    if msg.contains("Cloud save & profile synced") {
                        self.save.cloud_last_sync_at = now_sync_timestamp();
                        self.cloud_applying_remote.set(true);
                        self.persist();
                        self.cloud_applying_remote.set(false);
                    }
                    self.cloud_status = msg;
                }
                CloudEvent::Error(err) => {
                    self.cloud_busy = false;
                    self.cloud_startup_sync = false;
                    self.cloud_error = true;
                    self.cloud_status = err;
                }
                CloudEvent::NoCloudSave => {
                    self.cloud_busy = false;
                    if self.cloud_startup_sync {
                        self.cloud_startup_sync = false;
                        auto_upload_initial = true;
                    } else {
                        self.cloud_error = false;
                        self.cloud_status =
                            "No cloud save found yet. Click Upload Save first!".into();
                    }
                }
                CloudEvent::SaveDownloaded(val) => {
                    self.cloud_busy = false;
                    self.cloud_startup_sync = false;
                    self.cloud_dirty_at.set(None);
                    match serde_json::from_value::<Save>(val) {
                        Ok(mut remote) => {
                            // Keep local workbook path + active cloud auth session
                            remote.workbook = self.save.workbook.clone();
                            remote.modified = self.save.modified;
                            remote.bytes = self.save.bytes;
                            remote.cloud_access_token = self.save.cloud_access_token.clone();
                            remote.cloud_refresh_token = self.save.cloud_refresh_token.clone();
                            remote.cloud_user_id = self.save.cloud_user_id.clone();
                            remote.cloud_email = self.save.cloud_email.clone();
                            remote.cloud_username = self.save.cloud_username.clone();
                            if remote.image_mode.is_empty() {
                                remote.image_mode = "classic".into();
                            }
                            self.save = remote;
                            theme::set_app_theme(&self.save.app_theme);
                            theme::set_images_enabled(self.save.image_mode != "none");
                            theme::apply(ctx);
                            theme::apply_font(ctx, &self.save.app_font);
                            self.profile_name_input = self.save.profile_name.clone();
                            self.profile_avatar_input = self.save.profile_avatar.clone();
                            if !self.save.profile_avatar.is_empty()
                                && !self.save.profile_avatar.starts_with("ore:")
                            {
                                let src = self.save.profile_avatar.clone();
                                self.load_avatar(ctx, &src);
                            }
                            if self.save.cloud_last_sync_at.is_empty() {
                                self.save.cloud_last_sync_at = now_sync_timestamp();
                            }
                            self.cloud_applying_remote.set(true);
                            self.persist();
                            self.cloud_applying_remote.set(false);
                            self.cloud_error = false;
                            self.cloud_status = "Cloud save synced!".into();
                        }
                        Err(e) => {
                            self.cloud_error = true;
                            self.cloud_status = format!("Invalid cloud save format: {e}");
                        }
                    }
                }
                CloudEvent::FriendsLoaded(list) => {
                    for f in &list {
                        self.cloud_profile_cache
                            .insert(f.profile.id.clone(), f.profile.clone());
                    }
                    self.cloud_friends = list;
                }
                CloudEvent::MessagesLoaded(msgs) => {
                    let latest_other = msgs
                        .iter()
                        .rev()
                        .find(|m| m.sender_id != self.save.cloud_user_id);
                    let viewing_chat =
                        self.page == Page::Social && self.social_tab == SocialTab::Chat;
                    if let Some(m) = latest_other {
                        let id = m.id.clone();
                        if viewing_chat {
                            self.cloud_last_seen_msg_id = id;
                            self.cloud_unread_chat = false;
                        } else if self.cloud_last_seen_msg_id.is_empty() {
                            self.cloud_last_seen_msg_id = id;
                        } else if self.cloud_last_seen_msg_id != id {
                            self.cloud_unread_chat = true;
                            let my_ping = format!(
                                "@{}",
                                self.save.cloud_username.trim().trim_start_matches('@')
                            )
                            .to_lowercase();
                            if my_ping.len() > 1
                                && m.body.to_lowercase().contains(&my_ping)
                                && self.save.discord_notifications
                            {
                                discord::send_desktop_notification(
                                    &format!("🔔 @{} pinged you!", m.sender_name),
                                    &m.body,
                                );
                            }
                        }
                    } else if viewing_chat {
                        self.cloud_unread_chat = false;
                    }
                    self.cloud_messages = msgs;
                }
                CloudEvent::GroupDropsLoaded(drops) => {
                    self.cloud_group_drops = drops;
                }
                CloudEvent::BombRoomJoined(room) => {
                    self.bomb_joining = false;
                    self.bomb_poll_inflight = false;
                    self.bomb_turn_rev = room.state_json.rev;
                    self.bomb_turn_started = Instant::now();
                    self.bomb_timeout_sent_rev = 0;
                    self.bomb_input.clear();
                    self.bomb_feedback.clear();
                    self.bomb_room = Some(room);
                }
                CloudEvent::BombRoomPolled(opt_room) => {
                    self.bomb_poll_inflight = false;
                    // Never re-enter a room after the user clicked Leave Room
                    let Some(cur) = self.bomb_room.as_ref() else {
                        continue;
                    };
                    match opt_room {
                        Some(incoming) if incoming.code == cur.code => {
                            // Ignore stale GET responses with an older revision than local state
                            if incoming.state_json.rev >= cur.state_json.rev {
                                if incoming.state_json.rev > self.bomb_turn_rev {
                                    self.bomb_turn_rev = incoming.state_json.rev;
                                    self.bomb_turn_started = Instant::now();
                                    self.bomb_feedback.clear();
                                    let my_turn = incoming.status == "playing"
                                        && incoming
                                            .state_json
                                            .players
                                            .get(incoming.state_json.turn_idx)
                                            .is_some_and(|p| {
                                                p.user_id == self.save.cloud_user_id && p.lives > 0
                                            });
                                    if my_turn {
                                        self.bomb_focus_input = true;
                                    }
                                }
                                self.bomb_room = Some(incoming);
                            }
                        }
                        None => {
                            self.bomb_room = None;
                            self.bomb_feedback = "Room was closed.".into();
                        }
                        _ => {}
                    }
                }
                CloudEvent::LeaderboardLoaded(list) => {
                    for p in &list {
                        self.cloud_profile_cache.insert(p.id.clone(), p.clone());
                    }
                    self.cloud_leaderboard = list;
                }
                CloudEvent::ProfileViewed(prof) => {
                    self.cloud_profile_cache.insert(prof.id.clone(), prof.clone());
                    self.cloud_view_profile = Some(prof);
                }
                CloudEvent::PublicBombRoomsLoaded(rooms) => {
                    self.bomb_public_rooms = rooms;
                }
                CloudEvent::PublicDuelRoomsLoaded(rooms) => {
                    self.duel_public_rooms = rooms;
                }
                CloudEvent::ReactionsLoaded(list) => {
                    self.cloud_reactions = list;
                }
                CloudEvent::BombRoomError(err) => {
                    self.bomb_joining = false;
                    self.bomb_poll_inflight = false;
                    if !err.is_empty() {
                        self.bomb_feedback = format!("✕ {err}");
                    }
                }
                CloudEvent::DuelRoomJoined(room) => {
                    self.duel_joining = false;
                    self.duel_poll_inflight = false;
                    self.duel_started_local = Instant::now();
                    self.duel_feedback.clear();
                    self.duel_room = Some(room);
                }
                CloudEvent::DuelRoomPolled(opt_room) => {
                    self.duel_poll_inflight = false;
                    let Some(cur) = self.duel_room.as_ref() else {
                        continue;
                    };
                    match opt_room {
                        Some(incoming) if incoming.code == cur.code => {
                            if incoming.state_json.rev >= cur.state_json.rev {
                                if cur.status != "playing" && incoming.status == "playing" {
                                    self.duel_started_local = Instant::now();
                                }
                                self.duel_room = Some(incoming);
                            }
                        }
                        None => {
                            self.duel_room = None;
                            self.duel_feedback = "Duel was closed.".into();
                        }
                        _ => {}
                    }
                }
                CloudEvent::DuelRoomError(err) => {
                    self.duel_joining = false;
                    self.duel_poll_inflight = false;
                    if !err.is_empty() {
                        self.duel_feedback = format!("✕ {err}");
                    }
                }
            }
        }
        if signed_in_now {
            let sess = self.cloud_session();
            self.cloud_startup_sync = true;
            cloud::spawn_download_save(sess.clone(), self.cloud_tx.clone(), ctx.clone());
            cloud::spawn_fetch_friends(sess.clone(), self.cloud_tx.clone(), ctx.clone());
            cloud::spawn_fetch_group_drops(sess.clone(), self.cloud_tx.clone(), ctx.clone());
            cloud::spawn_fetch_reactions(sess.clone(), self.cloud_tx.clone(), ctx.clone());
            cloud::spawn_fetch_leaderboard(sess.clone(), self.cloud_tx.clone(), ctx.clone());
            cloud::spawn_fetch_messages(
                sess,
                self.cloud_chat_peer.clone(),
                self.cloud_tx.clone(),
                ctx.clone(),
            );
        }
        if auto_upload_initial && self.cloud_logged_in() {
            self.trigger_cloud_upload(ctx);
        }

        // Presence heartbeat every 45s (or when activity changes) while focused
        if self.cloud_logged_in() && ctx.input(|i| i.focused) {
            let act = self.current_activity_label();
            let now = Instant::now();
            if now >= self.cloud_next_presence || act != self.cloud_last_activity {
                self.cloud_next_presence = now + Duration::from_secs(45);
                self.cloud_last_activity = act.clone();
                let title = self.active_title_display();
                cloud::spawn_heartbeat_presence(
                    self.cloud_session(),
                    act,
                    title,
                    self.cloud_tx.clone(),
                );
            }
        }

        // Automatic debounced cloud save upload after any local change
        if let Some(due) = self.cloud_dirty_at.get() {
            if !self.cloud_logged_in() {
                self.cloud_dirty_at.set(None);
            } else if !self.cloud_startup_sync && !self.cloud_busy {
                if Instant::now() >= due {
                    self.cloud_dirty_at.set(None);
                    self.trigger_cloud_upload(ctx);
                } else {
                    ctx.request_repaint_after(Duration::from_millis(500));
                }
            }
        }

        // Gentle auto-refresh for Chat (including background unread checks), Global Track & Group Tracker
        if self.cloud_logged_in()
            && ctx.input(|i| i.focused)
            && Instant::now() >= self.cloud_next_poll
        {
            if self.page == Page::Social {
                self.cloud_next_poll = Instant::now() + Duration::from_secs(6);
                match self.social_tab {
                    SocialTab::Chat => {
                        cloud::spawn_fetch_messages(
                            self.cloud_session(),
                            self.cloud_chat_peer.clone(),
                            self.cloud_tx.clone(),
                            ctx.clone(),
                        );
                    }
                    SocialTab::GlobalTrack | SocialTab::GroupTracker => {
                        let sess = self.cloud_session();
                        cloud::spawn_fetch_group_drops(
                            sess.clone(),
                            self.cloud_tx.clone(),
                            ctx.clone(),
                        );
                        cloud::spawn_fetch_reactions(sess, self.cloud_tx.clone(), ctx.clone());
                    }
                    _ => {
                        cloud::spawn_fetch_messages(
                            self.cloud_session(),
                            self.cloud_chat_peer.clone(),
                            self.cloud_tx.clone(),
                            ctx.clone(),
                        );
                    }
                }
            } else {
                self.cloud_next_poll = Instant::now() + Duration::from_secs(12);
                cloud::spawn_fetch_messages(
                    self.cloud_session(),
                    self.cloud_chat_peer.clone(),
                    self.cloud_tx.clone(),
                    ctx.clone(),
                );
            }
        }
    }

    fn trigger_cloud_upload(&mut self, ctx: &egui::Context) {
        if !self.cloud_logged_in() {
            return;
        }
        let mut sanitized = serde_json::to_value(&self.save).unwrap_or(serde_json::Value::Null);
        if let Some(obj) = sanitized.as_object_mut() {
            // Never store auth tokens inside save_json
            obj.remove("cloud_access_token");
            obj.remove("cloud_refresh_token");
            obj.insert(
                "cloud_last_sync_at".into(),
                serde_json::Value::String(now_sync_timestamp()),
            );
        }
        let (done, total) = progress(&self.data.ores, &self.save.completed, None, None);
        let rarest_opt = self.rarest_discord_drop().cloned();
        let rarest = rarest_opt
            .as_ref()
            .map(|d| format!("{} ({})", d.display_name(), d.rarity_text))
            .unwrap_or_default();
        let rarest_val = rarest_opt.map(|d| d.rarity_value).unwrap_or(0.0);
        let display_name = if self.save.profile_name.trim().is_empty() {
            self.save.cloud_username.clone()
        } else {
            self.save.profile_name.trim().to_owned()
        };
        let mut keys: Vec<String> = self.save.completed.iter().cloned().collect();
        keys.sort();
        let bomb_solo_best = self
            .save
            .records
            .get("layer_bomb_solo")
            .copied()
            .unwrap_or(0) as u32;
        let encoded_avatar = badges::encode_avatar_data_uri(&self.save.profile_avatar)
            .unwrap_or_else(|| self.save.profile_avatar.clone());
        let profile = CloudProfile {
            id: self.save.cloud_user_id.clone(),
            username: self.save.cloud_username.clone(),
            display_name,
            completed_keys: keys,
            completed_count: done,
            total_count: total,
            rarest_drop: rarest,
            updated_at: String::new(),
            globals_count: self.count_globals(),
            rarest_value: rarest_val,
            blocks_mined: self.save.max_blocks_mined,
            bomb_solo_best,
            bomb_multi_wins: self.save.bomb_multi_wins,
            activity: self.current_activity_label(),
            last_seen_at: String::new(),
            active_title: self.active_title_display(),
            avatar_url: encoded_avatar,
            profile_theme: self.save.profile_theme.clone(),
            favorite_ores: self.save.favorite_ores.clone(),
            bio: self.save.profile_bio.trim().to_owned(),
        };
        self.cloud_busy = true;
        self.cloud_status = "Uploading save to cloud…".into();
        self.cloud_error = false;
        cloud::spawn_upload_save(
            self.cloud_session(),
            sanitized,
            profile,
            self.cloud_tx.clone(),
            ctx.clone(),
        );
    }

    pub(super) fn trigger_share_group_drops(&mut self, ctx: &egui::Context) {
        if !self.cloud_logged_in() {
            return;
        }
        let ore_tiers: HashMap<String, String> = self
            .data
            .ores
            .iter()
            .map(|o| (completion_key(&o.world, &o.name), displayed_tier(o).to_owned()))
            .collect();
        let uid = self.save.cloud_user_id.clone();
        let uname = if self.save.cloud_username.is_empty() {
            "Explorer".to_owned()
        } else {
            self.save.cloud_username.clone()
        };
        // Include ALL Globals + up to 50 most recent drops (deduplicated)
        let mut seen: HashSet<String> = HashSet::new();
        let mut selected: Vec<&discord::DiscordDrop> = Vec::new();
        for d in &self.save.discord_drops {
            let tier = ore_tiers.get(&d.ore_key).map(String::as_str).unwrap_or("");
            if is_global_drop(tier, d.variant) && seen.insert(d.message_id.clone()) {
                selected.push(d);
            }
        }
        for d in self.save.discord_drops.iter().take(50) {
            if seen.insert(d.message_id.clone()) {
                selected.push(d);
            }
        }
        let payload: Vec<GroupDrop> = selected
            .into_iter()
            .map(|d| {
                let tier = ore_tiers.get(&d.ore_key).cloned().unwrap_or_default();
                let rarity_text = match d.cave_label() {
                    Some(cave) if !d.rarity_text.to_lowercase().contains("cave") => {
                        format!("{} in {}", d.rarity_text, cave)
                    }
                    _ => d.rarity_text.clone(),
                };
                GroupDrop {
                    id: format!("{uid}:{}", d.message_id),
                    user_id: uid.clone(),
                    username: uname.clone(),
                    ore_name: d.ore_name.clone(),
                    ore_key: d.ore_key.clone(),
                    world: d.world.clone(),
                    tier,
                    variant: d.variant.label().to_owned(),
                    rarity_text,
                    rarity_value: d.rarity_value,
                    blocks_mined: d.blocks_mined,
                    event: d.event.clone(),
                    dropped_at: d.timestamp.clone(),
                    created_at: String::new(),
                }
            })
            .collect();
        self.cloud_busy = true;
        self.cloud_status = "Sharing drops to Global & Group Tracker…".into();
        self.cloud_error = false;
        cloud::spawn_push_group_drops(
            self.cloud_session(),
            payload,
            self.cloud_tx.clone(),
            ctx.clone(),
        );
    }

    pub(super) fn social(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        t::header(
            ui,
            "Social",
            "Friends, real-time chat, Global Track, Group Tracker, and Leaderboards.",
        );

        if self.social_tab == SocialTab::Account {
            self.social_tab = SocialTab::Friends;
        }

        let prev_tab = self.social_tab;
        ui.horizontal_wrapped(|ui| {
            let chat_lbl = if self.cloud_unread_chat {
                "🔔 Chat"
            } else {
                "Chat"
            };
            t::segmented(
                ui,
                &mut self.social_tab,
                &[
                    (SocialTab::Friends, "Friends"),
                    (SocialTab::Chat, chat_lbl),
                    (SocialTab::GlobalTrack, "🌍 Global Track"),
                    (SocialTab::GroupTracker, "Group Tracker"),
                    (SocialTab::Leaderboard, "🏆 Leaderboard"),
                ],
            );
            if !self.cloud_status.is_empty() {
                ui.add_space(10.0);
                ui.label(
                    RichText::new(&self.cloud_status)
                        .size(12.0)
                        .color(if self.cloud_error {
                            t::danger()
                        } else {
                            t::muted()
                        }),
                );
            }
        });
        if self.social_tab != prev_tab && self.cloud_logged_in() {
            let sess = self.cloud_session();
            match self.social_tab {
                SocialTab::Friends => {
                    cloud::spawn_fetch_friends(sess, self.cloud_tx.clone(), ctx.clone());
                }
                SocialTab::Chat => {
                    self.cloud_unread_chat = false;
                    cloud::spawn_fetch_messages(
                        sess,
                        self.cloud_chat_peer.clone(),
                        self.cloud_tx.clone(),
                        ctx.clone(),
                    );
                }
                SocialTab::GlobalTrack => {
                    cloud::spawn_fetch_group_drops(sess.clone(), self.cloud_tx.clone(), ctx.clone());
                    cloud::spawn_fetch_reactions(sess, self.cloud_tx.clone(), ctx.clone());
                }
                SocialTab::GroupTracker => {
                    cloud::spawn_fetch_friends(sess.clone(), self.cloud_tx.clone(), ctx.clone());
                    cloud::spawn_fetch_group_drops(sess.clone(), self.cloud_tx.clone(), ctx.clone());
                    cloud::spawn_fetch_reactions(sess, self.cloud_tx.clone(), ctx.clone());
                }
                SocialTab::Leaderboard => {
                    cloud::spawn_fetch_friends(sess.clone(), self.cloud_tx.clone(), ctx.clone());
                    cloud::spawn_fetch_leaderboard(sess, self.cloud_tx.clone(), ctx.clone());
                }
                SocialTab::Account => {}
            }
        }
        ui.add_space(12.0);

        if !self.cloud_logged_in() {
            t::card().inner_margin(Margin::same(18)).show(ui, |ui| {
                ui.set_width(ui.available_width().min(540.0));
                ui.label(
                    RichText::new("Sign in or create a free Cloud Account in Settings to use Friends, Chat, Global Track, Group Tracker, and Leaderboards.")
                        .color(t::muted()),
                );
                ui.add_space(10.0);
                if t::primary_button(ui, "Go to Settings → Cloud Account").clicked() {
                    self.page = Page::Settings;
                }
            });
            return;
        }

        match self.social_tab {
            SocialTab::Friends | SocialTab::Account => self.social_friends(ui, &ctx),
            SocialTab::Chat => self.social_chat(ui, &ctx),
            SocialTab::GlobalTrack => self.social_global_track(ui, &ctx),
            SocialTab::GroupTracker => self.social_group_tracker(ui, &ctx),
            SocialTab::Leaderboard => self.social_leaderboard(ui, &ctx),
        }
    }

    pub(super) fn social_account_card(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let max_w = ui.available_width();
        ui.vertical(|ui| {
            ui.set_width(max_w);
            if self.cloud_logged_in() {
                t::card().inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    t::section(ui, "☁ Cloud Account & Sync");
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!("@{}", self.save.cloud_username))
                                    .size(18.0)
                                    .strong()
                                    .color(t::accent()),
                            );
                            if !self.save.cloud_email.is_empty() {
                                ui.label(
                                    RichText::new(format!("·  {}", self.save.cloud_email))
                                        .size(13.0)
                                        .color(t::muted()),
                                );
                            }
                        });
                        ui.add_space(4.0);
                        let last_sync_lbl = if self.save.cloud_last_sync_at.is_empty() {
                            "Last cloud save: Never synced yet".to_owned()
                        } else {
                            format!("🕒 Last cloud save: {}", self.save.cloud_last_sync_at)
                        };
                        ui.label(
                            RichText::new(last_sync_lbl)
                                .size(12.5)
                                .color(if self.save.cloud_last_sync_at.is_empty() {
                                    t::faint()
                                } else {
                                    t::success()
                                }),
                        );
                        ui.add_space(12.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.cloud_busy,
                                    egui::Button::new("☁  Upload Save to Cloud"),
                                )
                                .clicked()
                            {
                                self.trigger_cloud_upload(ctx);
                            }
                            if ui
                                .add_enabled(
                                    !self.cloud_busy,
                                    egui::Button::new("⬇  Download Save from Cloud"),
                                )
                                .clicked()
                            {
                                self.cloud_busy = true;
                                self.cloud_status = "Downloading cloud save…".into();
                                self.cloud_error = false;
                                cloud::spawn_download_save(
                                    self.cloud_session(),
                                    self.cloud_tx.clone(),
                                    ctx.clone(),
                                );
                            }
                            if ui
                                .add_enabled(
                                    !self.cloud_busy,
                                    egui::Button::new("📡  Share Drops to Group"),
                                )
                                .clicked()
                            {
                                self.trigger_share_group_drops(ctx);
                            }
                        });
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(
                                "Upload your save before switching PCs, then sign in on your new PC and click Download Save from Cloud.",
                            )
                            .size(12.0)
                            .color(t::faint()),
                        );
                        ui.add_space(12.0);
                        if t::danger_button(ui, "Sign Out").clicked() {
                            self.save.cloud_access_token.clear();
                            self.save.cloud_refresh_token.clear();
                            self.save.cloud_user_id.clear();
                            self.save.cloud_email.clear();
                            self.save.cloud_username.clear();
                            self.cloud_friends.clear();
                            self.cloud_messages.clear();
                            self.cloud_group_drops.clear();
                            self.cloud_status = "Signed out.".into();
                            self.cloud_error = false;
                            self.persist();
                        }
                    });
                } else {
                    t::card().inner_margin(Margin::same(18)).show(ui, |ui| {
                        ui.set_width((max_w - 38.0).max(220.0));
                        t::segmented(
                            ui,
                            &mut self.cloud_signup_mode,
                            &[(false, "Sign In"), (true, "Create Account")],
                        );
                        ui.add_space(12.0);

                        if self.cloud_signup_mode {
                            ui.label(RichText::new("Username (unique, for friends & chat)").size(12.5).color(t::muted()));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.cloud_username_input)
                                    .desired_width(320.0)
                                    .hint_text("e.g. gregvreg"),
                            );
                            ui.add_space(8.0);
                        }

                        ui.label(RichText::new("Email").size(12.5).color(t::muted()));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.cloud_email_input)
                                .desired_width(320.0)
                                .hint_text("you@example.com"),
                        );
                        ui.add_space(8.0);

                        ui.label(RichText::new("Password (min 6 characters)").size(12.5).color(t::muted()));
                        let pw_resp = ui.add(
                            egui::TextEdit::singleline(&mut self.cloud_password_input)
                                .password(true)
                                .desired_width(320.0)
                                .hint_text("••••••••"),
                        );
                        let submit_enter = pw_resp.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        ui.add_space(12.0);

                        let label = if self.cloud_busy {
                            "Connecting…"
                        } else if self.cloud_signup_mode {
                            "Create Account"
                        } else {
                            "Sign In"
                        };
                        let clicked = ui
                            .add_enabled(!self.cloud_busy, egui::Button::new(RichText::new(label).strong()))
                            .clicked()
                            || (submit_enter && !self.cloud_busy);
                        if clicked {
                            self.cloud_busy = true;
                            self.cloud_error = false;
                            if self.cloud_signup_mode {
                                self.cloud_status = "Creating account…".into();
                                cloud::spawn_sign_up(
                                    self.cloud_email_input.clone(),
                                    self.cloud_password_input.clone(),
                                    self.cloud_username_input.clone(),
                                    self.save.profile_name.clone(),
                                    self.cloud_tx.clone(),
                                    ctx.clone(),
                                );
                            } else {
                                self.cloud_status = "Signing in…".into();
                                cloud::spawn_sign_in(
                                    self.cloud_email_input.clone(),
                                    self.cloud_password_input.clone(),
                                    self.save.profile_name.clone(),
                                    self.cloud_tx.clone(),
                                    ctx.clone(),
                                );
                            }
                        }
                    });
                }
            });
    }

    fn social_friends(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.cloud_add_friend_input)
                    .desired_width(220.0)
                    .hint_text("Friend's @username…"),
            );
            if t::primary_button(ui, "Add Friend").clicked() && !self.cloud_busy {
                let target = self.cloud_add_friend_input.trim().trim_start_matches('@').to_owned();
                if !target.is_empty() {
                    self.cloud_busy = true;
                    self.cloud_status = format!("Sending request to @{target}…");
                    cloud::spawn_add_friend_by_username(
                        self.cloud_session(),
                        target,
                        self.cloud_tx.clone(),
                        ctx.clone(),
                    );
                    self.cloud_add_friend_input.clear();
                }
            }
            if ui.button("↻ Refresh").clicked() {
                cloud::spawn_fetch_friends(self.cloud_session(), self.cloud_tx.clone(), ctx.clone());
            }
        });
        ui.add_space(10.0);

        let friends = self.cloud_friends.clone();
        let incoming: Vec<_> = friends
            .iter()
            .filter(|f| f.status == "pending" && f.is_incoming)
            .collect();
        let outgoing: Vec<_> = friends
            .iter()
            .filter(|f| f.status == "pending" && !f.is_incoming)
            .collect();
        let accepted: Vec<_> = friends.iter().filter(|f| f.status == "accepted").collect();

        ScrollArea::vertical()
            .id_salt("social-friends-list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let max_w = (ui.available_width() - 4.0).max(260.0);
                ui.set_max_width(max_w);

                if !incoming.is_empty() {
                    t::section(ui, &format!("Incoming Requests ({})", incoming.len()));
                    for f in incoming {
                        t::card().inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                            ui.set_width((max_w - 30.0).max(220.0));
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("@{}", f.profile.username))
                                        .size(14.5)
                                        .strong()
                                        .color(t::text()),
                                );
                                ui.label(
                                    RichText::new(&f.profile.display_name)
                                        .size(12.5)
                                        .color(t::muted()),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if t::danger_button(ui, "Decline").clicked() {
                                        cloud::spawn_remove_friend(
                                            self.cloud_session(),
                                            f.friendship_id.clone(),
                                            self.cloud_tx.clone(),
                                            ctx.clone(),
                                        );
                                    }
                                    if t::primary_button(ui, "Accept").clicked() {
                                        cloud::spawn_accept_friend(
                                            self.cloud_session(),
                                            f.friendship_id.clone(),
                                            self.cloud_tx.clone(),
                                            ctx.clone(),
                                        );
                                    }
                                });
                            });
                        });
                        ui.add_space(6.0);
                    }
                    ui.add_space(8.0);
                }

                t::section(ui, &format!("Friends ({})", accepted.len()));
                if accepted.is_empty() {
                    ui.label(
                        RichText::new("No friends added yet. Search by @username above!")
                            .color(t::faint()),
                    );
                } else {
                    for f in accepted {
                        let av_tex = self.resolve_profile_avatar(ctx, &f.profile.avatar_url);
                        let ptheme = badges::profile_theme(if f.profile.profile_theme.is_empty() {
                            "cobalt"
                        } else {
                            &f.profile.profile_theme
                        });
                        t::card().inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                            ui.set_width((max_w - 30.0).max(220.0));
                            ui.horizontal(|ui| {
                                let (av_rect, av_resp) = ui.allocate_exact_size(
                                    egui::Vec2::splat(36.0),
                                    egui::Sense::click(),
                                );
                                badges::paint_avatar(
                                    ui,
                                    av_rect,
                                    av_tex.as_ref(),
                                    &f.profile.username,
                                    ptheme.accent,
                                );
                                if av_resp
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(format!("View @{}'s full profile", f.profile.username))
                                    .clicked()
                                {
                                    self.cloud_view_profile = Some(f.profile.clone());
                                    cloud::spawn_fetch_profile_by_id(
                                        self.cloud_session(),
                                        f.profile.id.clone(),
                                        self.cloud_tx.clone(),
                                        ctx.clone(),
                                    );
                                }
                                ui.add_space(6.0);
                                ui.vertical(|ui| {
                                    let (online, presence_lbl) = v22::format_presence(
                                        &f.profile.last_seen_at,
                                        &f.profile.activity,
                                    );
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new("●")
                                                .size(11.0)
                                                .color(if online {
                                                    t::success()
                                                } else {
                                                    t::faint()
                                                }),
                                        );
                                        let name_resp = ui
                                            .add(
                                                egui::Label::new(
                                                    RichText::new(format!("@{}", f.profile.username))
                                                        .size(15.0)
                                                        .strong()
                                                        .color(t::text()),
                                                )
                                                .sense(egui::Sense::click()),
                                            )
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .on_hover_text(format!(
                                                "View @{}'s full profile",
                                                f.profile.username
                                            ));
                                        if name_resp.clicked() {
                                            self.cloud_view_profile = Some(f.profile.clone());
                                            cloud::spawn_fetch_profile_by_id(
                                                self.cloud_session(),
                                                f.profile.id.clone(),
                                                self.cloud_tx.clone(),
                                                ctx.clone(),
                                            );
                                        }
                                        if !f.profile.active_title.is_empty() {
                                            ui.label(
                                                RichText::new(&f.profile.active_title)
                                                    .size(11.0)
                                                    .strong()
                                                    .color(t::gold()),
                                            );
                                        }
                                        if f.profile.total_count > 0 {
                                            ui.label(
                                                RichText::new(format!(
                                                    "·  {}/{} blocks",
                                                    f.profile.completed_count,
                                                    f.profile.total_count
                                                ))
                                                .size(12.0)
                                                .color(t::accent()),
                                            );
                                        }
                                    });
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(presence_lbl)
                                                .size(11.5)
                                                .color(if online { t::success() } else { t::faint() }),
                                        );
                                        if !f.profile.rarest_drop.is_empty() {
                                            ui.label(
                                                RichText::new(format!(
                                                    "·  Rarest: {}",
                                                    f.profile.rarest_drop
                                                ))
                                                .size(11.5)
                                                .color(t::gold()),
                                            );
                                        }
                                    });
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.small_button("✕").on_hover_text("Remove friend").clicked() {
                                        cloud::spawn_remove_friend(
                                            self.cloud_session(),
                                            f.friendship_id.clone(),
                                            self.cloud_tx.clone(),
                                            ctx.clone(),
                                        );
                                    }
                                    if ui.button("Chat").clicked() {
                                        self.cloud_chat_peer = Some(f.profile.id.clone());
                                        self.social_tab = SocialTab::Chat;
                                        cloud::spawn_fetch_messages(
                                            self.cloud_session(),
                                            self.cloud_chat_peer.clone(),
                                            self.cloud_tx.clone(),
                                            ctx.clone(),
                                        );
                                    }
                                    if ui.button("Profile").clicked() {
                                        self.cloud_view_profile = Some(f.profile.clone());
                                        cloud::spawn_fetch_profile_by_id(
                                            self.cloud_session(),
                                            f.profile.id.clone(),
                                            self.cloud_tx.clone(),
                                            ctx.clone(),
                                        );
                                    }
                                    if t::primary_button(ui, "Compare").clicked() {
                                        self.friend_name = format!("@{}", f.profile.username);
                                        self.friend_completed =
                                            f.profile.completed_keys.iter().cloned().collect();
                                        self.friend_loaded = true;
                                        self.friend_status = format!(
                                            "Live cloud comparison with @{}",
                                            f.profile.username
                                        );
                                        self.friend_compare_open = true;
                                    }
                                });
                            });
                        });
                        ui.add_space(6.0);
                    }
                }

                if !outgoing.is_empty() {
                    ui.add_space(10.0);
                    t::section(ui, &format!("Pending Sent ({})", outgoing.len()));
                    for f in outgoing {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("@{} (pending)", f.profile.username))
                                    .size(12.5)
                                    .color(t::muted()),
                            );
                            if ui.small_button("Cancel").clicked() {
                                cloud::spawn_remove_friend(
                                    self.cloud_session(),
                                    f.friendship_id.clone(),
                                    self.cloud_tx.clone(),
                                    ctx.clone(),
                                );
                            }
                        });
                    }
                }
            });
    }

    fn social_chat(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        self.cloud_unread_chat = false;
        if let Some(latest_id) = self
            .cloud_messages
            .iter()
            .rev()
            .find(|m| m.sender_id != self.save.cloud_user_id)
            .map(|m| m.id.clone())
        {
            self.cloud_last_seen_msg_id = latest_id;
        }

        let accepted: Vec<CloudProfile> = self
            .cloud_friends
            .iter()
            .filter(|f| f.status == "accepted")
            .map(|f| f.profile.clone())
            .collect();

        // Channel bar (Global + Friends DMs)
        let prev_peer = self.cloud_chat_peer.clone();
        ui.horizontal_wrapped(|ui| {
            let global_active = self.cloud_chat_peer.is_none();
            let gbtn = egui::Button::new(
                RichText::new("# Global Chat")
                    .size(12.5)
                    .strong()
                    .color(if global_active {
                        egui::Color32::from_rgb(16, 18, 22)
                    } else {
                        t::text()
                    }),
            )
            .fill(if global_active { t::accent() } else { t::raised() })
            .corner_radius(CornerRadius::same(255));
            if ui.add(gbtn).clicked() {
                self.cloud_chat_peer = None;
            }
            for f in &accepted {
                let active = self.cloud_chat_peer.as_deref() == Some(f.id.as_str());
                let fbtn = egui::Button::new(
                    RichText::new(format!("@{}", f.username))
                        .size(12.5)
                        .strong()
                        .color(if active {
                            egui::Color32::from_rgb(16, 18, 22)
                        } else {
                            t::text()
                        }),
                )
                .fill(if active { t::accent() } else { t::raised() })
                .corner_radius(CornerRadius::same(255));
                if ui.add(fbtn).clicked() {
                    self.cloud_chat_peer = Some(f.id.clone());
                }
            }
            ui.add_space(6.0);
            if ui.small_button("↻ Refresh").clicked() {
                cloud::spawn_fetch_messages(
                    self.cloud_session(),
                    self.cloud_chat_peer.clone(),
                    self.cloud_tx.clone(),
                    ctx.clone(),
                );
            }
        });
        if self.cloud_chat_peer != prev_peer {
            self.cloud_messages.clear();
            self.cloud_reply_to = None;
            self.cloud_chat_jump_to = None;
            self.cloud_chat_highlight = None;
            cloud::spawn_fetch_messages(
                self.cloud_session(),
                self.cloud_chat_peer.clone(),
                self.cloud_tx.clone(),
                ctx.clone(),
            );
        }
        ui.add_space(8.0);

        // Expire reply highlight after 2s
        if let Some((_, until)) = &self.cloud_chat_highlight {
            if Instant::now() >= *until {
                self.cloud_chat_highlight = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
        }

        // Compute @mention autocomplete candidates when user types "@..."
        let mention_prefix: Option<String> = self
            .cloud_chat_input
            .split_whitespace()
            .last()
            .and_then(|w| w.strip_prefix('@'))
            .map(|s| s.to_lowercase());
        let mut mention_candidates: Vec<String> = Vec::new();
        if let Some(ref mp) = mention_prefix {
            let mut seen_u: HashSet<String> = HashSet::new();
            let mut add_u = |u: &str| {
                let clean = u.trim().trim_start_matches('@');
                let lower = clean.to_lowercase();
                if !clean.is_empty()
                    && (mp.is_empty() || lower.starts_with(mp))
                    && seen_u.insert(lower)
                {
                    mention_candidates.push(clean.to_owned());
                }
            };
            for f in &accepted {
                add_u(&f.username);
            }
            for p in &self.cloud_leaderboard {
                add_u(&p.username);
            }
            for m in self.cloud_messages.iter().rev() {
                add_u(&m.sender_name);
            }
            mention_candidates.truncate(6);
        }

        // Strictly reserve bottom height for composer + optional drawers so the input bar NEVER clips below the viewport
        let reply_h = if self.cloud_reply_to.is_some() { 34.0 } else { 0.0 };
        let mention_h = if !mention_candidates.is_empty() { 34.0 } else { 0.0 };
        let drawer_h = if self.cloud_emoji_open {
            116.0
        } else if self.cloud_ore_picker_open {
            94.0
        } else {
            0.0
        };
        let composer_h = 60.0_f32;
        let frame_overhead = 32.0_f32;
        let feed_h = (ui.available_height()
            - composer_h
            - reply_h
            - mention_h
            - drawer_h
            - frame_overhead)
            .max(120.0);

        let mut reply_click: Option<(String, String, String)> = None;
        let mut jump_click: Option<String> = None;
        let mut profile_click: Option<String> = None;
        let mut delete_click: Option<String> = None;
        let mut join_room_click: Option<String> = None;
        let mut join_duel_click: Option<String> = None;

        // Auto-populate cloud_profile_cache once so all chatters' PPs are known
        if self.cloud_leaderboard.is_empty() && !self.peer_avatar_loading.contains("__lb_prefetched__") {
            self.peer_avatar_loading.insert("__lb_prefetched__".into());
            cloud::spawn_fetch_leaderboard(
                self.cloud_session(),
                self.cloud_tx.clone(),
                ctx.clone(),
            );
        }

        // Pre-resolve circular PPs for all senders in this chat
        let own_av_src = self.save.profile_avatar.clone();
        let own_av_tex = if let Some(ore_name) = own_av_src.strip_prefix("ore:") {
            self.icons.get(ore_name).cloned()
        } else if self.avatar_texture.is_some() {
            self.avatar_texture.clone()
        } else if !own_av_src.is_empty() {
            self.resolve_profile_avatar(ctx, &own_av_src)
        } else {
            None
        };
        let mut sender_av_srcs: HashMap<String, String> = HashMap::new();
        for m in &self.cloud_messages {
            if m.sender_id != self.save.cloud_user_id && !sender_av_srcs.contains_key(&m.sender_id)
            {
                if let Some(p) = self.cloud_profile_cache.get(&m.sender_id) {
                    if !p.avatar_url.is_empty() {
                        sender_av_srcs.insert(m.sender_id.clone(), p.avatar_url.clone());
                    }
                }
            }
        }
        let mut sender_pps: HashMap<String, Option<egui::TextureHandle>> = HashMap::new();
        sender_pps.insert(self.save.cloud_user_id.clone(), own_av_tex);
        for (uid, src) in sender_av_srcs {
            let tex = self.resolve_profile_avatar(ctx, &src);
            sender_pps.insert(uid, tex);
        }

        let my_ping = format!(
            "@{}",
            self.save.cloud_username.trim().trim_start_matches('@')
        )
        .to_lowercase();
        let jump_target = self.cloud_chat_jump_to.clone();
        let highlight_id = self.cloud_chat_highlight.as_ref().map(|(id, _)| id.clone());
        let mut jumped = false;

        // Pre-index messages for legacy reply lookup (when reply doesn't contain [#id])
        let msgs_snapshot: Vec<(String, String, String)> = self
            .cloud_messages
            .iter()
            .map(|m| {
                let body = m
                    .body
                    .strip_prefix("> ")
                    .and_then(|r| r.split_once('\n').map(|(_, b)| b))
                    .unwrap_or(m.body.as_str());
                (m.id.clone(), m.sender_name.clone(), body.to_owned())
            })
            .collect();

        t::card().inner_margin(Margin::same(12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::vertical()
                .id_salt("social-chat-feed")
                .min_scrolled_height(feed_h)
                .max_height(feed_h)
                .stick_to_bottom(jump_target.is_none())
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let avail = (ui.available_width() - 12.0).max(200.0);
                    if self.cloud_messages.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(28.0);
                            ui.label(
                                RichText::new("No messages yet — break the ice! 💬")
                                    .size(13.0)
                                    .color(t::faint()),
                            );
                        });
                    } else {
                        for m in &self.cloud_messages {
                            let is_me = m.sender_id == self.save.cloud_user_id;
                            let is_highlighted = highlight_id.as_deref() == Some(m.id.as_str());
                            let time_hhmm = m.created_at.get(11..16).unwrap_or("");
                            let bubble_max = (avail * 0.78).clamp(220.0, 580.0);

                            // Detect Layer Bomb / Quiz Duel invite codes
                            let invite_code = m.body.find("Join room: ").and_then(|pos| {
                                let after = &m.body[pos + "Join room: ".len()..];
                                let code: String = after
                                    .chars()
                                    .take_while(|c| c.is_ascii_alphanumeric())
                                    .collect();
                                (code.len() == 6).then_some(code)
                            });
                            let duel_code = m.body.find("Join duel: ").and_then(|pos| {
                                let after = &m.body[pos + "Join duel: ".len()..];
                                let code: String = after
                                    .chars()
                                    .take_while(|c| c.is_ascii_alphanumeric())
                                    .collect();
                                (code.len() == 6).then_some(code)
                            });

                            // Parse reply header: "> @user [#id]: snippet\nbody" or legacy "> @user: snippet\nbody"
                            let (reply_display, reply_target_id, main_body) =
                                if let Some(rest) = m.body.strip_prefix("> ") {
                                    if let Some((q, b)) = rest.split_once('\n') {
                                        let (clean_q, tid) = if let Some(open) = q.find(" [#") {
                                            if let Some(close) = q[open + 3..].find(']') {
                                                let id_str = &q[open + 3..open + 3 + close];
                                                let mut cleaned = String::new();
                                                cleaned.push_str(&q[..open]);
                                                cleaned.push_str(&q[open + 3 + close + 1..]);
                                                (cleaned, Some(id_str.to_owned()))
                                            } else {
                                                (q.to_owned(), None)
                                            }
                                        } else {
                                            // Legacy reply: find matching message by @user + snippet
                                            let found_id = q
                                                .strip_prefix('@')
                                                .and_then(|r| r.split_once(": "))
                                                .and_then(|(ru, snip)| {
                                                    msgs_snapshot
                                                        .iter()
                                                        .rev()
                                                        .find(|(_, u, body)| {
                                                            u.eq_ignore_ascii_case(ru.trim())
                                                                && !snip.is_empty()
                                                                && body.starts_with(snip)
                                                        })
                                                        .map(|(id, _, _)| id.clone())
                                                });
                                            (q.to_owned(), found_id)
                                        };
                                        (Some(clean_q), tid, b)
                                    } else {
                                        (None, None, m.body.as_str())
                                    }
                                } else {
                                    (None, None, m.body.as_str())
                                };

                            let pings_me = !is_me
                                && my_ping.len() > 1
                                && main_body.to_lowercase().contains(&my_ping);
                            let layout = if is_me {
                                Layout::right_to_left(Align::TOP)
                            } else {
                                Layout::left_to_right(Align::TOP)
                            };
                            let row_resp = ui.with_layout(layout, |ui| {
                                let fill_col = if is_highlighted {
                                    t::gold().gamma_multiply(0.26)
                                } else if pings_me {
                                    t::gold().gamma_multiply(0.15)
                                } else if is_me {
                                    t::accent().gamma_multiply(0.16)
                                } else {
                                    t::raised()
                                };
                                let stroke_col = if is_highlighted || pings_me {
                                    t::gold()
                                } else if is_me {
                                    t::accent().gamma_multiply(0.45)
                                } else {
                                    t::border()
                                };
                                Frame::new()
                                    .fill(fill_col)
                                    .stroke(Stroke::new(
                                        if is_highlighted || pings_me {
                                            1.6_f32
                                        } else {
                                            1.0_f32
                                        },
                                        stroke_col,
                                    ))
                                    .corner_radius(CornerRadius::same(12))
                                    .inner_margin(Margin::symmetric(12, 8))
                                    .show(ui, |ui| {
                                        ui.set_max_width(bubble_max);
                                        ui.vertical(|ui| {
                                            // Discord-style clickable reply quote bar
                                            if let Some(q) = reply_display {
                                                Frame::new()
                                                    .fill(t::sunken())
                                                    .stroke(Stroke::new(
                                                        1.0_f32,
                                                        t::accent().gamma_multiply(0.35),
                                                    ))
                                                    .corner_radius(CornerRadius::same(6))
                                                    .inner_margin(Margin::symmetric(8, 4))
                                                    .show(ui, |ui| {
                                                        ui.horizontal_wrapped(|ui| {
                                                            ui.label(
                                                                RichText::new(format!("↩ {q}"))
                                                                    .size(11.0)
                                                                    .italics()
                                                                    .color(t::muted()),
                                                            );
                                                            if let Some(tid) = reply_target_id {
                                                                if ui
                                                                    .add(
                                                                        egui::Button::new(
                                                                            RichText::new(
                                                                                "↗ Voir le message",
                                                                            )
                                                                            .size(10.5)
                                                                            .strong()
                                                                            .color(t::accent()),
                                                                        )
                                                                        .frame(false),
                                                                    )
                                                                    .on_hover_cursor(
                                                                        egui::CursorIcon::PointingHand,
                                                                    )
                                                                    .clicked()
                                                                {
                                                                    jump_click = Some(tid);
                                                                }
                                                            }
                                                        });
                                                    });
                                                ui.add_space(4.0);
                                            }

                                            // Sender header + real circular PP + clickable @username + timestamp + actions
                                            ui.horizontal(|ui| {
                                                let av_col = if is_me { t::accent() } else { t::gold() };
                                                let (av_r, av_resp) = ui.allocate_exact_size(
                                                    egui::vec2(28.0, 28.0),
                                                    egui::Sense::click(),
                                                );
                                                let pp_tex = sender_pps
                                                    .get(&m.sender_id)
                                                    .and_then(|o| o.as_ref());
                                                badges::paint_avatar(
                                                    ui,
                                                    av_r,
                                                    pp_tex,
                                                    &m.sender_name,
                                                    av_col,
                                                );
                                                let name_resp = ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new(format!(
                                                                "@{}",
                                                                m.sender_name
                                                            ))
                                                            .size(12.0)
                                                            .strong()
                                                            .color(av_col),
                                                        )
                                                        .frame(false),
                                                    )
                                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                    .on_hover_text("View full profile");
                                                if av_resp
                                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                    .on_hover_text("View full profile")
                                                    .clicked()
                                                    || name_resp.clicked()
                                                {
                                                    profile_click = Some(m.sender_id.clone());
                                                }
                                                if pings_me {
                                                    ui.label(
                                                        RichText::new("🔔 Ping")
                                                            .size(10.0)
                                                            .strong()
                                                            .color(t::gold()),
                                                    );
                                                }
                                                if !time_hhmm.is_empty() {
                                                    ui.label(
                                                        RichText::new(time_hhmm)
                                                            .size(10.5)
                                                            .monospace()
                                                            .color(t::faint()),
                                                    );
                                                }
                                                ui.add_space(6.0);
                                                if ui
                                                    .small_button("↩")
                                                    .on_hover_text("Reply")
                                                    .clicked()
                                                {
                                                    let snippet: String =
                                                        main_body.chars().take(48).collect();
                                                    reply_click = Some((
                                                        m.id.clone(),
                                                        m.sender_name.clone(),
                                                        snippet,
                                                    ));
                                                }
                                                if is_me
                                                    && ui
                                                        .small_button("🗑")
                                                        .on_hover_text("Delete message")
                                                        .clicked()
                                                {
                                                    delete_click = Some(m.id.clone());
                                                }
                                            });
                                            ui.add_space(2.0);
                                            ui.label(
                                                RichText::new(main_body)
                                                    .size(13.5)
                                                    .color(t::text()),
                                            );
                                            if let Some(code) = invite_code {
                                                ui.add_space(5.0);
                                                if t::primary_button(
                                                    ui,
                                                    &format!("💣 Join Layer Bomb ({code})"),
                                                )
                                                .clicked()
                                                {
                                                    join_room_click = Some(code);
                                                }
                                            }
                                            if let Some(code) = duel_code {
                                                ui.add_space(5.0);
                                                if t::primary_button(
                                                    ui,
                                                    &format!("⚔️ Join Quiz Duel ({code})"),
                                                )
                                                .clicked()
                                                {
                                                    join_duel_click = Some(code);
                                                }
                                            }
                                        });
                                    });
                            });
                            if jump_target.as_deref() == Some(m.id.as_str()) {
                                row_resp.response.scroll_to_me(Some(Align::Center));
                                jumped = true;
                            }
                            ui.add_space(6.0);
                        }
                    }
                });
        });

        if jumped {
            self.cloud_chat_jump_to = None;
        }
        if let Some(uid) = profile_click {
            if uid == self.save.cloud_user_id {
                self.page = Page::Profile;
                return;
            }
            if let Some(cached) = self.cloud_profile_cache.get(&uid).cloned() {
                self.cloud_view_profile = Some(cached);
            }
            cloud::spawn_fetch_profile_by_id(
                self.cloud_session(),
                uid,
                self.cloud_tx.clone(),
                ctx.clone(),
            );
        }
        if let Some(tid) = jump_click {
            self.cloud_chat_jump_to = Some(tid.clone());
            self.cloud_chat_highlight = Some((tid, Instant::now() + Duration::from_secs(2)));
        }
        if let Some(r) = reply_click {
            self.cloud_reply_to = Some(r);
        }
        if let Some(id) = delete_click {
            cloud::spawn_delete_message(
                self.cloud_session(),
                id,
                self.cloud_chat_peer.clone(),
                self.cloud_tx.clone(),
                ctx.clone(),
            );
        }
        if let Some(code) = join_room_click {
            self.join_bomb_room_by_code(ctx, code);
            return;
        }
        if let Some(code) = join_duel_click {
            self.join_duel_room_by_code(ctx, code);
            return;
        }

        // @mention autocomplete bar
        if !mention_candidates.is_empty() {
            ui.add_space(4.0);
            Frame::new()
                .fill(t::raised())
                .stroke(Stroke::new(1.0_f32, t::gold().gamma_multiply(0.45)))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("🔔 Ping:").size(11.5).color(t::gold()));
                        for uname in &mention_candidates {
                            if ui.small_button(format!("@{uname}")).clicked() {
                                if let Some(at_pos) = self.cloud_chat_input.rfind('@') {
                                    self.cloud_chat_input.truncate(at_pos);
                                }
                                self.cloud_chat_input.push_str(&format!("@{uname} "));
                            }
                        }
                    });
                });
        }

        // Reply banner
        if let Some((_, ref r_user, ref r_snip)) = self.cloud_reply_to.clone() {
            ui.add_space(4.0);
            Frame::new()
                .fill(t::raised())
                .stroke(Stroke::new(1.0_f32, t::accent().gamma_multiply(0.55)))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("↩ Replying to @{r_user}: {r_snip}"))
                                .size(11.5)
                                .color(t::muted()),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("✕").clicked() {
                                self.cloud_reply_to = None;
                            }
                        });
                    });
                });
        }

        // Upgraded Categorized Emoji Picker Drawer
        if self.cloud_emoji_open {
            ui.add_space(4.0);
            t::card().inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                const CATS: &[(&str, &[&str])] = &[
                    (
                        "😀 Faces",
                        &[
                            "😀", "😂", "🤣", "😎", "🥳", "🤯", "😱", "😭", "😤", "🤔", "🫡", "😈",
                            "💀", "🤡", "🥶", "🫠",
                        ],
                    ),
                    (
                        "⛏ REx",
                        &[
                            "⛏", "💎", "🌍", "⚡", "🌌", "✨", "🌟", "💫", "🔮", "💣", "⚔️", "🏆",
                            "👑", "🎖", "🍀", "🎯",
                        ],
                    ),
                    (
                        "🔥 Hype",
                        &[
                            "🔥", "🚀", "💥", "💯", "🙌", "👏", "🤝", "👍", "👎", "👀", "❤️", "💜",
                            "💚", "💙", "🖤", "⚡",
                        ],
                    ),
                    (
                        "🎉 Fun",
                        &[
                            "🎉", "🎊", "🎁", "🎲", "🕹️", "🔔", "📢", "💬", "📸", "🧭", "🛡️", "🧪",
                            "GG", "W", "L", "RNG",
                        ],
                    ),
                ];
                ui.horizontal(|ui| {
                    for (idx, (label, _)) in CATS.iter().enumerate() {
                        let active = self.cloud_emoji_tab == idx;
                        let btn = egui::Button::new(
                            RichText::new(*label)
                                .size(11.5)
                                .strong()
                                .color(if active {
                                    egui::Color32::from_rgb(16, 18, 22)
                                } else {
                                    t::muted()
                                }),
                        )
                        .fill(if active { t::accent() } else { t::sunken() })
                        .corner_radius(CornerRadius::same(255));
                        if ui.add(btn).clicked() {
                            self.cloud_emoji_tab = idx;
                        }
                    }
                });
                ui.add_space(5.0);
                let emojis = CATS
                    .get(self.cloud_emoji_tab)
                    .map(|(_, list)| *list)
                    .unwrap_or(CATS[0].1);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                    for em in emojis {
                        let eb = egui::Button::new(RichText::new(*em).size(15.5))
                            .fill(t::raised())
                            .corner_radius(CornerRadius::same(6));
                        if ui.add(eb).clicked() {
                            self.cloud_chat_input.push_str(em);
                        }
                    }
                });
            });
        } else if self.cloud_ore_picker_open {
            // Share Ore quick-mention drawer
            ui.add_space(4.0);
            t::card().inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("💎 Share Block:").size(12.0).color(t::accent()));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.cloud_ore_search)
                            .desired_width(200.0)
                            .hint_text("Search block name…"),
                    );
                });
                ui.add_space(4.0);
                let q = self.cloud_ore_search.trim().to_lowercase();
                let mut matches: Vec<(String, String)> = Vec::new();
                for o in &self.data.ores {
                    if q.is_empty() || o.name.to_lowercase().contains(&q) {
                        matches.push((o.name.clone(), Self::rarity(o.rarity)));
                        if matches.len() >= 6 {
                            break;
                        }
                    }
                }
                ui.horizontal_wrapped(|ui| {
                    for (name, rar) in matches {
                        if ui.small_button(format!("{name} ({rar})")).clicked() {
                            self.cloud_chat_input
                                .push_str(&format!("[💎 {name} — {rar}] "));
                            self.cloud_ore_picker_open = false;
                            self.cloud_ore_search.clear();
                        }
                    }
                });
            });
        }

        // Pinned bottom composer bar
        ui.add_space(6.0);
        t::card().inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let emoji_btn = egui::Button::new(RichText::new("😀").size(16.0))
                    .fill(if self.cloud_emoji_open {
                        t::accent().gamma_multiply(0.25)
                    } else {
                        t::raised()
                    })
                    .corner_radius(CornerRadius::same(7));
                if ui.add(emoji_btn).on_hover_text("Emoji picker").clicked() {
                    self.cloud_emoji_open = !self.cloud_emoji_open;
                    self.cloud_ore_picker_open = false;
                }
                let ore_btn = egui::Button::new(RichText::new("💎").size(16.0))
                    .fill(if self.cloud_ore_picker_open {
                        t::accent().gamma_multiply(0.25)
                    } else {
                        t::raised()
                    })
                    .corner_radius(CornerRadius::same(7));
                if ui
                    .add(ore_btn)
                    .on_hover_text("Share a block in chat")
                    .clicked()
                {
                    self.cloud_ore_picker_open = !self.cloud_ore_picker_open;
                    self.cloud_emoji_open = false;
                }
                let input_w = (ui.available_width() - 92.0).max(120.0);
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.cloud_chat_input)
                        .desired_width(input_w)
                        .hint_text(if self.cloud_chat_peer.is_none() {
                            "Message #Global Chat…"
                        } else {
                            "Send a direct message…"
                        }),
                );
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (t::primary_button(ui, "Send").clicked() || enter)
                    && !self.cloud_chat_input.trim().is_empty()
                {
                    let raw_msg = std::mem::take(&mut self.cloud_chat_input);
                    let final_msg = if let Some((rid, ru, rs)) = self.cloud_reply_to.take() {
                        format!("> @{ru} [#{rid}]: {rs}\n{raw_msg}")
                    } else {
                        raw_msg
                    };
                    cloud::spawn_send_message(
                        self.cloud_session(),
                        self.cloud_chat_peer.clone(),
                        final_msg,
                        self.cloud_tx.clone(),
                        ctx.clone(),
                    );
                    resp.request_focus();
                }
            });
        });
    }

    pub(super) fn friend_profile_modal(&mut self, ctx: &egui::Context) {
        let Some(prof) = self.cloud_view_profile.clone() else {
            return;
        };
        let mut close = false;
        let mut open_compare = false;
        let mut open_chat = false;

        let fset: HashSet<String> = prof.completed_keys.iter().cloned().collect();
        let world_list = worlds(&self.data);
        let all_layers = layers(&self.data, "All");
        let (done, total) = progress(&self.data.ores, &fset, None, None);
        let earned_worlds: Vec<String> = world_list
            .iter()
            .filter(|w| {
                let (d, tt) = progress(&self.data.ores, &fset, Some(w), None);
                tt > 0 && d == tt
            })
            .cloned()
            .collect();
        let earned_layers: Vec<(String, String)> = all_layers
            .iter()
            .filter(|(w, l)| {
                let (d, tt) = progress(&self.data.ores, &fset, Some(w), Some(l));
                tt > 0 && d == tt
            })
            .cloned()
            .collect();
        let title_info = badges::player_title(
            earned_worlds.len(),
            world_list.len(),
            earned_layers.len(),
        );
        let pct = (ratio(done, total) * 100.0).round() as usize;
        let ptheme = badges::profile_theme(if prof.profile_theme.is_empty() {
            "cobalt"
        } else {
            &prof.profile_theme
        });
        let avatar_tex = self.resolve_profile_avatar(ctx, &prof.avatar_url);
        let handle = format!("@{}", prof.username.trim().trim_start_matches('@'));
        let show_separate_display = !prof.display_name.trim().is_empty()
            && !prof
                .display_name
                .trim()
                .trim_start_matches('@')
                .eq_ignore_ascii_case(prof.username.trim().trim_start_matches('@'));

        let modal = egui::Modal::new(egui::Id::new("friend-profile-modal"))
            .frame(t::card().inner_margin(Margin::same(16)))
            .show(ctx, |ui| {
                let mw = 660.0_f32;
                ui.set_min_width(mw);
                ui.set_max_width(mw);
                ScrollArea::vertical()
                    .id_salt("friend-full-profile-scroll")
                    .max_height(600.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        // Full Discord-style Profile Banner Card (same as own Profile)
                        Frame::new()
                            .fill(ptheme.card_tint)
                            .stroke(Stroke::new(1.5_f32, ptheme.border))
                            .corner_radius(CornerRadius::same(12))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                let card_w = ui.available_width();
                                let (banner_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(card_w, 60.0),
                                    egui::Sense::hover(),
                                );
                                badges::paint_profile_banner(ui, banner_rect, 12, ptheme);

                                Frame::new()
                                    .inner_margin(Margin::symmetric(18, 14))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let (av_rect, _) = ui.allocate_exact_size(
                                                egui::Vec2::splat(72.0),
                                                egui::Sense::hover(),
                                            );
                                            badges::paint_avatar(
                                                ui,
                                                av_rect,
                                                avatar_tex.as_ref(),
                                                &prof.username,
                                                ptheme.accent,
                                            );
                                            ui.add_space(12.0);
                                            ui.vertical(|ui| {
                                                ui.horizontal_wrapped(|ui| {
                                                    let heading = if show_separate_display {
                                                        prof.display_name.clone()
                                                    } else {
                                                        handle.clone()
                                                    };
                                                    ui.label(
                                                        RichText::new(&heading)
                                                            .size(20.0)
                                                            .strong()
                                                            .color(egui::Color32::from_rgb(
                                                                238, 240, 245,
                                                            )),
                                                    );
                                                    if show_separate_display {
                                                        ui.label(
                                                            RichText::new(&handle)
                                                                .size(13.0)
                                                                .color(egui::Color32::from_rgb(
                                                                    156, 166, 184,
                                                                )),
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
                                                    if !prof.active_title.is_empty() {
                                                        Frame::new()
                                                            .fill(t::gold().gamma_multiply(0.18))
                                                            .corner_radius(CornerRadius::same(255))
                                                            .inner_margin(Margin::symmetric(8, 2))
                                                            .show(ui, |ui| {
                                                                ui.label(
                                                                    RichText::new(&prof.active_title)
                                                                        .size(11.0)
                                                                        .strong()
                                                                        .color(t::gold()),
                                                                );
                                                            });
                                                    }
                                                });
                                                ui.label(
                                                    RichText::new(title_info.description)
                                                        .size(11.5)
                                                        .italics()
                                                        .color(egui::Color32::from_rgb(
                                                            156, 166, 184,
                                                        )),
                                                );
                                                if !prof.bio.trim().is_empty() {
                                                    ui.add_space(3.0);
                                                    ui.label(
                                                        RichText::new(prof.bio.trim())
                                                            .size(12.5)
                                                            .color(egui::Color32::from_rgb(
                                                                218, 224, 236,
                                                            )),
                                                    );
                                                }
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{done}/{total} blocks ({pct}%) · {} world(s) · {} layer(s)",
                                                        earned_worlds.len(),
                                                        earned_layers.len()
                                                    ))
                                                    .size(12.0)
                                                    .color(egui::Color32::from_rgb(176, 182, 194)),
                                                );

                                                if !prof.favorite_ores.is_empty() {
                                                    ui.add_space(6.0);
                                                    ui.horizontal_wrapped(|ui| {
                                                        ui.spacing_mut().item_spacing =
                                                            egui::vec2(6.0, 4.0);
                                                        for ore_name in &prof.favorite_ores {
                                                            Frame::new()
                                                                .fill(egui::Color32::from_rgb(
                                                                    14, 16, 21,
                                                                ))
                                                                .stroke(Stroke::new(
                                                                    1.0_f32,
                                                                    ptheme
                                                                        .border
                                                                        .gamma_multiply(0.45),
                                                                ))
                                                                .corner_radius(CornerRadius::same(
                                                                    6,
                                                                ))
                                                                .inner_margin(Margin::symmetric(
                                                                    6, 3,
                                                                ))
                                                                .show(ui, |ui| {
                                                                    ui.horizontal(|ui| {
                                                                        t::ore_icon(
                                                                            ui,
                                                                            &self.icons,
                                                                            ore_name,
                                                                            16.0,
                                                                        );
                                                                        ui.label(
                                                                            RichText::new(ore_name)
                                                                                .size(11.5)
                                                                                .color(t::text()),
                                                                        );
                                                                    });
                                                                });
                                                        }
                                                    });
                                                }
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::TOP),
                                                |ui| {
                                                    if ui.button("Close").clicked() {
                                                        close = true;
                                                    }
                                                },
                                            );
                                        });
                                    });
                            });

                        ui.add_space(10.0);
                        // Stat tiles (same style as own Profile)
                        let mut tiles: Vec<(&str, String)> = vec![
                            ("Blocks Obtained", format!("{done} / {total} ({pct}%)")),
                            ("Globals", prof.globals_count.to_string()),
                            (
                                "World Badges",
                                format!("{} / {}", earned_worlds.len(), world_list.len()),
                            ),
                            (
                                "Layer Badges",
                                format!("{} / {}", earned_layers.len(), all_layers.len()),
                            ),
                        ];
                        if !prof.rarest_drop.is_empty() {
                            tiles.push(("Rarest Ore", prof.rarest_drop.clone()));
                        }
                        if prof.blocks_mined > 0 {
                            tiles.push(("Blocks Mined", format_u64_grouped(prof.blocks_mined)));
                        }
                        let (cols, tw) = pages::grid(ui.available_width(), 185.0, 8.0);
                        for chunk in tiles.chunks(cols) {
                            ui.horizontal(|ui| {
                                for (label, value) in chunk {
                                    t::stat_tile(ui, label, value, tw - 2.0);
                                }
                            });
                            ui.add_space(6.0);
                        }

                        // Badges card
                        ui.add_space(4.0);
                        t::card().inner_margin(Margin::same(12)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("WORLD & LAYER BADGES")
                                    .size(10.5)
                                    .strong()
                                    .color(ptheme.accent),
                            );
                            ui.add_space(6.0);
                            if earned_worlds.is_empty() && earned_layers.is_empty() {
                                ui.label(
                                    RichText::new("No badges unlocked yet.")
                                        .size(12.0)
                                        .color(t::faint()),
                                );
                            } else {
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);
                                    for w in &earned_worlds {
                                        let (r, resp) = ui.allocate_exact_size(
                                            egui::Vec2::splat(32.0),
                                            egui::Sense::hover(),
                                        );
                                        badges::paint_world_badge(ui, r, w, true);
                                        resp.on_hover_text(format!(
                                            "World Badge · {}",
                                            display_world(w)
                                        ));
                                    }
                                    if !earned_worlds.is_empty() && !earned_layers.is_empty() {
                                        ui.separator();
                                    }
                                    for (w, l) in &earned_layers {
                                        let (r, resp) = ui.allocate_exact_size(
                                            egui::Vec2::splat(24.0),
                                            egui::Sense::hover(),
                                        );
                                        badges::paint_layer_badge(ui, r, w, l, true);
                                        resp.on_hover_text(format!(
                                            "Layer Badge · {l} ({})",
                                            display_world(w)
                                        ));
                                    }
                                });
                            }
                        });

                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if t::primary_button(ui, "Compare Collections").clicked() {
                                open_compare = true;
                            }
                            if ui.button("Send Message").clicked() {
                                open_chat = true;
                            }
                        });
                    });
            });

        if open_compare {
            self.friend_name = format!("@{}", prof.username);
            self.friend_completed = fset;
            self.friend_loaded = true;
            self.friend_status = format!("Live cloud comparison with @{}", prof.username);
            self.friend_compare_open = true;
            self.cloud_view_profile = None;
        } else if open_chat {
            self.cloud_chat_peer = Some(prof.id);
            self.social_tab = SocialTab::Chat;
            cloud::spawn_fetch_messages(
                self.cloud_session(),
                self.cloud_chat_peer.clone(),
                self.cloud_tx.clone(),
                ctx.clone(),
            );
            self.cloud_view_profile = None;
        } else if close || modal.should_close() {
            self.cloud_view_profile = None;
        }
    }

    fn social_group_tracker(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.horizontal_wrapped(|ui| {
            t::segmented(
                ui,
                &mut self.cloud_group_friends_only,
                &[(true, "Friends + Me"), (false, "Everyone")],
            );
            ui.add_space(8.0);
            if t::primary_button(ui, "Share My Drops").clicked() && !self.cloud_busy {
                self.trigger_share_group_drops(ctx);
            }
            if ui.button("↻ Refresh").clicked() {
                cloud::spawn_fetch_group_drops(
                    self.cloud_session(),
                    self.cloud_tx.clone(),
                    ctx.clone(),
                );
            }
        });
        ui.add_space(10.0);

        let friend_ids: HashSet<&str> = self
            .cloud_friends
            .iter()
            .filter(|f| f.status == "accepted")
            .map(|f| f.profile.id.as_str())
            .collect();
        let drops: Vec<&GroupDrop> = self
            .cloud_group_drops
            .iter()
            .filter(|d| {
                !self.cloud_group_friends_only
                    || d.user_id == self.save.cloud_user_id
                    || friend_ids.contains(d.user_id.as_str())
            })
            .collect();

        if drops.is_empty() {
            t::card().inner_margin(Margin::same(16)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("No group drops yet. Click 'Share My Drops' to post your Tracker drops for your friends!")
                        .color(t::muted()),
                );
            });
            return;
        }

        if let Some(best) = drops
            .iter()
            .max_by(|a, b| a.rarity_value.total_cmp(&b.rarity_value))
        {
            let best_cave = discord::extract_cave_from_rarity_text(&best.rarity_text);
            let best_name = discord::format_drop_name(
                &best.ore_name,
                parse_variant_str(&best.variant),
                best_cave.as_deref(),
            );
            t::card().inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                ui.set_width((ui.available_width() - 28.0).max(240.0));
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("🏆 Group Rarest Ore:").strong().color(t::gold()));
                    ui.label(
                        RichText::new(format!(
                            "@{} — {} ({})",
                            best.username, best_name, best.rarity_text
                        ))
                        .strong()
                        .color(t::text()),
                    );
                    ui.label(
                        RichText::new(format!("·  {} total group drops", drops.len()))
                            .size(12.0)
                            .color(t::muted()),
                    );
                });
            });
            ui.add_space(10.0);
        }

        let card_w = (ui.available_width() - 8.0).max(260.0);
        let rx_index = self.build_reaction_index();
        let mut react_click: Option<(String, String, bool)> = None;
        ScrollArea::vertical()
            .id_salt("social-group-drops")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                for d in drops {
                    let stripe_grad = t::tier_gradient(&d.tier);
                    let stripe_col = if d.tier.is_empty() {
                        t::accent()
                    } else {
                        tier_color(&d.tier)
                    };
                    let v = parse_variant_str(&d.variant);
                    let cave = discord::extract_cave_from_rarity_text(&d.rarity_text);
                    let is_ool = cave.is_some()
                        && self
                            .data
                            .ores
                            .iter()
                            .find(|o| o.name.eq_ignore_ascii_case(&d.ore_name))
                            .map(|o| !is_cave_exclusive_ore(o))
                            .unwrap_or(false);
                    let resp = Frame::new()
                        .fill(t::card_bg())
                        .stroke(Stroke::new(1.0_f32, t::border()))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin {
                            left: 16,
                            right: 14,
                            top: 10,
                            bottom: 10,
                        })
                        .show(ui, |ui| {
                            ui.set_width((card_w - 32.0).max(240.0));
                            ui.horizontal(|ui| {
                                t::ore_icon(ui, &self.icons, &d.ore_name, 30.0);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!("@{}", d.username))
                                                .size(12.5)
                                                .strong()
                                                .color(t::accent()),
                                        );
                                        let title = discord::format_drop_name(
                                            &d.ore_name,
                                            v,
                                            cave.as_deref(),
                                        );
                                        if let Some((c1, c2)) = t::tier_gradient(&d.tier) {
                                            ui.label(t::gradient_layout_job(
                                                &title,
                                                FontId::proportional(14.5),
                                                c1,
                                                c2,
                                            ));
                                        } else {
                                            ui.label(
                                                RichText::new(title)
                                                    .size(14.5)
                                                    .strong()
                                                    .color(t::text()),
                                            );
                                        }
                                        if !d.tier.is_empty() {
                                            t::tier_badge(ui, &d.tier, tier_color(&d.tier));
                                        }
                                        if v != discord::Variant::Normal {
                                            t::variant_badge(ui, v);
                                        }
                                        if is_ool {
                                            Frame::new()
                                                .fill(egui::Color32::from_rgb(245, 165, 55).gamma_multiply(0.18))
                                                .corner_radius(CornerRadius::same(255))
                                                .inner_margin(Margin::symmetric(7, 2))
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        RichText::new("Out of Layer")
                                                            .size(10.5)
                                                            .strong()
                                                            .color(egui::Color32::from_rgb(245, 165, 55)),
                                                    );
                                                });
                                        }
                                    });
                                    let mut meta = format!(
                                        "{}  ·  {}",
                                        d.rarity_text,
                                        display_world(&d.world)
                                    );
                                    if !d.dropped_at.is_empty() {
                                        meta.push_str(&format!(
                                            "  ·  {}",
                                            format_obtained_timestamp(&d.dropped_at)
                                        ));
                                    }
                                    ui.label(RichText::new(meta).size(11.5).color(t::muted()));
                                    ui.add_space(4.0);
                                    if let Some(ev) = self.paint_reaction_bar(ui, &d.id, &rx_index) {
                                        react_click = Some(ev);
                                    }
                                });
                            });
                        });
                    let r = resp.response.rect;
                    let stripe = Rect::from_min_max(
                        egui::pos2(r.left() + 1.0, r.top() + 3.0),
                        egui::pos2(r.left() + 5.0, r.bottom() - 3.0),
                    );
                    if let Some((c1, c2)) = stripe_grad {
                        t::paint_gradient_bar(ui, stripe, c1, c2, true);
                    } else {
                        ui.painter()
                            .rect_filled(stripe, CornerRadius::same(2), stripe_col);
                    }
                }
            });
        if let Some((drop_id, emoji, remove)) = react_click {
            self.apply_reaction_click(ctx, drop_id, emoji, remove);
        }
    }

    fn social_global_track(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("🌍 Global Track — Live feed of all REx Globals tracked by everyone on the app")
                    .size(13.0)
                    .strong()
                    .color(t::text()),
            );
            ui.add_space(8.0);
            if t::primary_button(ui, "📡 Share My Globals").clicked() && !self.cloud_busy {
                self.trigger_share_group_drops(ctx);
            }
            if ui.button("↻ Refresh").clicked() {
                cloud::spawn_fetch_group_drops(
                    self.cloud_session(),
                    self.cloud_tx.clone(),
                    ctx.clone(),
                );
            }
        });
        ui.label(
            RichText::new(
                "Includes Unfathomable / Otherworldly / Imaginary / Zenith, Ionized/Spectral Enigmatic, and Spectral Transcendent.",
            )
            .size(11.5)
            .color(t::faint()),
        );
        ui.add_space(10.0);

        let globals: Vec<&GroupDrop> = self
            .cloud_group_drops
            .iter()
            .filter(|d| is_global_drop(&d.tier, parse_variant_str(&d.variant)))
            .collect();

        if globals.is_empty() {
            t::card().inner_margin(Margin::same(16)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(
                        "No Globals tracked yet across the app. Sync Discord Tracker or click 'Share My Globals' to post yours!",
                    )
                    .color(t::muted()),
                );
            });
            return;
        }

        if let Some(best) = self
            .cloud_group_drops
            .iter()
            .max_by(|a, b| a.rarity_value.total_cmp(&b.rarity_value))
        {
            let best_cave = discord::extract_cave_from_rarity_text(&best.rarity_text);
            let best_name = discord::format_drop_name(
                &best.ore_name,
                parse_variant_str(&best.variant),
                best_cave.as_deref(),
            );
            t::card().inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                ui.set_width((ui.available_width() - 28.0).max(240.0));
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("🏆 Rarest Ore:").strong().color(t::gold()));
                    ui.label(
                        RichText::new(format!(
                            "@{} — {} ({})",
                            best.username, best_name, best.rarity_text
                        ))
                        .strong()
                        .color(t::text()),
                    );
                    ui.label(
                        RichText::new(format!("·  {} globals tracked", globals.len()))
                            .size(12.0)
                            .color(t::muted()),
                    );
                });
            });
            ui.add_space(10.0);
        }

        let card_w = (ui.available_width() - 8.0).max(260.0);
        let rx_index = self.build_reaction_index();
        let mut react_click: Option<(String, String, bool)> = None;
        ScrollArea::vertical()
            .id_salt("social-global-track")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                for (idx, d) in globals.iter().enumerate() {
                    let variant = parse_variant_str(&d.variant);
                    let cave = discord::extract_cave_from_rarity_text(&d.rarity_text);
                    let is_ool = cave.is_some()
                        && self
                            .data
                            .ores
                            .iter()
                            .find(|o| o.name.eq_ignore_ascii_case(&d.ore_name))
                            .map(|o| !is_cave_exclusive_ore(o))
                            .unwrap_or(false);
                    let stripe_grad = t::tier_gradient(&d.tier);
                    let stripe_col = if d.tier.is_empty() {
                        t::accent()
                    } else {
                        tier_color(&d.tier)
                    };

                    let frame_resp = Frame::new()
                        .fill(t::card_bg())
                        .stroke(Stroke::new(1.0_f32, t::border()))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin {
                            left: 16,
                            right: 14,
                            top: 12,
                            bottom: 12,
                        })
                        .show(ui, |ui| {
                            ui.set_width((card_w - 32.0).max(260.0));
                            ui.vertical(|ui| {
                                // Header: icon + title + tier + variant + @player + timestamp (same as Tracker)
                                ui.horizontal(|ui| {
                                    t::ore_icon(ui, &self.icons, &d.ore_name, 34.0);
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.horizontal_wrapped(|ui| {
                                            let full_title = discord::format_drop_name(
                                                &d.ore_name,
                                                variant,
                                                cave.as_deref(),
                                            );
                                            if let Some((c1, c2)) = t::tier_gradient(&d.tier) {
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
                                            if !d.tier.is_empty() {
                                                t::tier_badge(ui, &d.tier, tier_color(&d.tier));
                                            }
                                            if variant != discord::Variant::Normal {
                                                t::variant_badge(ui, variant);
                                            }
                                            if is_ool {
                                                Frame::new()
                                                    .fill(egui::Color32::from_rgb(245, 165, 55).gamma_multiply(0.18))
                                                    .corner_radius(CornerRadius::same(255))
                                                    .inner_margin(Margin::symmetric(7, 2))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new("Out of Layer")
                                                                .size(10.5)
                                                                .strong()
                                                                .color(egui::Color32::from_rgb(245, 165, 55)),
                                                        );
                                                    });
                                            }
                                            Frame::new()
                                                .fill(t::accent().gamma_multiply(0.14))
                                                .corner_radius(CornerRadius::same(6))
                                                .inner_margin(Margin::symmetric(8, 3))
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        RichText::new(format!("@{}", d.username))
                                                            .size(11.5)
                                                            .strong()
                                                            .color(t::accent()),
                                                    );
                                                });
                                        });
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                RichText::new(display_world(&d.world))
                                                    .size(12.5)
                                                    .color(t::muted()),
                                            );
                                            if !d.dropped_at.is_empty() {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "·  Obtained on {}",
                                                        format_obtained_timestamp(&d.dropped_at)
                                                    ))
                                                    .size(11.5)
                                                    .color(t::faint()),
                                                );
                                            }
                                        });
                                    });
                                });

                                ui.add_space(10.0);

                                // 3-column grid: Rarity | Blocks Mined | Event (matching Tracker)
                                egui::Grid::new(("global-drop-fields", idx))
                                    .num_columns(3)
                                    .spacing([28.0, 2.0])
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new("Rarity")
                                                .size(11.5)
                                                .strong()
                                                .color(t::muted()),
                                        );
                                        if d.blocks_mined.is_some() {
                                            ui.label(
                                                RichText::new("Blocks Mined")
                                                    .size(11.5)
                                                    .strong()
                                                    .color(t::muted()),
                                            );
                                        }
                                        if !d.event.is_empty() {
                                            ui.label(
                                                RichText::new("Event")
                                                    .size(11.5)
                                                    .strong()
                                                    .color(t::muted()),
                                            );
                                        }
                                        ui.end_row();

                                        ui.label(
                                            RichText::new(&d.rarity_text)
                                                .size(13.0)
                                                .monospace()
                                                .color(t::text()),
                                        );
                                        if let Some(bm) = d.blocks_mined {
                                            ui.label(
                                                RichText::new(format_u64_grouped(bm))
                                                    .size(13.0)
                                                    .monospace()
                                                    .color(t::text()),
                                            );
                                        }
                                        if !d.event.is_empty() {
                                            ui.label(
                                                RichText::new(&d.event)
                                                    .size(13.0)
                                                    .color(t::text()),
                                            );
                                        }
                                        ui.end_row();
                                    });
                                ui.add_space(6.0);
                                if let Some(ev) = self.paint_reaction_bar(ui, &d.id, &rx_index) {
                                    react_click = Some(ev);
                                }
                            });
                        });

                    let r = frame_resp.response.rect;
                    let stripe = Rect::from_min_max(
                        egui::pos2(r.left() + 1.0, r.top() + 3.0),
                        egui::pos2(r.left() + 5.0, r.bottom() - 3.0),
                    );
                    if let Some((c1, c2)) = stripe_grad {
                        t::paint_gradient_bar(ui, stripe, c1, c2, true);
                    } else {
                        ui.painter()
                            .rect_filled(stripe, CornerRadius::same(2), stripe_col);
                    }
                }
            });
        if let Some((drop_id, emoji, remove)) = react_click {
            self.apply_reaction_click(ctx, drop_id, emoji, remove);
        }
    }

    fn build_reaction_index(&self) -> HashMap<(&str, &str), (usize, bool)> {
        let mut map: HashMap<(&str, &str), (usize, bool)> =
            HashMap::with_capacity(self.cloud_reactions.len());
        for r in &self.cloud_reactions {
            let entry = map.entry((r.drop_id.as_str(), r.emoji.as_str())).or_insert((0, false));
            entry.0 += 1;
            if r.user_id == self.save.cloud_user_id {
                entry.1 = true;
            }
        }
        map
    }

    fn paint_reaction_bar(
        &self,
        ui: &mut Ui,
        drop_id: &str,
        rx_index: &HashMap<(&str, &str), (usize, bool)>,
    ) -> Option<(String, String, bool)> {
        const EMOJIS: &[&str] = &["🔥", "💀", "🍀", "👑"];
        let mut clicked: Option<(String, String, bool)> = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(5.0, 4.0);
            for &em in EMOJIS {
                let (count, mine) = rx_index.get(&(drop_id, em)).copied().unwrap_or((0, false));
                let lbl = if count > 0 {
                    format!("{em} {count}")
                } else {
                    em.to_owned()
                };
                let btn = egui::Button::new(
                    RichText::new(lbl)
                        .size(11.5)
                        .color(if mine { t::accent() } else { t::muted() }),
                )
                .fill(if mine {
                    t::accent().gamma_multiply(0.16)
                } else {
                    t::sunken()
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if mine {
                        t::accent().gamma_multiply(0.6)
                    } else {
                        t::border()
                    },
                ))
                .corner_radius(CornerRadius::same(255));
                if ui.add(btn).clicked() {
                    clicked = Some((drop_id.to_owned(), em.to_owned(), mine));
                }
            }
        });
        clicked
    }

    fn apply_reaction_click(
        &mut self,
        ctx: &egui::Context,
        drop_id: String,
        emoji: String,
        remove: bool,
    ) {
        if remove {
            self.cloud_reactions.retain(|r| {
                !(r.drop_id == drop_id
                    && r.emoji == emoji
                    && r.user_id == self.save.cloud_user_id)
            });
        } else {
            self.cloud_reactions.push(cloud::DropReaction {
                drop_id: drop_id.clone(),
                user_id: self.save.cloud_user_id.clone(),
                emoji: emoji.clone(),
            });
        }
        cloud::spawn_toggle_reaction(
            self.cloud_session(),
            drop_id,
            emoji,
            remove,
            self.cloud_tx.clone(),
            ctx.clone(),
        );
    }

    fn social_leaderboard(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.horizontal_wrapped(|ui| {
            t::segmented(
                ui,
                &mut self.cloud_lb_friends_only,
                &[(false, "🌍 Everyone"), (true, "👥 Friends + Me")],
            );
            ui.add_space(6.0);
            t::segmented(
                ui,
                &mut self.cloud_lb_sort,
                &[
                    (LeaderboardSort::Completion, "Completion %"),
                    (LeaderboardSort::Globals, "Globals"),
                    (LeaderboardSort::Rarest, "Rarest Drop"),
                    (LeaderboardSort::BombSolo, "Bomb Solo"),
                    (LeaderboardSort::BombMulti, "Bomb Wins"),
                    (LeaderboardSort::BlocksMined, "Blocks Mined"),
                ],
            );
            ui.add_space(6.0);
            if ui.button("↻ Refresh").clicked() {
                let sess = self.cloud_session();
                cloud::spawn_fetch_leaderboard(sess, self.cloud_tx.clone(), ctx.clone());
            }
        });
        ui.add_space(10.0);

        let friend_ids: HashSet<&str> = self
            .cloud_friends
            .iter()
            .filter(|f| f.status == "accepted")
            .map(|f| f.profile.id.as_str())
            .collect();

        let mut rows: Vec<CloudProfile> = self
            .cloud_leaderboard
            .iter()
            .filter(|p| {
                !self.cloud_lb_friends_only
                    || p.id == self.save.cloud_user_id
                    || friend_ids.contains(p.id.as_str())
            })
            .cloned()
            .collect();

        let sort = self.cloud_lb_sort;
        rows.sort_by(|a, b| match sort {
            LeaderboardSort::Completion => {
                let pa = ratio(a.completed_count, a.total_count);
                let pb = ratio(b.completed_count, b.total_count);
                pb.total_cmp(&pa)
                    .then_with(|| b.completed_count.cmp(&a.completed_count))
            }
            LeaderboardSort::Globals => b
                .globals_count
                .cmp(&a.globals_count)
                .then_with(|| b.rarest_value.total_cmp(&a.rarest_value)),
            LeaderboardSort::Rarest => b.rarest_value.total_cmp(&a.rarest_value),
            LeaderboardSort::BombSolo => b.bomb_solo_best.cmp(&a.bomb_solo_best),
            LeaderboardSort::BombMulti => b.bomb_multi_wins.cmp(&a.bomb_multi_wins),
            LeaderboardSort::BlocksMined => b.blocks_mined.cmp(&a.blocks_mined),
        });

        if rows.is_empty() {
            t::card().inner_margin(Margin::same(16)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("No players on the leaderboard yet. Click Refresh or sync your save!")
                        .color(t::muted()),
                );
            });
            return;
        }

        let max_w = (ui.available_width() - 4.0).max(260.0);
        ScrollArea::vertical()
            .id_salt("social-leaderboard")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(max_w);
                ui.spacing_mut().item_spacing.y = 6.0;
                for (rank, prof) in rows.iter().enumerate() {
                    let is_me = prof.id == self.save.cloud_user_id;
                    let medal = match rank {
                        0 => "🥇".to_owned(),
                        1 => "🥈".to_owned(),
                        2 => "🥉".to_owned(),
                        _ => format!("#{}", rank + 1),
                    };
                    let (online, presence) =
                        v22::format_presence(&prof.last_seen_at, &prof.activity);
                    let metric_val = match sort {
                        LeaderboardSort::Completion => {
                            let pct = ratio(prof.completed_count, prof.total_count) * 100.0;
                            format!(
                                "{pct:.1}% ({}/{})",
                                prof.completed_count, prof.total_count
                            )
                        }
                        LeaderboardSort::Globals => format!("🌍 {} globals", prof.globals_count),
                        LeaderboardSort::Rarest => {
                            if prof.rarest_drop.is_empty() {
                                "—".into()
                            } else {
                                prof.rarest_drop.clone()
                            }
                        }
                        LeaderboardSort::BombSolo => format!("💣 {} best", prof.bomb_solo_best),
                        LeaderboardSort::BombMulti => format!("🏆 {} wins", prof.bomb_multi_wins),
                        LeaderboardSort::BlocksMined => {
                            if prof.blocks_mined > 0 {
                                format!("⛏ {}", format_u64_grouped(prof.blocks_mined))
                            } else {
                                "—".into()
                            }
                        }
                    };

                    Frame::new()
                        .fill(if is_me {
                            t::accent().gamma_multiply(0.12)
                        } else {
                            t::card_bg()
                        })
                        .stroke(Stroke::new(
                            if is_me { 1.4_f32 } else { 1.0_f32 },
                            if is_me {
                                t::accent().gamma_multiply(0.55)
                            } else {
                                t::border()
                            },
                        ))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_width((max_w - 30.0).max(240.0));
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(&medal)
                                        .size(16.0)
                                        .strong()
                                        .color(if rank < 3 { t::gold() } else { t::muted() }),
                                );
                                ui.label(
                                    RichText::new("●")
                                        .size(10.0)
                                        .color(if online { t::success() } else { t::faint() }),
                                );
                                ui.label(
                                    RichText::new(format!("@{}", prof.username))
                                        .size(14.5)
                                        .strong()
                                        .color(t::text()),
                                );
                                if !prof.active_title.is_empty() {
                                    ui.label(
                                        RichText::new(&prof.active_title)
                                            .size(11.0)
                                            .strong()
                                            .color(t::gold()),
                                    );
                                }
                                ui.label(
                                    RichText::new(format!("· {presence}"))
                                        .size(11.0)
                                        .color(if online { t::success() } else { t::faint() }),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.small_button("Profile").clicked() {
                                        self.cloud_view_profile = Some(prof.clone());
                                    }
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(metric_val)
                                            .size(13.0)
                                            .monospace()
                                            .strong()
                                            .color(t::accent()),
                                    );
                                });
                            });
                        });
                }
            });
    }
}
