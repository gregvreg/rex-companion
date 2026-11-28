//! Supabase Cloud backend client: Accounts, Cloud Save Sync, Friends, Chat, and Group Tracker.
//! All network calls run on background threads via `curl` so the UI never blocks.

use crate::{curl_bin, no_window, url_encode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    process::Command,
    sync::mpsc::Sender,
    thread,
};

pub const SUPABASE_URL: &str = "https://jfzviyexmkuljctlyfam.supabase.co";
pub const SUPABASE_PUBLISHABLE_KEY: &str = "sb_publishable_-n0s77NqDEfqKBQ-cOWJeg_9ek6-S-_";

#[derive(Clone, Debug, Default)]
pub struct AuthSession {
    pub access_token: String,
    pub refresh_token: String,
    pub user_id: String,
    pub email: String,
    pub username: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CloudProfile {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub completed_keys: Vec<String>,
    pub completed_count: usize,
    pub total_count: usize,
    pub rarest_drop: String,
    pub updated_at: String,
    pub globals_count: usize,
    pub rarest_value: f64,
    pub blocks_mined: u64,
    pub bomb_solo_best: u32,
    pub bomb_multi_wins: u32,
    pub activity: String,
    pub last_seen_at: String,
    pub active_title: String,
    pub avatar_url: String,
    pub profile_theme: String,
    pub favorite_ores: Vec<String>,
    pub bio: String,
}

#[derive(Clone, Debug)]
pub struct FriendEntry {
    pub friendship_id: String,
    pub status: String,
    pub is_incoming: bool,
    pub profile: CloudProfile,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ChatMessage {
    pub id: String,
    pub sender_id: String,
    pub sender_name: String,
    pub recipient_id: Option<String>,
    pub body: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GroupDrop {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub ore_name: String,
    pub ore_key: String,
    pub world: String,
    pub tier: String,
    pub variant: String,
    pub rarity_text: String,
    pub rarity_value: f64,
    pub blocks_mined: Option<u64>,
    pub event: String,
    pub dropped_at: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DropReaction {
    pub drop_id: String,
    pub user_id: String,
    pub emoji: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BombPlayer {
    pub user_id: String,
    pub username: String,
    pub lives: u8,
    pub score: u32,
}

fn default_starting_lives() -> u8 {
    2
}
fn default_bomb_secs() -> u64 {
    12
}
fn default_dm_enabled() -> bool {
    true
}
fn default_dm_secs() -> u64 {
    90
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BombRoomState {
    pub rev: u64,
    pub mode: String, // "custom" (legacy: "classic" | "hardcore" | "tier")
    pub players: Vec<BombPlayer>,
    pub turn_idx: usize,
    pub current_world: String,
    pub current_layer: String,
    pub used_ores: Vec<String>,
    pub turn_deadline_ms: u64,
    pub turn_secs: u64,
    pub round: u32,
    pub last_event: String,
    pub winner: String,
    #[serde(default = "default_starting_lives")]
    pub starting_lives: u8,
    #[serde(default = "default_bomb_secs")]
    pub bomb_secs: u64,
    #[serde(default = "default_dm_enabled")]
    pub deathmatch_enabled: bool,
    #[serde(default = "default_dm_secs")]
    pub deathmatch_after_secs: u64,
    pub deathmatch_active: bool,
    pub match_started_ms: u64,
    pub is_public: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BombRoom {
    pub code: String,
    pub host_id: String,
    pub status: String,
    pub state_json: BombRoomState,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DuelPlayer {
    pub user_id: String,
    pub username: String,
    pub score: u32,
    pub progress: usize,
    pub finished: bool,
    pub finish_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DuelQuestion {
    pub ore_name: String,
    pub prompt: String,
    pub choices: Vec<String>,
    pub correct_idx: usize,
    pub target_rarity: f64,
    pub zoom_uv: [f32; 2],
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DuelRoomState {
    pub rev: u64,
    pub quiz_kind: String, // "world_layer" | "zoomed" | "guesser"
    pub players: Vec<DuelPlayer>,
    pub questions: Vec<DuelQuestion>,
    pub started_at_ms: u64,
    pub last_event: String,
    pub winner: String,
    pub is_public: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DuelRoom {
    pub code: String,
    pub host_id: String,
    pub status: String,
    pub state_json: DuelRoomState,
}

#[derive(Debug)]
pub enum CloudEvent {
    SignedIn(AuthSession),
    TokenRefreshed {
        access_token: String,
        refresh_token: String,
    },
    Status(String),
    Error(String),
    SaveDownloaded(Value),
    NoCloudSave,
    FriendsLoaded(Vec<FriendEntry>),
    LeaderboardLoaded(Vec<CloudProfile>),
    ProfileViewed(CloudProfile),
    MessagesLoaded(Vec<ChatMessage>),
    GroupDropsLoaded(Vec<GroupDrop>),
    ReactionsLoaded(Vec<DropReaction>),
    BombRoomJoined(BombRoom),
    BombRoomPolled(Option<BombRoom>),
    BombRoomError(String),
    PublicBombRoomsLoaded(Vec<BombRoom>),
    DuelRoomJoined(DuelRoom),
    DuelRoomPolled(Option<DuelRoom>),
    DuelRoomError(String),
    PublicDuelRoomsLoaded(Vec<DuelRoom>),
}

#[derive(Deserialize)]
struct RawFriendship {
    id: String,
    requester_id: String,
    addressee_id: String,
    status: String,
}

fn http_json(
    method: &str,
    path_and_query: &str,
    bearer: Option<&str>,
    prefer: Option<&str>,
    body: Option<&Value>,
) -> Result<(u16, Value), String> {
    use std::io::Write;
    use std::process::Stdio;

    let url = format!("{SUPABASE_URL}{path_and_query}");
    let mut cmd = Command::new(curl_bin());
    no_window(&mut cmd);
    cmd.args([
        "-sS",
        "-X",
        method,
        "--max-time",
        "25",
        "--connect-timeout",
        "8",
        "-H",
        &format!("apikey: {SUPABASE_PUBLISHABLE_KEY}"),
        "-H",
        "Accept: application/json",
        "-w",
        "\n%{http_code}",
    ]);
    if let Some(tok) = bearer {
        if !tok.is_empty() {
            cmd.args(["-H", &format!("Authorization: Bearer {tok}")]);
        }
    }
    if let Some(pref) = prefer {
        cmd.args(["-H", &format!("Prefer: {pref}")]);
    }
    let payload_bytes = if let Some(json_body) = body {
        cmd.args(["-H", "Content-Type: application/json", "--data-binary", "@-"]);
        Some(serde_json::to_vec(json_body).map_err(|e| e.to_string())?)
    } else {
        None
    };
    cmd.arg(&url);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    if payload_bytes.is_some() {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("curl unavailable: {e}"))?;
    if let Some(bytes) = payload_bytes {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(&bytes);
        }
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("curl failed: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        return Err(if err.is_empty() {
            "Network request failed.".into()
        } else {
            format!("Network error: {err}")
        });
    }
    let raw = String::from_utf8_lossy(&out.stdout);
    let (body_str, code_str) = raw.rsplit_once('\n').unwrap_or((raw.as_ref(), "0"));
    let status = code_str.trim().parse::<u16>().unwrap_or(0);
    let val = if body_str.trim().is_empty() {
        Value::Null
    } else {
        serde_json::from_str(body_str).unwrap_or(Value::String(body_str.trim().to_owned()))
    };
    Ok((status, val))
}

fn extract_error(status: u16, val: &Value) -> String {
    for key in ["msg", "error_description", "message", "hint", "error"] {
        if let Some(s) = val.get(key).and_then(Value::as_str) {
            if !s.is_empty() {
                return format!("HTTP {status}: {s}");
            }
        }
    }
    if let Some(s) = val.as_str() {
        if !s.is_empty() {
            return format!("HTTP {status}: {s}");
        }
    }
    format!("Request failed (HTTP {status})")
}

fn refresh_session(refresh_token: &str) -> Result<(String, String), String> {
    let body = json!({ "refresh_token": refresh_token });
    let (status, val) = http_json(
        "POST",
        "/auth/v1/token?grant_type=refresh_token",
        None,
        None,
        Some(&body),
    )?;
    if !(200..300).contains(&status) {
        return Err(extract_error(status, &val));
    }
    let access = val
        .get("access_token")
        .and_then(Value::as_str)
        .ok_or_else(|| "Missing access_token in refresh response".to_owned())?
        .to_owned();
    let refresh = val
        .get("refresh_token")
        .and_then(Value::as_str)
        .unwrap_or(refresh_token)
        .to_owned();
    Ok((access, refresh))
}

fn authed_json(
    method: &str,
    path: &str,
    session: &mut AuthSession,
    prefer: Option<&str>,
    body: Option<&Value>,
    tx: &Sender<CloudEvent>,
) -> Result<Value, String> {
    let (status, val) = http_json(method, path, Some(&session.access_token), prefer, body)?;
    if status == 401 && !session.refresh_token.is_empty() {
        let (new_access, new_refresh) = refresh_session(&session.refresh_token)?;
        session.access_token = new_access.clone();
        session.refresh_token = new_refresh.clone();
        let _ = tx.send(CloudEvent::TokenRefreshed {
            access_token: new_access,
            refresh_token: new_refresh,
        });
        let (st2, val2) = http_json(method, path, Some(&session.access_token), prefer, body)?;
        if !(200..300).contains(&st2) {
            return Err(extract_error(st2, &val2));
        }
        return Ok(val2);
    }
    if !(200..300).contains(&status) {
        return Err(extract_error(status, &val));
    }
    Ok(val)
}

pub fn sanitize_username(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || *c == '.')
        .take(24)
        .collect()
}

pub fn spawn_sign_up(
    email: String,
    password: String,
    username: String,
    display_name: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let uname = sanitize_username(&username);
        if uname.len() < 3 {
            let _ = tx.send(CloudEvent::Error(
                "Username must be at least 3 characters (letters, numbers, _ - .).".into(),
            ));
            ctx.request_repaint();
            return;
        }
        let body = json!({
            "email": email.trim(),
            "password": password,
            "data": { "username": uname }
        });
        match http_json("POST", "/auth/v1/signup", None, None, Some(&body)) {
            Ok((status, val)) if (200..300).contains(&status) => {
                let access = val
                    .get("access_token")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let refresh = val
                    .get("refresh_token")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let user_id = val
                    .get("user")
                    .and_then(|u| u.get("id"))
                    .and_then(Value::as_str)
                    .or_else(|| val.get("id").and_then(Value::as_str))
                    .unwrap_or_default()
                    .to_owned();

                if access.is_empty() {
                    let _ = tx.send(CloudEvent::Status(
                        "Account created! Check your email to confirm, then Sign In.".into(),
                    ));
                } else {
                    let mut sess = AuthSession {
                        access_token: access,
                        refresh_token: refresh,
                        user_id: user_id.clone(),
                        email: email.trim().to_owned(),
                        username: uname.clone(),
                    };
                    let prof = json!({
                        "id": user_id,
                        "username": uname,
                        "display_name": if display_name.trim().is_empty() { uname.clone() } else { display_name.trim().to_owned() }
                    });
                    let _ = authed_json(
                        "POST",
                        "/rest/v1/profiles",
                        &mut sess,
                        Some("resolution=merge-duplicates"),
                        Some(&prof),
                        &tx,
                    );
                    let _ = tx.send(CloudEvent::SignedIn(sess));
                }
            }
            Ok((status, val)) => {
                let _ = tx.send(CloudEvent::Error(extract_error(status, &val)));
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(e));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_sign_in(
    email: String,
    password: String,
    fallback_username: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let body = json!({
            "email": email.trim(),
            "password": password
        });
        match http_json(
            "POST",
            "/auth/v1/token?grant_type=password",
            None,
            None,
            Some(&body),
        ) {
            Ok((status, val)) if (200..300).contains(&status) => {
                let access = val
                    .get("access_token")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let refresh = val
                    .get("refresh_token")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let user_id = val
                    .get("user")
                    .and_then(|u| u.get("id"))
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let meta_uname = val
                    .get("user")
                    .and_then(|u| u.get("user_metadata"))
                    .and_then(|m| m.get("username"))
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();

                let mut sess = AuthSession {
                    access_token: access,
                    refresh_token: refresh,
                    user_id: user_id.clone(),
                    email: email.trim().to_owned(),
                    username: meta_uname,
                };

                // Look up existing profile username (or create profile if missing)
                let q = format!(
                    "/rest/v1/profiles?id=eq.{}&select=username",
                    url_encode(&user_id)
                );
                if let Ok(arr) = authed_json("GET", &q, &mut sess, None, None, &tx) {
                    if let Some(u) = arr
                        .as_array()
                        .and_then(|a| a.first())
                        .and_then(|o| o.get("username"))
                        .and_then(Value::as_str)
                    {
                        if !u.is_empty() {
                            sess.username = u.to_owned();
                        }
                    } else {
                        let candidate = if !sess.username.is_empty() {
                            sess.username.clone()
                        } else {
                            let fb = sanitize_username(&fallback_username);
                            if fb.len() >= 3 {
                                fb
                            } else {
                                format!("player_{}", &user_id.chars().take(6).collect::<String>())
                            }
                        };
                        sess.username = candidate.clone();
                        let prof = json!({
                            "id": user_id,
                            "username": candidate,
                            "display_name": candidate
                        });
                        let _ = authed_json(
                            "POST",
                            "/rest/v1/profiles",
                            &mut sess,
                            Some("resolution=merge-duplicates"),
                            Some(&prof),
                            &tx,
                        );
                    }
                }
                let _ = tx.send(CloudEvent::SignedIn(sess));
            }
            Ok((status, val)) => {
                let _ = tx.send(CloudEvent::Error(extract_error(status, &val)));
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(e));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_upload_save(
    mut session: AuthSession,
    save_json: Value,
    profile_payload: CloudProfile,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let save_row = json!({
            "user_id": session.user_id,
            "save_json": save_json,
        });
        let res_save = authed_json(
            "POST",
            "/rest/v1/cloud_saves",
            &mut session,
            Some("resolution=merge-duplicates"),
            Some(&save_row),
            &tx,
        );
        let prof_row_v242 = json!({
            "id": session.user_id,
            "username": profile_payload.username,
            "display_name": profile_payload.display_name,
            "completed_keys": profile_payload.completed_keys,
            "completed_count": profile_payload.completed_count,
            "total_count": profile_payload.total_count,
            "rarest_drop": profile_payload.rarest_drop,
            "globals_count": profile_payload.globals_count,
            "rarest_value": profile_payload.rarest_value,
            "blocks_mined": profile_payload.blocks_mined,
            "bomb_solo_best": profile_payload.bomb_solo_best,
            "bomb_multi_wins": profile_payload.bomb_multi_wins,
            "activity": profile_payload.activity,
            "active_title": profile_payload.active_title,
            "avatar_url": profile_payload.avatar_url,
            "profile_theme": profile_payload.profile_theme,
            "favorite_ores": profile_payload.favorite_ores,
            "bio": profile_payload.bio,
        });
        let res_prof = match authed_json(
            "POST",
            "/rest/v1/profiles",
            &mut session,
            Some("resolution=merge-duplicates"),
            Some(&prof_row_v242),
            &tx,
        ) {
            Ok(v) => Ok(v),
            Err(_) => {
                // Fallback if bio column is not migrated yet (try v2.4.0 columns)
                let prof_row_v24 = json!({
                    "id": session.user_id,
                    "username": profile_payload.username,
                    "display_name": profile_payload.display_name,
                    "completed_keys": profile_payload.completed_keys,
                    "completed_count": profile_payload.completed_count,
                    "total_count": profile_payload.total_count,
                    "rarest_drop": profile_payload.rarest_drop,
                    "globals_count": profile_payload.globals_count,
                    "rarest_value": profile_payload.rarest_value,
                    "blocks_mined": profile_payload.blocks_mined,
                    "bomb_solo_best": profile_payload.bomb_solo_best,
                    "bomb_multi_wins": profile_payload.bomb_multi_wins,
                    "activity": profile_payload.activity,
                    "active_title": profile_payload.active_title,
                    "avatar_url": profile_payload.avatar_url,
                    "profile_theme": profile_payload.profile_theme,
                    "favorite_ores": profile_payload.favorite_ores,
                });
                match authed_json(
                    "POST",
                    "/rest/v1/profiles",
                    &mut session,
                    Some("resolution=merge-duplicates"),
                    Some(&prof_row_v24),
                    &tx,
                ) {
                    Ok(v) => Ok(v),
                    Err(_) => {
                        // Fallback if v2.4.0 profile columns have not been migrated yet
                        let prof_row_v22 = json!({
                    "id": session.user_id,
                    "username": profile_payload.username,
                    "display_name": profile_payload.display_name,
                    "completed_keys": profile_payload.completed_keys,
                    "completed_count": profile_payload.completed_count,
                    "total_count": profile_payload.total_count,
                    "rarest_drop": profile_payload.rarest_drop,
                    "globals_count": profile_payload.globals_count,
                    "rarest_value": profile_payload.rarest_value,
                    "blocks_mined": profile_payload.blocks_mined,
                    "bomb_solo_best": profile_payload.bomb_solo_best,
                    "bomb_multi_wins": profile_payload.bomb_multi_wins,
                    "activity": profile_payload.activity,
                    "active_title": profile_payload.active_title,
                });
                match authed_json(
                    "POST",
                    "/rest/v1/profiles",
                    &mut session,
                    Some("resolution=merge-duplicates"),
                    Some(&prof_row_v22),
                    &tx,
                ) {
                    Ok(v) => Ok(v),
                    Err(_) => {
                        let prof_row_base = json!({
                            "id": session.user_id,
                            "username": profile_payload.username,
                            "display_name": profile_payload.display_name,
                            "completed_keys": profile_payload.completed_keys,
                            "completed_count": profile_payload.completed_count,
                            "total_count": profile_payload.total_count,
                            "rarest_drop": profile_payload.rarest_drop,
                        });
                        authed_json(
                            "POST",
                            "/rest/v1/profiles",
                            &mut session,
                            Some("resolution=merge-duplicates"),
                            Some(&prof_row_base),
                            &tx,
                        )
                    }
                }
                    }
                }
            }
        };
        match (res_save, res_prof) {
            (Ok(_), Ok(_)) => {
                let _ = tx.send(CloudEvent::Status(
                    "Cloud save & profile synced to Supabase!".into(),
                ));
            }
            (Err(e), _) | (_, Err(e)) => {
                let _ = tx.send(CloudEvent::Error(format!("Upload failed: {e}")));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_download_save(
    mut session: AuthSession,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let q = format!(
            "/rest/v1/cloud_saves?user_id=eq.{}&select=save_json",
            url_encode(&session.user_id)
        );
        match authed_json("GET", &q, &mut session, None, None, &tx) {
            Ok(val) => {
                if let Some(save_obj) = val
                    .as_array()
                    .and_then(|a| a.first())
                    .and_then(|row| row.get("save_json"))
                    .cloned()
                {
                    let _ = tx.send(CloudEvent::SaveDownloaded(save_obj));
                } else {
                    let _ = tx.send(CloudEvent::NoCloudSave);
                }
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Download failed: {e}")));
            }
        }
        ctx.request_repaint();
    });
}

fn ensure_own_profile(session: &mut AuthSession, tx: &Sender<CloudEvent>) {
    if session.user_id.is_empty() {
        return;
    }
    let uname = if session.username.trim().is_empty() {
        format!(
            "player_{}",
            session.user_id.chars().take(6).collect::<String>()
        )
    } else {
        session.username.clone()
    };
    let prof = json!({
        "id": session.user_id,
        "username": uname,
        "display_name": uname
    });
    let _ = authed_json(
        "POST",
        "/rest/v1/profiles",
        session,
        Some("resolution=ignore-duplicates"),
        Some(&prof),
        tx,
    );
}

pub fn spawn_fetch_friends(
    mut session: AuthSession,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        ensure_own_profile(&mut session, &tx);
        let uid = url_encode(&session.user_id);
        let q = format!(
            "/rest/v1/friendships?or=(requester_id.eq.{uid},addressee_id.eq.{uid})&select=id,requester_id,addressee_id,status"
        );
        let rows: Vec<RawFriendship> = match authed_json("GET", &q, &mut session, None, None, &tx) {
            Ok(val) => serde_json::from_value(val).unwrap_or_default(),
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Friends load failed: {e}")));
                ctx.request_repaint();
                return;
            }
        };
        if rows.is_empty() {
            let _ = tx.send(CloudEvent::FriendsLoaded(Vec::new()));
            ctx.request_repaint();
            return;
        }
        let other_ids: Vec<String> = rows
            .iter()
            .map(|r| {
                if r.requester_id == session.user_id {
                    r.addressee_id.clone()
                } else {
                    r.requester_id.clone()
                }
            })
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let in_list = other_ids.join(",");
        let pq = format!("/rest/v1/profiles?id=in.({in_list})&select=*");
        let profiles: Vec<CloudProfile> =
            match authed_json("GET", &pq, &mut session, None, None, &tx) {
                Ok(val) => serde_json::from_value(val).unwrap_or_default(),
                Err(e) => {
                    let _ = tx.send(CloudEvent::Error(format!("Friend profiles failed: {e}")));
                    ctx.request_repaint();
                    return;
                }
            };
        let by_id: HashMap<String, CloudProfile> =
            profiles.into_iter().map(|p| (p.id.clone(), p)).collect();
        let mut entries: Vec<FriendEntry> = Vec::new();
        for r in rows {
            let is_incoming = r.addressee_id == session.user_id;
            let other_id = if is_incoming {
                &r.requester_id
            } else {
                &r.addressee_id
            };
            if let Some(prof) = by_id.get(other_id) {
                entries.push(FriendEntry {
                    friendship_id: r.id,
                    status: r.status,
                    is_incoming,
                    profile: prof.clone(),
                });
            }
        }
        entries.sort_by(|a, b| {
            a.status
                .cmp(&b.status)
                .then_with(|| a.profile.username.cmp(&b.profile.username))
        });
        let _ = tx.send(CloudEvent::FriendsLoaded(entries));
        ctx.request_repaint();
    });
}

pub fn spawn_add_friend_by_username(
    mut session: AuthSession,
    target_username: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        ensure_own_profile(&mut session, &tx);
        let clean = sanitize_username(&target_username);
        if clean.is_empty() {
            let _ = tx.send(CloudEvent::Error("Enter a username to add.".into()));
            ctx.request_repaint();
            return;
        }
        let q = format!(
            "/rest/v1/profiles?username=ilike.{}&select=id,username",
            url_encode(&clean)
        );
        let found = match authed_json("GET", &q, &mut session, None, None, &tx) {
            Ok(val) => val
                .as_array()
                .and_then(|a| a.first())
                .and_then(|o| {
                    Some((
                        o.get("id")?.as_str()?.to_owned(),
                        o.get("username")?.as_str()?.to_owned(),
                    ))
                }),
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Search failed: {e}")));
                ctx.request_repaint();
                return;
            }
        };
        let Some((target_id, found_name)) = found else {
            let _ = tx.send(CloudEvent::Error(format!(
                "No player found with username @{clean}."
            )));
            ctx.request_repaint();
            return;
        };
        if target_id == session.user_id {
            let _ = tx.send(CloudEvent::Error("You cannot add yourself!".into()));
            ctx.request_repaint();
            return;
        }
        // Check if a friendship row already exists in either direction
        let me_enc = url_encode(&session.user_id);
        let tg_enc = url_encode(&target_id);
        let check_q = format!(
            "/rest/v1/friendships?or=(and(requester_id.eq.{me_enc},addressee_id.eq.{tg_enc}),and(requester_id.eq.{tg_enc},addressee_id.eq.{me_enc}))&select=id,requester_id,addressee_id,status"
        );
        if let Ok(val) = authed_json("GET", &check_q, &mut session, None, None, &tx) {
            let existing: Vec<RawFriendship> = serde_json::from_value(val).unwrap_or_default();
            if let Some(row) = existing.first() {
                if row.status == "accepted" {
                    let _ = tx.send(CloudEvent::Status(format!(
                        "You are already friends with @{found_name}!"
                    )));
                    spawn_fetch_friends(session, tx, ctx);
                    return;
                }
                if row.addressee_id == session.user_id {
                    // Incoming request already exists -> accept it automatically!
                    let patch_q = format!("/rest/v1/friendships?id=eq.{}", url_encode(&row.id));
                    let body = json!({ "status": "accepted" });
                    let _ = authed_json("PATCH", &patch_q, &mut session, None, Some(&body), &tx);
                    let _ = tx.send(CloudEvent::Status(format!(
                        "Accepted @{found_name}'s pending friend request!"
                    )));
                    spawn_fetch_friends(session, tx, ctx);
                    return;
                }
                let _ = tx.send(CloudEvent::Status(format!(
                    "Friend request to @{found_name} is already pending."
                )));
                spawn_fetch_friends(session, tx, ctx);
                return;
            }
        }
        let body = json!({
            "requester_id": session.user_id,
            "addressee_id": target_id,
            "status": "pending"
        });
        match authed_json("POST", "/rest/v1/friendships", &mut session, None, Some(&body), &tx) {
            Ok(_) => {
                let _ = tx.send(CloudEvent::Status(format!(
                    "Friend request sent to @{found_name}!"
                )));
                spawn_fetch_friends(session, tx, ctx);
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Could not add friend: {e}")));
                ctx.request_repaint();
            }
        }
    });
}

pub fn spawn_accept_friend(
    mut session: AuthSession,
    friendship_id: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let q = format!("/rest/v1/friendships?id=eq.{}", url_encode(&friendship_id));
        let body = json!({ "status": "accepted" });
        match authed_json("PATCH", &q, &mut session, None, Some(&body), &tx) {
            Ok(_) => {
                let _ = tx.send(CloudEvent::Status("Friend request accepted!".into()));
                spawn_fetch_friends(session, tx, ctx);
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Accept failed: {e}")));
                ctx.request_repaint();
            }
        }
    });
}

pub fn spawn_remove_friend(
    mut session: AuthSession,
    friendship_id: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let q = format!("/rest/v1/friendships?id=eq.{}", url_encode(&friendship_id));
        match authed_json("DELETE", &q, &mut session, None, None, &tx) {
            Ok(_) => {
                let _ = tx.send(CloudEvent::Status("Removed from friends.".into()));
                spawn_fetch_friends(session, tx, ctx);
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Remove failed: {e}")));
                ctx.request_repaint();
            }
        }
    });
}

pub fn spawn_fetch_messages(
    mut session: AuthSession,
    dm_peer_id: Option<String>,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let q = if let Some(peer) = dm_peer_id {
            let me = url_encode(&session.user_id);
            let p = url_encode(&peer);
            format!(
                "/rest/v1/messages?or=(and(sender_id.eq.{me},recipient_id.eq.{p}),and(sender_id.eq.{p},recipient_id.eq.{me}))&select=id,sender_id,sender_name,recipient_id,body,created_at&order=created_at.desc&limit=80"
            )
        } else {
            "/rest/v1/messages?recipient_id=is.null&select=id,sender_id,sender_name,recipient_id,body,created_at&order=created_at.desc&limit=80".to_owned()
        };
        match authed_json("GET", &q, &mut session, None, None, &tx) {
            Ok(val) => {
                let mut msgs: Vec<ChatMessage> = serde_json::from_value(val).unwrap_or_default();
                msgs.reverse();
                let _ = tx.send(CloudEvent::MessagesLoaded(msgs));
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Chat fetch failed: {e}")));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_send_message(
    mut session: AuthSession,
    recipient_id: Option<String>,
    body_text: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let text = body_text.trim().to_owned();
        if text.is_empty() {
            return;
        }
        ensure_own_profile(&mut session, &tx);
        let payload = json!({
            "sender_id": session.user_id,
            "sender_name": if session.username.is_empty() { "Explorer" } else { &session.username },
            "recipient_id": recipient_id,
            "body": text
        });
        match authed_json("POST", "/rest/v1/messages", &mut session, None, Some(&payload), &tx) {
            Ok(_) => {
                spawn_fetch_messages(session, recipient_id, tx, ctx);
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Send failed: {e}")));
                ctx.request_repaint();
            }
        }
    });
}

pub fn spawn_push_group_drops(
    mut session: AuthSession,
    drops: Vec<GroupDrop>,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        if drops.is_empty() {
            let _ = tx.send(CloudEvent::Status("No local Tracker drops to share.".into()));
            ctx.request_repaint();
            return;
        }
        ensure_own_profile(&mut session, &tx);
        let count = drops.len();
        let payload = Value::Array(
            drops
                .into_iter()
                .map(|d| {
                    json!({
                        "id": d.id,
                        "user_id": session.user_id,
                        "username": d.username,
                        "ore_name": d.ore_name,
                        "ore_key": d.ore_key,
                        "world": d.world,
                        "tier": d.tier,
                        "variant": d.variant,
                        "rarity_text": d.rarity_text,
                        "rarity_value": d.rarity_value,
                        "blocks_mined": d.blocks_mined,
                        "event": d.event,
                        "dropped_at": d.dropped_at,
                    })
                })
                .collect(),
        );
        match authed_json(
            "POST",
            "/rest/v1/group_drops",
            &mut session,
            Some("resolution=merge-duplicates"),
            Some(&payload),
            &tx,
        ) {
            Ok(_) => {
                let _ = tx.send(CloudEvent::Status(format!(
                    "Shared {count} drop(s) to Group Tracker!"
                )));
                spawn_fetch_group_drops(session, tx, ctx);
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Group drop share failed: {e}")));
                ctx.request_repaint();
            }
        }
    });
}

pub fn spawn_fetch_group_drops(
    mut session: AuthSession,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let q = "/rest/v1/group_drops?select=id,user_id,username,ore_name,ore_key,world,tier,variant,rarity_text,rarity_value,blocks_mined,event,dropped_at,created_at&order=dropped_at.desc,created_at.desc&limit=100";
        match authed_json("GET", q, &mut session, None, None, &tx) {
            Ok(val) => {
                let drops: Vec<GroupDrop> = serde_json::from_value(val).unwrap_or_default();
                let _ = tx.send(CloudEvent::GroupDropsLoaded(drops));
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Group Tracker failed: {e}")));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_delete_message(
    mut session: AuthSession,
    msg_id: String,
    dm_peer: Option<String>,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let q = format!("/rest/v1/messages?id=eq.{}", url_encode(&msg_id));
        match authed_json("DELETE", &q, &mut session, None, None, &tx) {
            Ok(_) => {
                spawn_fetch_messages(session, dm_peer, tx, ctx);
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Delete failed: {e}")));
                ctx.request_repaint();
            }
        }
    });
}

pub fn spawn_create_bomb_room(
    mut session: AuthSession,
    room: BombRoom,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        ensure_own_profile(&mut session, &tx);
        let payload = json!({
            "code": room.code,
            "host_id": session.user_id,
            "status": room.status,
            "state_json": room.state_json,
        });
        match authed_json(
            "POST",
            "/rest/v1/bomb_rooms",
            &mut session,
            Some("resolution=merge-duplicates"),
            Some(&payload),
            &tx,
        ) {
            Ok(_) => {
                let _ = tx.send(CloudEvent::BombRoomJoined(room));
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::BombRoomError(format!("Create room failed: {e}")));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_join_bomb_room(
    mut session: AuthSession,
    code: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        ensure_own_profile(&mut session, &tx);
        let clean = code.trim().to_uppercase();
        let q = format!(
            "/rest/v1/bomb_rooms?code=eq.{}&select=code,host_id,status,state_json",
            url_encode(&clean)
        );
        match authed_json("GET", &q, &mut session, None, None, &tx) {
            Ok(val) => {
                let Some(mut room) = val
                    .as_array()
                    .and_then(|a| a.first())
                    .cloned()
                    .and_then(|v| serde_json::from_value::<BombRoom>(v).ok())
                else {
                    let _ = tx.send(CloudEvent::BombRoomError(format!("Room {clean} not found.")));
                    ctx.request_repaint();
                    return;
                };
                if !room
                    .state_json
                    .players
                    .iter()
                    .any(|p| p.user_id == session.user_id)
                {
                    if room.status != "lobby" {
                        let _ = tx.send(CloudEvent::BombRoomError(
                            "That room is already in progress.".into(),
                        ));
                        ctx.request_repaint();
                        return;
                    }
                    let uname = if session.username.is_empty() {
                        "Explorer".to_owned()
                    } else {
                        session.username.clone()
                    };
                    room.state_json.players.push(BombPlayer {
                        user_id: session.user_id.clone(),
                        username: uname.clone(),
                        lives: 2,
                        score: 0,
                    });
                    room.state_json.rev = room.state_json.rev.saturating_add(1);
                    room.state_json.last_event = format!("@{uname} joined the lobby!");
                    let pq = format!("/rest/v1/bomb_rooms?code=eq.{}", url_encode(&clean));
                    let patch = json!({
                        "state_json": room.state_json,
                    });
                    let _ = authed_json("PATCH", &pq, &mut session, None, Some(&patch), &tx);
                }
                let _ = tx.send(CloudEvent::BombRoomJoined(room));
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::BombRoomError(format!("Join failed: {e}")));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_fetch_bomb_room(
    mut session: AuthSession,
    code: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let q = format!(
            "/rest/v1/bomb_rooms?code=eq.{}&select=code,host_id,status,state_json",
            url_encode(&code)
        );
        match authed_json("GET", &q, &mut session, None, None, &tx) {
            Ok(val) => {
                let mut room = val
                    .as_array()
                    .and_then(|a| a.first())
                    .cloned()
                    .and_then(|v| serde_json::from_value::<BombRoom>(v).ok());
                if let Some(ref r) = room {
                    if r.state_json.players.is_empty() {
                        let pq = format!("/rest/v1/bomb_rooms?code=eq.{}", url_encode(&r.code));
                        let _ = authed_json("DELETE", &pq, &mut session, None, None, &tx);
                        room = None;
                    }
                }
                let _ = tx.send(CloudEvent::BombRoomPolled(room));
            }
            Err(_) => {
                // Keep room state on transient network hiccup; BombRoomError clears inflight flag
                let _ = tx.send(CloudEvent::BombRoomError(String::new()));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_update_bomb_room(
    mut session: AuthSession,
    room: BombRoom,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let pq = format!("/rest/v1/bomb_rooms?code=eq.{}", url_encode(&room.code));
        if room.state_json.players.is_empty() {
            let _ = authed_json("DELETE", &pq, &mut session, None, None, &tx);
            let _ = tx.send(CloudEvent::BombRoomPolled(None));
            ctx.request_repaint();
            return;
        }
        let patch = json!({
            "host_id": room.host_id,
            "status": room.status,
            "state_json": room.state_json,
        });
        match authed_json("PATCH", &pq, &mut session, None, Some(&patch), &tx) {
            Ok(_) => {
                let _ = tx.send(CloudEvent::BombRoomPolled(Some(room)));
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::BombRoomError(format!("Room sync failed: {e}")));
            }
        }
        ctx.request_repaint();
    });
}

pub fn leave_bomb_room_sync(mut session: AuthSession, code: &str) {
    let (tx, _rx) = std::sync::mpsc::channel();
    let clean = code.trim().to_uppercase();
    let q = format!(
        "/rest/v1/bomb_rooms?code=eq.{}&select=code,host_id,status,state_json",
        url_encode(&clean)
    );
    let Ok(val) = authed_json("GET", &q, &mut session, None, None, &tx) else {
        return;
    };
    let Some(mut room) = val
        .as_array()
        .and_then(|a| a.first())
        .cloned()
        .and_then(|v| serde_json::from_value::<BombRoom>(v).ok())
    else {
        return;
    };
    room.state_json
        .players
        .retain(|p| p.user_id != session.user_id);
    let pq = format!("/rest/v1/bomb_rooms?code=eq.{}", url_encode(&clean));
    if room.state_json.players.is_empty() {
        let _ = authed_json("DELETE", &pq, &mut session, None, None, &tx);
        return;
    }
    if room.host_id == session.user_id {
        room.host_id = room.state_json.players[0].user_id.clone();
    }
    if room.state_json.turn_idx >= room.state_json.players.len() {
        room.state_json.turn_idx = 0;
    }
    room.state_json.rev = room.state_json.rev.saturating_add(1);
    let patch = json!({
        "host_id": room.host_id,
        "status": room.status,
        "state_json": room.state_json,
    });
    let _ = authed_json("PATCH", &pq, &mut session, None, Some(&patch), &tx);
}

pub fn spawn_leave_bomb_room(
    mut session: AuthSession,
    code: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let clean = code.trim().to_uppercase();
        let q = format!(
            "/rest/v1/bomb_rooms?code=eq.{}&select=code,host_id,status,state_json",
            url_encode(&clean)
        );
        let Ok(val) = authed_json("GET", &q, &mut session, None, None, &tx) else {
            return;
        };
        let Some(mut room) = val
            .as_array()
            .and_then(|a| a.first())
            .cloned()
            .and_then(|v| serde_json::from_value::<BombRoom>(v).ok())
        else {
            return;
        };
        let uname = if session.username.is_empty() {
            "Explorer".to_owned()
        } else {
            session.username.clone()
        };
        let before_len = room.state_json.players.len();
        room.state_json
            .players
            .retain(|p| p.user_id != session.user_id);
        if room.state_json.players.len() == before_len {
            return;
        }
        let pq = format!("/rest/v1/bomb_rooms?code=eq.{}", url_encode(&clean));
        if room.state_json.players.is_empty() {
            let _ = authed_json("DELETE", &pq, &mut session, None, None, &tx);
            ctx.request_repaint();
            return;
        }
        if room.host_id == session.user_id {
            room.host_id = room.state_json.players[0].user_id.clone();
        }
        if room.state_json.turn_idx >= room.state_json.players.len() {
            room.state_json.turn_idx = 0;
        }
        if room.status == "playing" {
            let alive: Vec<&BombPlayer> = room
                .state_json
                .players
                .iter()
                .filter(|p| p.lives > 0)
                .collect();
            if alive.len() <= 1 {
                room.status = "finished".into();
                room.state_json.winner = alive
                    .first()
                    .map(|p| p.username.clone())
                    .unwrap_or_else(|| "Nobody".into());
            }
        }
        room.state_json.rev = room.state_json.rev.saturating_add(1);
        room.state_json.last_event = format!("@{uname} left the room.");
        let patch = json!({
            "host_id": room.host_id,
            "status": room.status,
            "state_json": room.state_json,
        });
        let _ = authed_json("PATCH", &pq, &mut session, None, Some(&patch), &tx);
        ctx.request_repaint();
    });
}

pub fn spawn_fetch_leaderboard(
    mut session: AuthSession,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        match authed_json(
            "GET",
            "/rest/v1/profiles?select=*&limit=200",
            &mut session,
            None,
            None,
            &tx,
        ) {
            Ok(val) => {
                let profiles: Vec<CloudProfile> = serde_json::from_value(val).unwrap_or_default();
                let _ = tx.send(CloudEvent::LeaderboardLoaded(profiles));
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::Error(format!("Leaderboard failed: {e}")));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_heartbeat_presence(
    mut session: AuthSession,
    activity: String,
    active_title: String,
    tx: Sender<CloudEvent>,
) {
    thread::spawn(move || {
        let q = format!("/rest/v1/profiles?id=eq.{}", url_encode(&session.user_id));
        let now_iso = {
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let days = (secs / 86_400) as i64;
            let rem = secs % 86_400;
            let (y, m, d) = crate::civil_from_days(days);
            let hh = rem / 3600;
            let mm = (rem % 3600) / 60;
            let ss = rem % 60;
            format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
        };
        let patch = json!({
            "activity": activity,
            "active_title": active_title,
            "last_seen_at": now_iso,
        });
        let _ = authed_json("PATCH", &q, &mut session, None, Some(&patch), &tx);
    });
}

pub fn spawn_fetch_reactions(
    mut session: AuthSession,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        if let Ok(val) = authed_json(
            "GET",
            "/rest/v1/drop_reactions?select=drop_id,user_id,emoji&limit=1000",
            &mut session,
            None,
            None,
            &tx,
        ) {
            let list: Vec<DropReaction> = serde_json::from_value(val).unwrap_or_default();
            let _ = tx.send(CloudEvent::ReactionsLoaded(list));
            ctx.request_repaint();
        }
    });
}

pub fn spawn_toggle_reaction(
    mut session: AuthSession,
    drop_id: String,
    emoji: String,
    remove: bool,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        if remove {
            let q = format!(
                "/rest/v1/drop_reactions?drop_id=eq.{}&user_id=eq.{}&emoji=eq.{}",
                url_encode(&drop_id),
                url_encode(&session.user_id),
                url_encode(&emoji)
            );
            let _ = authed_json("DELETE", &q, &mut session, None, None, &tx);
        } else {
            let body = json!({
                "drop_id": drop_id,
                "user_id": session.user_id,
                "emoji": emoji,
            });
            let _ = authed_json(
                "POST",
                "/rest/v1/drop_reactions",
                &mut session,
                Some("resolution=ignore-duplicates"),
                Some(&body),
                &tx,
            );
        }
        spawn_fetch_reactions(session, tx, ctx);
    });
}

pub fn spawn_create_duel_room(
    mut session: AuthSession,
    room: DuelRoom,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        ensure_own_profile(&mut session, &tx);
        let payload = json!({
            "code": room.code,
            "host_id": session.user_id,
            "status": room.status,
            "state_json": room.state_json,
        });
        match authed_json(
            "POST",
            "/rest/v1/duel_rooms",
            &mut session,
            Some("resolution=merge-duplicates"),
            Some(&payload),
            &tx,
        ) {
            Ok(_) => {
                let _ = tx.send(CloudEvent::DuelRoomJoined(room));
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::DuelRoomError(format!("Create duel failed: {e}")));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_join_duel_room(
    mut session: AuthSession,
    code: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        ensure_own_profile(&mut session, &tx);
        let clean = code.trim().to_uppercase();
        let q = format!(
            "/rest/v1/duel_rooms?code=eq.{}&select=code,host_id,status,state_json",
            url_encode(&clean)
        );
        match authed_json("GET", &q, &mut session, None, None, &tx) {
            Ok(val) => {
                let Some(mut room) = val
                    .as_array()
                    .and_then(|a| a.first())
                    .cloned()
                    .and_then(|v| serde_json::from_value::<DuelRoom>(v).ok())
                else {
                    let _ = tx.send(CloudEvent::DuelRoomError(format!("Duel {clean} not found.")));
                    ctx.request_repaint();
                    return;
                };
                if !room
                    .state_json
                    .players
                    .iter()
                    .any(|p| p.user_id == session.user_id)
                {
                    if room.status != "lobby" {
                        let _ = tx.send(CloudEvent::DuelRoomError(
                            "That duel is already in progress.".into(),
                        ));
                        ctx.request_repaint();
                        return;
                    }
                    if room.state_json.players.len() >= 2 {
                        let _ = tx.send(CloudEvent::DuelRoomError("That 1v1 duel is full.".into()));
                        ctx.request_repaint();
                        return;
                    }
                    let uname = if session.username.is_empty() {
                        "Explorer".to_owned()
                    } else {
                        session.username.clone()
                    };
                    room.state_json.players.push(DuelPlayer {
                        user_id: session.user_id.clone(),
                        username: uname.clone(),
                        score: 0,
                        progress: 0,
                        finished: false,
                        finish_ms: 0,
                    });
                    room.state_json.rev = room.state_json.rev.saturating_add(1);
                    room.state_json.last_event = format!("@{uname} joined the duel!");
                    let pq = format!("/rest/v1/duel_rooms?code=eq.{}", url_encode(&clean));
                    let patch = json!({ "state_json": room.state_json });
                    let _ = authed_json("PATCH", &pq, &mut session, None, Some(&patch), &tx);
                }
                let _ = tx.send(CloudEvent::DuelRoomJoined(room));
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::DuelRoomError(format!("Join duel failed: {e}")));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_fetch_duel_room(
    mut session: AuthSession,
    code: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let q = format!(
            "/rest/v1/duel_rooms?code=eq.{}&select=code,host_id,status,state_json",
            url_encode(&code)
        );
        match authed_json("GET", &q, &mut session, None, None, &tx) {
            Ok(val) => {
                let mut room = val
                    .as_array()
                    .and_then(|a| a.first())
                    .cloned()
                    .and_then(|v| serde_json::from_value::<DuelRoom>(v).ok());
                if let Some(ref r) = room {
                    if r.state_json.players.is_empty() {
                        let pq = format!("/rest/v1/duel_rooms?code=eq.{}", url_encode(&r.code));
                        let _ = authed_json("DELETE", &pq, &mut session, None, None, &tx);
                        room = None;
                    }
                }
                let _ = tx.send(CloudEvent::DuelRoomPolled(room));
            }
            Err(_) => {
                let _ = tx.send(CloudEvent::DuelRoomError(String::new()));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_update_duel_room(
    mut session: AuthSession,
    room: DuelRoom,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let pq = format!("/rest/v1/duel_rooms?code=eq.{}", url_encode(&room.code));
        if room.state_json.players.is_empty() {
            let _ = authed_json("DELETE", &pq, &mut session, None, None, &tx);
            let _ = tx.send(CloudEvent::DuelRoomPolled(None));
            ctx.request_repaint();
            return;
        }
        let patch = json!({
            "host_id": room.host_id,
            "status": room.status,
            "state_json": room.state_json,
        });
        match authed_json("PATCH", &pq, &mut session, None, Some(&patch), &tx) {
            Ok(_) => {
                let _ = tx.send(CloudEvent::DuelRoomPolled(Some(room)));
            }
            Err(e) => {
                let _ = tx.send(CloudEvent::DuelRoomError(format!("Duel sync failed: {e}")));
            }
        }
        ctx.request_repaint();
    });
}

pub fn leave_duel_room_sync(mut session: AuthSession, code: &str) {
    let (tx, _rx) = std::sync::mpsc::channel();
    let clean = code.trim().to_uppercase();
    let q = format!(
        "/rest/v1/duel_rooms?code=eq.{}&select=code,host_id,status,state_json",
        url_encode(&clean)
    );
    let Ok(val) = authed_json("GET", &q, &mut session, None, None, &tx) else {
        return;
    };
    let Some(mut room) = val
        .as_array()
        .and_then(|a| a.first())
        .cloned()
        .and_then(|v| serde_json::from_value::<DuelRoom>(v).ok())
    else {
        return;
    };
    room.state_json
        .players
        .retain(|p| p.user_id != session.user_id);
    let pq = format!("/rest/v1/duel_rooms?code=eq.{}", url_encode(&clean));
    if room.state_json.players.is_empty() {
        let _ = authed_json("DELETE", &pq, &mut session, None, None, &tx);
        return;
    }
    if room.host_id == session.user_id {
        room.host_id = room.state_json.players[0].user_id.clone();
    }
    room.state_json.rev = room.state_json.rev.saturating_add(1);
    let patch = json!({
        "host_id": room.host_id,
        "status": room.status,
        "state_json": room.state_json,
    });
    let _ = authed_json("PATCH", &pq, &mut session, None, Some(&patch), &tx);
}

pub fn spawn_leave_duel_room(
    mut session: AuthSession,
    code: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let clean = code.trim().to_uppercase();
        let q = format!(
            "/rest/v1/duel_rooms?code=eq.{}&select=code,host_id,status,state_json",
            url_encode(&clean)
        );
        let Ok(val) = authed_json("GET", &q, &mut session, None, None, &tx) else {
            return;
        };
        let Some(mut room) = val
            .as_array()
            .and_then(|a| a.first())
            .cloned()
            .and_then(|v| serde_json::from_value::<DuelRoom>(v).ok())
        else {
            return;
        };
        let uname = if session.username.is_empty() {
            "Explorer".to_owned()
        } else {
            session.username.clone()
        };
        room.state_json
            .players
            .retain(|p| p.user_id != session.user_id);
        let pq = format!("/rest/v1/duel_rooms?code=eq.{}", url_encode(&clean));
        if room.state_json.players.is_empty() {
            let _ = authed_json("DELETE", &pq, &mut session, None, None, &tx);
            ctx.request_repaint();
            return;
        }
        if room.host_id == session.user_id {
            room.host_id = room.state_json.players[0].user_id.clone();
        }
        room.state_json.rev = room.state_json.rev.saturating_add(1);
        room.state_json.last_event = format!("@{uname} left the duel.");
        let patch = json!({
            "host_id": room.host_id,
            "status": room.status,
            "state_json": room.state_json,
        });
        let _ = authed_json("PATCH", &pq, &mut session, None, Some(&patch), &tx);
        ctx.request_repaint();
    });
}

pub fn spawn_fetch_public_bomb_rooms(
    mut session: AuthSession,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let q = "/rest/v1/bomb_rooms?status=eq.lobby&select=code,host_id,status,state_json&order=updated_at.desc&limit=30";
        if let Ok(val) = authed_json("GET", q, &mut session, None, None, &tx) {
            let mut rooms: Vec<BombRoom> = val
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| serde_json::from_value::<BombRoom>(v.clone()).ok())
                        .collect()
                })
                .unwrap_or_default();
            // Auto-clean empty lobbies & keep only public lobbies with players
            let mut public_rooms = Vec::new();
            for r in rooms.drain(..) {
                if r.state_json.players.is_empty() {
                    let pq = format!("/rest/v1/bomb_rooms?code=eq.{}", url_encode(&r.code));
                    let _ = authed_json("DELETE", &pq, &mut session, None, None, &tx);
                } else if r.state_json.is_public {
                    public_rooms.push(r);
                }
            }
            let _ = tx.send(CloudEvent::PublicBombRoomsLoaded(public_rooms));
            ctx.request_repaint();
        }
    });
}

pub fn spawn_fetch_public_duel_rooms(
    mut session: AuthSession,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let q = "/rest/v1/duel_rooms?status=eq.lobby&select=code,host_id,status,state_json&order=updated_at.desc&limit=30";
        if let Ok(val) = authed_json("GET", q, &mut session, None, None, &tx) {
            let mut rooms: Vec<DuelRoom> = val
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| serde_json::from_value::<DuelRoom>(v.clone()).ok())
                        .collect()
                })
                .unwrap_or_default();
            let mut public_rooms = Vec::new();
            for r in rooms.drain(..) {
                if r.state_json.players.is_empty() {
                    let pq = format!("/rest/v1/duel_rooms?code=eq.{}", url_encode(&r.code));
                    let _ = authed_json("DELETE", &pq, &mut session, None, None, &tx);
                } else if r.state_json.is_public && r.state_json.players.len() < 2 {
                    public_rooms.push(r);
                }
            }
            let _ = tx.send(CloudEvent::PublicDuelRoomsLoaded(public_rooms));
            ctx.request_repaint();
        }
    });
}

pub fn spawn_fetch_profile_by_id(
    mut session: AuthSession,
    user_id: String,
    tx: Sender<CloudEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let q = format!(
            "/rest/v1/profiles?id=eq.{}&select=*",
            url_encode(user_id.trim())
        );
        if let Ok(val) = authed_json("GET", &q, &mut session, None, None, &tx) {
            if let Some(prof) = val
                .as_array()
                .and_then(|a| a.first())
                .cloned()
                .and_then(|v| serde_json::from_value::<CloudProfile>(v).ok())
            {
                let _ = tx.send(CloudEvent::ProfileViewed(prof));
                ctx.request_repaint();
            }
        }
    });
}

