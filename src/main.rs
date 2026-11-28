#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod badges;
mod bomb;
mod cloud;
mod discord;
mod icons;
mod pages;
mod social;
mod theme;
mod updater;
mod v15;
mod v22;

use calamine::{open_workbook_auto, Data, Reader};
use eframe::egui;
use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::{
        mpsc::{self, Receiver, Sender},
        Arc, Mutex,
    },
    time::{Duration, Instant, UNIX_EPOCH},
};

const DATA_CACHE_VERSION: u32 = 2;

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
struct Ore {
    name: String,
    world: String,
    layer: String,
    cave: String,
    rarity: f64,
    ionized: Option<f64>,
    spectral: Option<f64>,
    spawn: String,
    event: String,
    tier: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
struct Event {
    name: String,
    world: String,
    message: String,
    rarity: String,
    duration: String,
    rate: String,
    effects: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
struct GameData {
    cache_version: u32,
    ores: Vec<Ore>,
    events: Vec<Event>,
    tiers: Vec<String>,
    source: String,
}
#[derive(Clone)]
struct CompletionEntry {
    key: String,
    name: String,
    world: String,
    layers: Vec<String>,
    badge_layers: Vec<String>,
    rarity: f64,
    tier: String,
}
fn default_true() -> bool {
    true
}
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Save {
    workbook: String,
    modified: u64,
    bytes: u64,
    records: HashMap<String, u64>,
    completed: HashSet<String>,
    completed_ionized: HashSet<String>,
    completed_spectral: HashSet<String>,
    completed_at: HashMap<String, String>,
    wishlist: Vec<String>,
    wiki_pages: HashMap<String, String>,
    custom_images: HashMap<String, String>,
    encyclopedia_search: String,
    encyclopedia_world: String,
    encyclopedia_tier: String,
    encyclopedia_only_events: bool,
    encyclopedia_sort: String,
    profile_name: String,
    profile_avatar: String,
    profile_theme: String,
    profile_bio: String,
    #[serde(default = "default_true")]
    show_profile_rarest_periods: bool,
    app_theme: String,
    app_font: String,
    image_mode: String,
    enc_split: f32,
    favorite_ores: Vec<String>,
    discord_bot_token: String,
    discord_channel_id: String,
    discord_old_channel_id: String,
    discord_player_name: String,
    discord_auto_sync: bool,
    #[serde(default = "default_sync_interval")]
    discord_sync_interval_secs: u64,
    discord_notifications: bool,
    discord_last_message_id: String,
    discord_drops: Vec<discord::DiscordDrop>,
    max_blocks_mined: u64,
    farm_sessions: Vec<v15::FarmSession>,
    cloud_access_token: String,
    cloud_refresh_token: String,
    cloud_user_id: String,
    cloud_email: String,
    cloud_username: String,
    cloud_last_sync_at: String,
    active_title: String,
    custom_goals: Vec<v22::CustomGoal>,
    sound_alerts: bool,
    custom_sound_path: String,
    bomb_multi_wins: u32,
    bomb_history: Vec<v22::BombMatchRecord>,
    admin_old_tracks_channel_id: String,
}
fn default_sync_interval() -> u64 {
    20
}
#[derive(PartialEq, Clone, Copy)]
enum Page {
    Home,
    Encyclopedia,
    Completionist,
    Tracker,
    Social,
    Profile,
    Games,
    Customization,
    Settings,
    Admin,
}
#[derive(PartialEq, Clone, Copy)]
enum MiniGame {
    Higher,
    Memory,
    Guesser,
    WorldLayer,
    Zoomed,
    LayerBomb,
    Duel,
}
#[derive(PartialEq, Clone, Copy)]
enum MemoryDifficulty {
    Easy,
    Medium,
    Hard,
}
impl MemoryDifficulty {
    fn grid(self) -> (usize, usize) {
        match self {
            Self::Easy => (4, 3),   // 12 cards (6 pairs)
            Self::Medium => (4, 4), // 16 cards (8 pairs)
            Self::Hard => (6, 4),   // 24 cards (12 pairs)
        }
    }
    fn record_key(self) -> &'static str {
        match self {
            Self::Easy => "memory_easy",
            Self::Medium => "memory_medium",
            Self::Hard => "memory_hard",
        }
    }
}
#[derive(Clone)]
struct MemoryCard {
    ore_idx: usize,
    matched: bool,
}
#[derive(PartialEq, Clone, Copy)]
enum ShareAction {
    CopyImage,
    SavePng,
}
#[derive(PartialEq, Clone, Copy)]
enum PickerKind {
    Avatar,
    Workbook,
    ExportSave,
    ImportSave,
    Font,
    CompareFriend,
    AdminHar,
}
struct App {
    data: GameData,
    save: Save,
    save_path: PathBuf,
    page: Page,
    selected: usize,
    search: String,
    world: String,
    tier: String,
    only_events: bool,
    sort: String,
    higher_streak: u64,
    note: String,
    left: usize,
    right: usize,
    revealed: bool,
    minigame: MiniGame,
    memory_diff: MemoryDifficulty,
    memory_cards: Vec<MemoryCard>,
    memory_flipped: Vec<usize>,
    memory_hide_at: Option<Instant>,
    memory_moves: u64,
    memory_started: Option<Instant>,
    memory_finished_secs: Option<u64>,
    guesser_ore: usize,
    guesser_log: f64,
    guesser_revealed: bool,
    guesser_last_pts: u64,
    guesser_round: u32,
    guesser_score: u64,
    guesser_finished: bool,
    wl_mode: v15::WlQuizMode,
    wl_ore: usize,
    wl_choices: Vec<String>,
    wl_picked: Option<usize>,
    wl_streak: u64,
    zoom_mode: v15::ZoomQuizMode,
    zoom_ore: usize,
    zoom_choices: Vec<String>,
    zoom_picked: Option<usize>,
    zoom_streak: u64,
    zoom_uv: [f32; 2],
    confirm_records: bool,
    erase_all_step: u8,
    logo_texture: Option<egui::TextureHandle>,
    image_tx: Sender<(String, String, String, Result<Vec<u8>, String>)>,
    image_rx: Receiver<(String, String, String, Result<Vec<u8>, String>)>,
    decoded_tx: Sender<(
        String,
        String,
        String,
        Result<Vec<DecodedImageFrame>, String>,
    )>,
    decoded_rx: Receiver<(
        String,
        String,
        String,
        Result<Vec<DecodedImageFrame>, String>,
    )>,
    image_inflight: Arc<Mutex<HashSet<String>>>,
    image_name: String,
    image_source: String,
    image_custom_source: String,
    image_frames: Vec<DecodedImageFrame>,
    image_texture: Option<egui::TextureHandle>,
    image_frame: usize,
    image_deadline: Instant,
    image_status: String,
    wiki_url_input: String,
    custom_image_input: String,
    wiki_url_error: String,
    icons: icons::Icons,
    hide_done: bool,
    profile_editing: bool,
    profile_name_input: String,
    profile_bio_input: String,
    profile_avatar_input: String,
    profile_avatar_error: String,
    profile_avatar_loading: bool,
    avatar_texture: Option<egui::TextureHandle>,
    avatar_loaded_source: String,
    avatar_tx: Sender<(String, Result<egui::ColorImage, String>)>,
    avatar_rx: Receiver<(String, Result<egui::ColorImage, String>)>,
    picker_tx: Sender<(PickerKind, Option<String>)>,
    picker_rx: Receiver<(PickerKind, Option<String>)>,
    picker_open: bool,
    badge_filter: usize,
    fav_ore_search: String,
    share_card_open: bool,
    share_card_rect: Option<egui::Rect>,
    share_pending_action: Option<ShareAction>,
    share_feedback: String,
    share_tx: Sender<String>,
    share_rx: Receiver<String>,
    workbook_tx: Sender<(PathBuf, Result<GameData, String>)>,
    workbook_rx: Receiver<(PathBuf, Result<GameData, String>)>,
    workbook_loading: bool,
    discord_tx: Sender<discord::DiscordEvent>,
    discord_rx: Receiver<discord::DiscordEvent>,
    discord_syncing: bool,
    discord_status: String,
    discord_error: bool,
    discord_show_token: bool,
    discord_next_sync: Instant,
    drop_search: String,
    tracker_tab: v15::TrackerTab,
    tracker_world: String,
    tracker_tier: String,
    tracker_variant: String,
    tracker_sort: String,
    analytics_weekly: bool,
    friend_compare_open: bool,
    friend_code_input: String,
    friend_name: String,
    friend_completed: HashSet<String>,
    friend_loaded: bool,
    friend_status: String,
    friend_tab: v15::CompareTab,
    cloud_tx: Sender<cloud::CloudEvent>,
    cloud_rx: Receiver<cloud::CloudEvent>,
    social_tab: social::SocialTab,
    cloud_signup_mode: bool,
    cloud_email_input: String,
    cloud_password_input: String,
    cloud_username_input: String,
    cloud_busy: bool,
    cloud_status: String,
    cloud_error: bool,
    cloud_friends: Vec<cloud::FriendEntry>,
    cloud_add_friend_input: String,
    cloud_chat_peer: Option<String>,
    cloud_messages: Vec<cloud::ChatMessage>,
    cloud_chat_input: String,
    cloud_group_drops: Vec<cloud::GroupDrop>,
    cloud_group_friends_only: bool,
    cloud_next_poll: Instant,
    cloud_view_profile: Option<cloud::CloudProfile>,
    cloud_emoji_open: bool,
    cloud_emoji_tab: usize,
    cloud_reply_to: Option<(String, String, String)>,
    cloud_chat_jump_to: Option<String>,
    cloud_chat_highlight: Option<(String, Instant)>,
    cloud_unread_chat: bool,
    cloud_last_seen_msg_id: String,
    cloud_ore_picker_open: bool,
    cloud_ore_search: String,
    cloud_dirty_at: std::cell::Cell<Option<Instant>>,
    cloud_applying_remote: std::cell::Cell<bool>,
    cloud_startup_sync: bool,
    cloud_leaderboard: Vec<cloud::CloudProfile>,
    cloud_lb_friends_only: bool,
    cloud_lb_sort: social::LeaderboardSort,
    cloud_reactions: Vec<cloud::DropReaction>,
    cloud_next_presence: Instant,
    cloud_last_activity: String,
    bomb_mode: bomb::BombMode,
    bomb_cfg_secs: u64,
    bomb_cfg_lives: u8,
    bomb_cfg_dm_enabled: bool,
    bomb_cfg_dm_secs: u64,
    bomb_solo_started: Instant,
    bomb_solo_dm_active: bool,
    bomb_mp_match_started: Instant,
    bomb_cfg_public: bool,
    bomb_public_rooms: Vec<cloud::BombRoom>,
    bomb_public_next_poll: Instant,
    bomb_hints_enabled: bool,
    bomb_last_recorded: String,
    bomb_solo_active: bool,
    bomb_solo_over: bool,
    bomb_solo_lives: u8,
    bomb_solo_score: u32,
    bomb_solo_world: String,
    bomb_solo_layer: String,
    bomb_solo_used: Vec<String>,
    bomb_solo_turn_secs: f32,
    bomb_solo_deadline: Instant,
    bomb_room: Option<cloud::BombRoom>,
    bomb_join_code: String,
    bomb_input: String,
    bomb_feedback: String,
    bomb_focus_input: bool,
    bomb_next_poll: Instant,
    bomb_joining: bool,
    bomb_poll_inflight: bool,
    bomb_turn_rev: u64,
    bomb_turn_started: Instant,
    bomb_timeout_sent_rev: u64,
    duel_quiz_kind: v22::DuelQuizKind,
    duel_cfg_public: bool,
    duel_public_rooms: Vec<cloud::DuelRoom>,
    duel_public_next_poll: Instant,
    duel_room: Option<cloud::DuelRoom>,
    peer_avatars: HashMap<String, egui::TextureHandle>,
    peer_avatar_loading: HashSet<String>,
    peer_avatar_tx: Sender<(String, Result<egui::ColorImage, String>)>,
    peer_avatar_rx: Receiver<(String, Result<egui::ColorImage, String>)>,
    cloud_profile_cache: HashMap<String, cloud::CloudProfile>,
    duel_join_code: String,
    duel_feedback: String,
    duel_joining: bool,
    duel_poll_inflight: bool,
    duel_next_poll: Instant,
    duel_started_local: Instant,
    goal_kind_idx: usize,
    goal_world: String,
    goal_layer: String,
    goal_tier: String,
    goal_target_input: String,
    flex_card_drop: Option<(discord::DiscordDrop, String)>,
    backup_status: String,
    update_tx: Sender<updater::UpdateEvent>,
    update_rx: Receiver<updater::UpdateEvent>,
    update_busy: bool,
    update_status: String,
    update_error: bool,
    update_available: Option<updater::ReleaseInfo>,
    admin_bot_token: String,
    admin_show_token: bool,
    admin_har_path: String,
    admin_roblox_user: String,
    admin_before_date: String,
    admin_preview: Option<discord::HarPreview>,
    admin_running: bool,
    admin_cancel: Arc<std::sync::atomic::AtomicBool>,
    admin_status: String,
    admin_error: bool,
    admin_progress: (usize, usize),
    admin_last_label: String,
    admin_tx: Sender<discord::HarImportEvent>,
    admin_rx: Receiver<discord::HarImportEvent>,
}

struct DecodedImageFrame {
    size: [usize; 2],
    rgba: Vec<u8>,
    delay: Duration,
}

const FANDOM_API: &str = "https://rex-reincarnated.fandom.com/api.php";

pub(crate) fn curl_bin() -> &'static str {
    #[cfg(windows)]
    {
        "curl.exe"
    }
    #[cfg(not(windows))]
    {
        "curl"
    }
}

pub(crate) fn no_window(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn curl_bytes(url: &str) -> Result<Vec<u8>, String> {
    curl_bytes_with_referer(url, "https://rex-reincarnated.fandom.com/")
}

fn curl_bytes_with_referer(url: &str, referer: &str) -> Result<Vec<u8>, String> {
    let mut cmd = std::process::Command::new(curl_bin());
    no_window(&mut cmd);
    let output = cmd
        .args([
            "-L",
            "--proto",
            "=http,https",
            "--proto-redir",
            "=http,https",
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "12",
            "--connect-timeout",
            "5",
            "--referer",
            referer,
            "--header",
            "Accept: application/json,image/avif,image/webp,image/png,image/*,*/*;q=0.8",
            "-A",
            "REx-Companion/0.1 (+https://rex-reincarnated.fandom.com/wiki/REx:_Reincarnated_Wiki)",
            url,
        ])
        .output()
        .map_err(|e| format!("curl unavailable: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(output.stdout)
}

fn url_encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn decode_url_component(value: &str) -> Option<String> {
    let mut decoded = Vec::new();
    let mut bytes = value.bytes();
    while let Some(byte) = bytes.next() {
        match byte {
            b'%' => {
                let hex = [bytes.next()?, bytes.next()?];
                decoded.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
            }
            b'+' => decoded.push(b' '),
            _ => decoded.push(byte),
        }
    }
    String::from_utf8(decoded).ok()
}

fn fandom_file_from_page_url(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://rex-reincarnated.fandom.com/wiki/")
        .or_else(|| url.strip_prefix("http://rex-reincarnated.fandom.com/wiki/"))?;
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    if let Some(file) = query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(key, value)| key.eq_ignore_ascii_case("file").then_some(value))
        .and_then(decode_url_component)
    {
        let file = file
            .strip_prefix("File:")
            .or_else(|| file.strip_prefix("Image:"))
            .unwrap_or(&file);
        return Some(format!("File:{file}"));
    }
    let title = decode_url_component(path)?;
    (title.starts_with("File:") || title.starts_with("Image:"))
        .then(|| title.replacen("Image:", "File:", 1))
}

fn infobox_file(html: &str) -> Option<String> {
    let marker = html
        .find("pi-image")
        .or_else(|| html.find("data-source=\"image\""))?;
    let area = &html[marker..(marker + 8000).min(html.len())];
    let href_at = area.find("/wiki/File:")? + "/wiki/File:".len();
    let encoded = &area[href_at..];
    let end = encoded.find(['"', '?', '#']).unwrap_or(encoded.len());
    let mut decoded = Vec::new();
    let mut bytes = encoded[..end].as_bytes().iter().copied();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let a = bytes.next()?;
            let b = bytes.next()?;
            let hex = [a, b];
            let hex = std::str::from_utf8(&hex).ok()?;
            decoded.push(u8::from_str_radix(hex, 16).ok()?);
        } else {
            decoded.push(byte);
        }
    }
    let title = String::from_utf8(decoded).ok()?;
    let title = title.replace('_', " ");
    Some(format!("File:{title}"))
}

fn infobox_file_from_wikitext(wikitext: &str) -> Option<String> {
    for line in wikitext.lines() {
        let Some((key, value)) = line.trim().trim_start_matches('|').split_once('=') else {
            continue;
        };
        if !key.trim().eq_ignore_ascii_case("image") {
            continue;
        }
        let value = value.trim();
        let value = value
            .strip_prefix("[[")
            .unwrap_or(value)
            .split(['|', ']', '\n'])
            .next()?;
        let title = value
            .strip_prefix("File:")
            .or_else(|| value.strip_prefix("Image:"))?;
        return Some(format!("File:{}", title.trim()));
    }
    None
}

fn lead_image_url(response: &serde_json::Value, wanted: &str) -> Option<String> {
    let normalize = |s: &str| {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let wanted = normalize(wanted);
    let pages = response["query"]["pages"].as_object()?;
    let mut matches: Vec<(usize, String)> = pages
        .values()
        .filter_map(|page| {
            let title = page["title"].as_str()?;
            let file = page["pageimage"].as_str()?;
            let file_lower = file.to_lowercase();
            if file_lower.contains("ionized") || file_lower.contains("spectral") {
                return None;
            }
            let key = normalize(title);
            let score = if key == wanted {
                0
            } else if key.starts_with(&wanted) || key.contains(&wanted) {
                1
            } else {
                2
            };
            let source = if file_lower.ends_with(".gif") {
                page["original"]["source"].as_str()
            } else {
                page["thumbnail"]["source"]
                    .as_str()
                    .or_else(|| page["original"]["source"].as_str())
            }?;
            Some((score, source.to_owned()))
        })
        .collect();
    matches.sort_by_key(|entry| entry.0);
    matches.into_iter().next().map(|entry| entry.1)
}

fn save_image(url: &str, path: &Path) -> Result<Vec<u8>, String> {
    save_image_with_referer(url, path, "https://rex-reincarnated.fandom.com/")
}

fn save_image_with_referer(url: &str, path: &Path, referer: &str) -> Result<Vec<u8>, String> {
    let bytes = curl_bytes_with_referer(url, referer)
        .map_err(|e| format!("Failed to download Fandom image: {e}"))?;
    if image::guess_format(&bytes).is_err()
        && !bytes.starts_with(b"GIF87a")
        && !bytes.starts_with(b"GIF89a")
    {
        return Err("Format d’image non pris en charge".into());
    }
    let _ = fs::write(path, &bytes);
    Ok(bytes)
}

fn fit_rgba(width: usize, height: usize, rgba: &[u8]) -> ([usize; 2], Vec<u8>) {
    let scale = (512.0 / width.max(height) as f32).min(1.0);
    let size = [
        ((width as f32 * scale).round() as usize).max(1),
        ((height as f32 * scale).round() as usize).max(1),
    ];
    if size == [width, height] {
        return (size, rgba.to_vec());
    }
    let Some(image) = image::RgbaImage::from_raw(width as u32, height as u32, rgba.to_vec()) else {
        return (size, rgba.to_vec());
    };
    let resized = image::imageops::resize(
        &image,
        size[0] as u32,
        size[1] as u32,
        image::imageops::FilterType::Triangle,
    );
    (size, resized.into_raw())
}

fn decode_image(bytes: &[u8]) -> Result<Vec<DecodedImageFrame>, String> {
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = options
            .read_info(std::io::Cursor::new(bytes))
            .map_err(|e| format!("GIF illisible : {e}"))?;
        let (width, height) = (decoder.width() as usize, decoder.height() as usize);
        if width == 0 || height == 0 || width.saturating_mul(height) > 16_777_216 {
            return Err("Dimensions GIF trop grandes".into());
        }
        let mut canvas = vec![0u8; width * height * 4];
        let mut frames = Vec::new();
        while let Some(frame) = decoder
            .read_next_frame()
            .map_err(|e| format!("GIF illisible : {e}"))?
        {
            let (left, top) = (frame.left as usize, frame.top as usize);
            let (frame_width, frame_height) = (frame.width as usize, frame.height as usize);
            let buffer = frame.buffer.as_ref();
            for y in 0..frame_height {
                for x in 0..frame_width {
                    let source = (y * frame_width + x) * 4;
                    let target = ((top + y) * width + left + x) * 4;
                    if target + 3 < canvas.len()
                        && source + 3 < buffer.len()
                        && buffer[source + 3] != 0
                    {
                        canvas[target..target + 4].copy_from_slice(&buffer[source..source + 4]);
                    }
                }
            }
            let (size, rgba) = fit_rgba(width, height, &canvas);
            frames.push(DecodedImageFrame {
                size,
                rgba,
                delay: Duration::from_millis(u64::from(frame.delay.max(5)) * 10),
            });
            if frame.dispose == gif::DisposalMethod::Background {
                for y in top..(top + frame_height).min(height) {
                    let start = (y * width + left.min(width)) * 4;
                    let end = (y * width + (left + frame_width).min(width)) * 4;
                    canvas[start..end].fill(0);
                }
            }
            if frames.len() >= 60 {
                break;
            }
        }
        return if frames.is_empty() {
            Err("GIF sans image exploitable".into())
        } else {
            Ok(frames)
        };
    }

    let image = image::load_from_memory(bytes)
        .map_err(|e| format!("Unreadable image: {e}"))?
        .to_rgba8();
    let (size, rgba) = fit_rgba(
        image.width() as usize,
        image.height() as usize,
        image.as_raw(),
    );
    Ok(vec![DecodedImageFrame {
        size,
        rgba,
        delay: Duration::from_secs(1),
    }])
}

fn image_cache_path_for(
    name: &str,
    custom_url: Option<&str>,
    custom_image_url: Option<&str>,
) -> PathBuf {
    let cache = dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("rex-reincarnated")
        .join("block-images");
    let _ = fs::create_dir_all(&cache);
    let key = format!(
        "{:x}",
        format!(
            "infobox-v5:{name}:{}:{}",
            custom_url.unwrap_or_default(),
            custom_image_url.unwrap_or_default()
        )
        .bytes()
        .fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619))
    );
    cache.join(format!("{key}.img"))
}

fn queue_image_fetch(
    name: &str,
    custom_url: Option<&str>,
    custom_image_url: Option<&str>,
    ctx: &egui::Context,
    tx: &Sender<(String, String, String, Result<Vec<u8>, String>)>,
    inflight: &Arc<Mutex<HashSet<String>>>,
) {
    let source = custom_url.unwrap_or_default().to_owned();
    let image_source = custom_image_url.unwrap_or_default().to_owned();
    let task_key = format!("{name}::{source}::{image_source}");
    let Ok(mut tasks) = inflight.lock() else {
        return;
    };
    if tasks.contains(&task_key) || tasks.len() >= 6 {
        return;
    }
    tasks.insert(task_key.clone());
    drop(tasks);
    let name = name.to_owned();
    let tx = tx.clone();
    let inflight = Arc::clone(inflight);
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let result = fetch_block_image(
            &name,
            (!source.is_empty()).then_some(source.as_str()),
            (!image_source.is_empty()).then_some(image_source.as_str()),
        );
        if let Ok(mut tasks) = inflight.lock() {
            tasks.remove(&task_key);
        }
        let _ = tx.send((name, source, image_source, result));
        ctx.request_repaint();
    });
}

fn valid_image_url(url: &str) -> bool {
    let Some((scheme, rest)) = url.trim().split_once("://") else {
        return false;
    };
    if !matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https") {
        return false;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    !host.is_empty() && !host.contains('@') && !host.chars().any(char::is_whitespace)
}

fn wiki_title_from_url(url: &str) -> Result<String, String> {
    let url = url.trim();
    let path = [
        "https://rex-reincarnated.fandom.com/wiki/",
        "http://rex-reincarnated.fandom.com/wiki/",
    ]
    .iter()
    .find_map(|prefix| url.strip_prefix(prefix))
    .ok_or_else(|| "URL must be a REx: Reincarnated Wiki page".to_owned())?;
    let encoded = path.split(['?', '#']).next().unwrap_or_default();
    if encoded.is_empty() {
        return Err("Le lien ne contient pas de titre de page".into());
    }
    let mut decoded = Vec::new();
    let mut bytes = encoded.as_bytes().iter().copied();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let a = bytes.next().ok_or("Malformed wiki URL")?;
            let b = bytes.next().ok_or("Malformed wiki URL")?;
            let hex = [a, b];
            decoded.push(
                u8::from_str_radix(std::str::from_utf8(&hex).map_err(|e| e.to_string())?, 16)
                    .map_err(|e| e.to_string())?,
            );
        } else {
            decoded.push(byte);
        }
    }
    String::from_utf8(decoded)
        .map(|s| s.replace('_', " "))
        .map_err(|e| e.to_string())
}

fn fetch_block_image(
    name: &str,
    custom_url: Option<&str>,
    custom_image_url: Option<&str>,
) -> Result<Vec<u8>, String> {
    let path = image_cache_path_for(name, custom_url, custom_image_url);
    if let Ok(bytes) = fs::read(&path) {
        if !bytes.is_empty() {
            return Ok(bytes);
        }
    }
    if let Some(url) = custom_image_url {
        if !valid_image_url(url) {
            return Err("L’URL d’image doit commencer par http:// ou https://".into());
        }
        if let Some(file) = fandom_file_from_page_url(url) {
            let api = format!(
                "{FANDOM_API}?action=query&format=json&prop=imageinfo&iiprop=url&titles={}",
                url_encode(&file)
            );
            let response: serde_json::Value = serde_json::from_slice(
                &curl_bytes(&api).map_err(|e| format!("Fandom GIF lookup: {e}"))?,
            )
            .map_err(|e| format!("Invalid imageinfo response: {e}"))?;
            let file_url = response["query"]["pages"]
                .as_object()
                .and_then(|pages| pages.values().next())
                .and_then(|page| page["imageinfo"].as_array())
                .and_then(|images| images.first())
                .and_then(|image| image["url"].as_str())
                .ok_or_else(|| format!("File not found on wiki: {file}"))?;
            return save_image_with_referer(file_url, &path, url);
        }
        return save_image(url, &path);
    }

    // Fast path: MediaWiki returns the page's lead image and its original URL
    // in one request. On these pages this is the image shown in the infobox.
    let title = match custom_url {
        Some(url) => wiki_title_from_url(url)?,
        None => name.to_owned(),
    };
    let direct = format!(
            "{FANDOM_API}?action=query&format=json&redirects=1&prop=pageimages&piprop=thumbnail%7Coriginal&pithumbsize=320&titles={}",
        url_encode(&title)
    );
    if let Ok(body) = curl_bytes(&direct) {
        if let Ok(response) = serde_json::from_slice::<serde_json::Value>(&body) {
            if let Some(url) = lead_image_url(&response, &title) {
                return save_image(&url, &path);
            }
        }
    }

    // If the workbook label differs from the wiki title, search with page
    // images enabled so the title lookup and image lookup remain one request.
    let generator = format!(
        "{FANDOM_API}?action=query&format=json&generator=search&gsrnamespace=0&gsrlimit=10&gsrsearch={}&prop=pageimages&piprop=thumbnail%7Coriginal&pithumbsize=320",
        url_encode(if custom_url.is_some() { "" } else { name })
    );
    if custom_url.is_none() {
        if let Ok(body) = curl_bytes(&generator) {
            if let Ok(response) = serde_json::from_slice::<serde_json::Value>(&body) {
                if let Some(url) = lead_image_url(&response, name) {
                    return save_image(&url, &path);
                }
            }
        }
    }

    let mut pages: Vec<String> = if custom_url.is_some() {
        vec![title.clone()]
    } else {
        let search = format!(
            "{FANDOM_API}?action=query&format=json&list=search&srnamespace=0&srlimit=10&srsearch={}",
            url_encode(name)
        );
        let response: serde_json::Value = serde_json::from_slice(
            &curl_bytes(&search).map_err(|e| format!("Recherche Fandom : {e}"))?,
        )
        .map_err(|e| format!("Invalid Fandom search response: {e}"))?;
        response["query"]["search"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|entry| entry["title"].as_str().map(str::to_owned))
            .collect()
    };
    let normalized = |s: &str| {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let wanted = normalized(name);
    pages.sort_by_key(|title| {
        let key = normalized(title);
        if key == wanted {
            0
        } else if key.starts_with(&wanted) || key.contains(&wanted) {
            1
        } else {
            2
        }
    });
    let mut file = None;
    for page in pages {
        let page_key = normalized(&page);
        if custom_url.is_none()
            && page_key != wanted
            && !page_key.starts_with(&wanted)
            && !page_key.contains(&wanted)
        {
            continue;
        }
        let api = format!(
            "{FANDOM_API}?action=parse&format=json&prop=text%7Cwikitext&page={}",
            url_encode(&page)
        );
        let body = curl_bytes(&api).map_err(|e| format!("Page Fandom « {page} » : {e}"))?;
        let response: serde_json::Value =
            serde_json::from_slice(&body).map_err(|e| format!("Page Fandom illisible : {e}"))?;
        let html = response["parse"]["text"]["*"]
            .as_str()
            .ok_or_else(|| format!("Page wiki « {page} » introuvable"))?;
        let wikitext = response["parse"]["wikitext"]["*"]
            .as_str()
            .or_else(|| response["parse"]["wikitext"].as_str())
            .unwrap_or_default();
        file = infobox_file(html).or_else(|| infobox_file_from_wikitext(wikitext));
        if file.is_none() {
            // PageImages uses MediaWiki's lead-image selection, which on these
            // pages is the image displayed in the right-hand infobox.
            let api = format!(
                "{FANDOM_API}?action=query&format=json&prop=pageimages&piprop=name&titles={}",
                url_encode(&page)
            );
            let body = curl_bytes(&api)
                .map_err(|e| format!("Fandom lead image '{page}': {e}"))?;
            let response: serde_json::Value = serde_json::from_slice(&body)
                .map_err(|e| format!("Invalid lead image response: {e}"))?;
            file = response["query"]["pages"]
                .as_object()
                .and_then(|p| p.values().next())
                .and_then(|p| p["pageimage"].as_str())
                .filter(|image| {
                    let image = image.to_lowercase();
                    !image.contains("ionized") && !image.contains("spectral")
                })
                .map(|image| format!("File:{image}"));
        }
        if file.is_some() {
            break;
        }
    }
    let file = file.ok_or_else(|| format!("Missing infobox image for '{name}'"))?;
    let api = format!(
        "{FANDOM_API}?action=query&format=json&prop=imageinfo&iiprop=url&titles={}",
        url_encode(&file)
    );
    let response: serde_json::Value = serde_json::from_slice(
        &curl_bytes(&api).map_err(|e| format!("Fandom image metadata: {e}"))?,
    )
    .map_err(|e| format!("Invalid Fandom metadata: {e}"))?;
    let url = response["query"]["pages"]
        .as_object()
        .and_then(|p| p.values().next())
        .and_then(|p| p["imageinfo"].as_array())
        .and_then(|a| a.first())
        .and_then(|i| i["url"].as_str())
        .ok_or_else(|| "URL de l’image introuvable".to_string())?;
    save_image(url, &path)
}

fn text(c: &Data) -> String {
    match c {
        Data::String(s) => s.clone(),
        Data::Float(v) => {
            if v.fract() == 0. {
                format!("{v:.0}")
            } else {
                v.to_string()
            }
        }
        Data::Int(v) => v.to_string(),
        Data::Bool(v) => v.to_string(),
        _ => String::new(),
    }
}
fn number(c: &Data) -> Option<f64> {
    match c {
        Data::Float(v) => Some(*v),
        Data::Int(v) => Some(*v as f64),
        Data::String(s) => s.replace(',', "").parse().ok(),
        _ => None,
    }
}
fn cell(row: &[Data], i: usize) -> String {
    row.get(i).map(text).unwrap_or_default().trim().to_owned()
}
fn event_world(header: &str) -> String {
    if let Some((_, region)) = header.split_once(',') {
        return region.trim().trim_end_matches(" Events").to_owned();
    }
    if let (Some(start), Some(end)) = (header.find('('), header.find(')')) {
        if end > start {
            return header[start + 1..end].trim().to_owned();
        }
    }
    "Event".into()
}
fn base_rarity(value: &str) -> Option<f64> {
    let base = value.split_once("Base:")?.1;
    let token: String = base
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == ',' || *c == '.')
        .collect();
    token.replace(',', "").parse().ok()
}

fn format_cave_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.to_lowercase().ends_with("cave") {
        trimmed.to_owned()
    } else {
        format!("{trimmed} Cave")
    }
}

fn parse(path: &Path) -> Result<GameData, String> {
    let mut wb = open_workbook_auto(path).map_err(|e| e.to_string())?;
    let mut out = GameData {
        cache_version: DATA_CACHE_VERSION,
        source: path.display().to_string(),
        ..Default::default()
    };
    // Prefer the user's normalized workbook table. Its tier and rarity cells are
    // the source data; the app does not synthesize or override those values.
    for sheet in wb.sheet_names().to_owned() {
        let Ok(range) = wb.worksheet_range(&sheet) else {
            continue;
        };
        for (header_row, row) in range.rows().enumerate() {
            let headers: Vec<String> = row.iter().map(|c| text(c).trim().to_lowercase()).collect();
            let find = |names: &[&str]| headers.iter().position(|h| names.contains(&h.as_str()));
            let (Some(name_col), Some(rarity_col), Some(world_col), Some(layer_col)) = (
                find(&["block name", "ore name", "name"]),
                find(&["rarity", "base rarity", "normal rarity"]),
                find(&["world", "world name"]),
                find(&["layer", "layer name"]),
            ) else {
                continue;
            };
            let tier_col = find(&["rarity tier", "tier"]);
            let cave_col = find(&["cave", "cave name"]);
            let ion_col = find(&["ionized", "ionized rarity"]);
            let spec_col = find(&["spectral", "spectral rarity"]);
            let spawn_col = find(&["spawn message", "spawn"]);
            let mut canonical = GameData {
                cache_version: DATA_CACHE_VERSION,
                source: path.display().to_string(),
                ..Default::default()
            };
            for data_row in range.rows().skip(header_row + 1) {
                let name = cell(data_row, name_col);
                let world = cell(data_row, world_col);
                let layer = cell(data_row, layer_col);
                let Some(rarity) = data_row.get(rarity_col).and_then(number) else {
                    continue;
                };
                if name.is_empty() || world.is_empty() {
                    continue;
                }
                let raw_cave = cave_col.map(|i| cell(data_row, i)).unwrap_or_default();
                let cave = format_cave_name(&raw_cave);
                let location = if !cave.is_empty() {
                    if layer.is_empty() || layer.eq_ignore_ascii_case("all") {
                        cave.clone()
                    } else {
                        format!("{layer} · {cave}")
                    }
                } else {
                    layer
                };
                canonical.ores.push(Ore {
                    name,
                    world,
                    layer: location,
                    cave,
                    rarity,
                    ionized: ion_col.and_then(|i| data_row.get(i)).and_then(number),
                    spectral: spec_col.and_then(|i| data_row.get(i)).and_then(number),
                    spawn: spawn_col.map(|i| cell(data_row, i)).unwrap_or_default(),
                    event: String::new(),
                    tier: tier_col.map(|i| cell(data_row, i)).unwrap_or_default(),
                });
            }
            if !canonical.ores.is_empty() {
                canonical.ores.sort_by(|a, b| a.rarity.total_cmp(&b.rarity));
                return Ok(canonical);
            }
        }
    }
    // Caves: four-column tables (ore, base odds, ionized odds, spectral odds), headed by layer names.
    if let Ok(r) = wb.worksheet_range("Caves") {
        let mut world = "Monde inconnu".to_string();
        let mut groups: Vec<(usize, String)> = Vec::new();
        for row in r.rows() {
            let mut world_changed = false;
            for v in row {
                let h = text(v);
                if h.starts_with("World ") || h.starts_with("Subworld ") {
                    world_changed = true;
                    world = h
                        .split_once(',')
                        .map(|(_, w)| w.trim())
                        .unwrap_or(&h)
                        .to_string();
                }
            }
            if world_changed {
                groups.clear();
            }
            let mut c = 0;
            while c < row.len() {
                let h = cell(row, c);
                if h.ends_with("Layer") || h.ends_with("Cave") || h.contains(" Cave (") {
                    let label = h.split(" (").next().unwrap_or(&h).to_string();
                    groups.push((c, label));
                }
                c += 1;
            }
            for (start, layer) in groups.clone() {
                if row.len() <= start + 1 {
                    continue;
                }
                let name = cell(row, start);
                let Some(base) = row.get(start + 1).and_then(number) else {
                    continue;
                };
                if name.is_empty() || ["Rarity", "Version", "Status"].contains(&name.as_str()) {
                    continue;
                }
                let ion = row.get(start + 2).and_then(number);
                let spec = row.get(start + 3).and_then(number);
                if !out.ores.iter().any(|o| {
                    o.name.eq_ignore_ascii_case(&name) && o.world == world && o.layer == layer
                }) {
                    out.ores.push(Ore {
                        name,
                        world: world.clone(),
                        layer: layer.clone(),
                        cave: if layer.to_lowercase().contains("cave") {
                            layer.clone()
                        } else {
                            String::new()
                        },
                        rarity: base,
                        ionized: ion,
                        spectral: spec,
                        spawn: String::new(),
                        event: String::new(),
                        tier: String::new(),
                    });
                }
            }
        }
    }
    // Completionist tables identify extra layer-only entries and are used as a fallback source.
    if let Ok(r) = wb.worksheet_range("Completionist") {
        let mut world = "Monde inconnu".to_string();
        let mut groups = Vec::new();
        for row in r.rows() {
            let mut world_changed = false;
            for v in row {
                let h = text(v);
                if h.starts_with("World ") || h.starts_with("Subworld ") {
                    world_changed = true;
                    world = h
                        .split_once(',')
                        .map(|(_, w)| w.trim())
                        .unwrap_or(&h)
                        .to_string();
                }
            }
            if world_changed {
                groups.clear();
            }
            let mut c = 0;
            while c < row.len() {
                let h = cell(row, c);
                if h.ends_with("Layer") {
                    groups.push((c, h));
                }
                c += 1;
            }
            for (s, l) in groups.clone() {
                let name = cell(row, s);
                let Some(base) = row.get(s + 1).and_then(number) else {
                    continue;
                };
                if name.is_empty() || ["Rarity", "Status"].contains(&name.as_str()) {
                    continue;
                }
                if !out.ores.iter().any(|o| {
                    o.name.eq_ignore_ascii_case(&name)
                        && o.world == world
                        && o.layer == l
                        && o.rarity == base
                }) {
                    out.ores.push(Ore {
                        name,
                        world: world.clone(),
                        layer: l,
                        cave: String::new(),
                        rarity: base,
                        ionized: row.get(s + 3).and_then(number),
                        spectral: row.get(s + 4).and_then(number),
                        spawn: String::new(),
                        event: String::new(),
                        tier: String::new(),
                    });
                }
            }
        }
    }
    // Event sheet is arranged in six-column regional blocks. Preserve workbook wording exactly.
    if let Ok(r) = wb.worksheet_range("Events") {
        let headings: Vec<String> = r
            .rows()
            .next()
            .map(|row| row.iter().map(text).collect())
            .unwrap_or_default();
        for row in r.rows().skip(2) {
            let mut c = 0;
            while c + 7 < row.len() {
                let name = cell(row, c);
                let msg = cell(row, c + 1);
                if !name.is_empty()
                    && !msg.is_empty()
                    && !name.starts_with("World ")
                    && !name.contains("Events")
                {
                    let ev = Event {
                        name: name.clone(),
                        world: event_world(headings.get(c).map(String::as_str).unwrap_or("")),
                        message: msg,
                        rarity: cell(row, c + 4),
                        duration: cell(row, c + 5),
                        rate: cell(row, c + 6),
                        effects: cell(row, c + 7),
                    };
                    if !out.events.iter().any(|e| e.name == ev.name) {
                        out.events.push(ev);
                    }
                }
                c += 9;
            }
        }
    }
    // Seasonal/event minerals may not appear in the regular layer lists. Add only entries
    // whose base rarity is explicitly present in the workbook.
    for event in &out.events {
        if !out
            .ores
            .iter()
            .any(|o| o.name.eq_ignore_ascii_case(&event.name) && o.world == event.world)
        {
            if let Some(rarity) = base_rarity(&event.rarity) {
                out.ores.push(Ore {
                    name: event.name.clone(),
                    world: event.world.clone(),
                    layer: "Event".into(),
                    cave: String::new(),
                    rarity,
                    ionized: None,
                    spectral: None,
                    spawn: event.message.clone(),
                    event: event.name.clone(),
                    tier: String::new(),
                });
            }
        }
    }
    let mut merged: Vec<Ore> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for ore in std::mem::take(&mut out.ores) {
        let key = format!(
            "{}\0{}\0{}",
            ore.world.to_lowercase(),
            ore.name.to_lowercase(),
            ore.rarity.to_bits()
        );
        if let Some(index) = seen.get(&key).copied() {
            let old = &mut merged[index];
            if !old.layer.split(" · ").any(|layer| layer == ore.layer) {
                old.layer.push_str(" · ");
                old.layer.push_str(&ore.layer);
            }
            if old.ionized.is_none() {
                old.ionized = ore.ionized;
            }
            if old.spectral.is_none() {
                old.spectral = ore.spectral;
            }
        } else {
            seen.insert(key, merged.len());
            merged.push(ore);
        }
    }
    out.ores = merged;
    for e in &out.events {
        for o in &mut out.ores {
            if o.name.eq_ignore_ascii_case(&e.name) {
                o.spawn = e.message.clone();
                o.event = e.name.clone();
            }
        }
    }
    if out.ores.is_empty() {
        return Err("Aucun minerai lisible dans les feuilles Caves/Completionist".into());
    }
    out.ores.sort_by(|a, b| a.rarity.total_cmp(&b.rarity));
    Ok(out)
}
fn config_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("rex-reincarnated")
}
fn workbook_arg() -> Option<PathBuf> {
    std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .find(|p| p.extension().is_some_and(|e| e == "xlsx"))
}
fn newest_xlsx_in(dir: &Path) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("xlsx"))
        })
        .max_by_key(|p| {
            fs::metadata(p)
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH)
        })
}
fn discover_default_workbook() -> Option<PathBuf> {
    let mut dirs_to_check = vec![config_dir(), PathBuf::from("data")];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs_to_check.push(parent.join("data"));
            dirs_to_check.push(parent.join("../share/rex-reincarnated"));
        }
    }
    dirs_to_check.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data"));
    if let Some(dl) = dirs::download_dir() {
        dirs_to_check.push(dl);
    }
    dirs_to_check
        .into_iter()
        .find_map(|dir| newest_xlsx_in(&dir))
}
fn discover(save: &Save) -> Option<PathBuf> {
    if let Some(path) = workbook_arg().filter(|p| p.is_file()) {
        return Some(path);
    }
    let saved = PathBuf::from(&save.workbook);
    if !save.workbook.is_empty() && saved.is_file() {
        return Some(saved);
    }
    discover_default_workbook()
}
impl App {
    fn new(ctx: &egui::Context) -> Self {
        let dir = config_dir();
        let _ = fs::create_dir_all(&dir);
        let sp = dir.join("save.json");
        let cp = dir.join("data-cache.json");
        let mut save: Save = fs::read(&sp)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        if save.image_mode.is_empty() {
            save.image_mode = "classic".into();
        }
        for drop in &save.discord_drops {
            if !drop.timestamp.is_empty() {
                save.completed_at
                    .entry(drop.ore_key.clone())
                    .and_modify(|existing| {
                        if drop.timestamp < *existing {
                            *existing = drop.timestamp.clone();
                        }
                    })
                    .or_insert_with(|| drop.timestamp.clone());
            }
        }
        theme::set_app_theme(&save.app_theme);
        theme::set_images_enabled(save.image_mode != "none");
        theme::apply(ctx);
        if !save.app_font.is_empty() && save.app_font != "default" {
            theme::apply_font(ctx, &save.app_font);
        }
        let mut data = GameData::default();
        let mut pending_workbook: Option<PathBuf> = None;
        if let Some(p) = discover(&save) {
            if let Ok(m) = fs::metadata(&p) {
                let mt = m
                    .modified()
                    .ok()
                    .and_then(|x| x.duration_since(UNIX_EPOCH).ok())
                    .map(|x| x.as_secs())
                    .unwrap_or(0);
                let valid = save.workbook == p.display().to_string()
                    && save.modified == mt
                    && save.bytes == m.len();
                if valid {
                    data = fs::read(&cp)
                        .ok()
                        .and_then(|b| serde_json::from_slice(&b).ok())
                        .unwrap_or_default();
                    if data.ores.is_empty() || data.cache_version != DATA_CACHE_VERSION {
                        pending_workbook = Some(p);
                    }
                } else {
                    pending_workbook = Some(p);
                }
            }
        }
        let n = data.ores.len();
        let search = save.encyclopedia_search.clone();
        let world = if worlds(&data).contains(&save.encyclopedia_world) {
            save.encyclopedia_world.clone()
        } else {
            "All".into()
        };
        let tier = if save.encyclopedia_tier.is_empty()
            || tier_names(&data).contains(&save.encyclopedia_tier)
        {
            if save.encyclopedia_tier.is_empty() {
                "All".into()
            } else {
                save.encyclopedia_tier.clone()
            }
        } else {
            "All".into()
        };
        let only_events = save.encyclopedia_only_events;
        let sort = match save.encyclopedia_sort.as_str() {
            "Rarity ↑" | "Rareté ↑" => "Rarity ↑".into(),
            "A → Z" => "A → Z".into(),
            _ => "Rarity ↓".into(),
        };
        let (image_tx, image_rx) = mpsc::channel();
        let (decoded_tx, decoded_rx) = mpsc::channel();
        let (avatar_tx, avatar_rx) = mpsc::channel();
        let (picker_tx, picker_rx) = mpsc::channel();
        let (share_tx, share_rx) = mpsc::channel();
        let (workbook_tx, workbook_rx) = mpsc::channel();
        let (discord_tx, discord_rx) = mpsc::channel();
        let (cloud_tx, cloud_rx) = mpsc::channel();
        let (update_tx, update_rx) = mpsc::channel();
        let (admin_tx, admin_rx) = mpsc::channel();
        let (peer_avatar_tx, peer_avatar_rx) = mpsc::channel();
        let admin_bot_token = save.discord_bot_token.clone();
        let image_inflight = Arc::new(Mutex::new(HashSet::new()));
        let icon_jobs = Self::icon_jobs(&data, &save);
        let profile_name_input = if save.profile_name.is_empty() {
            "Explorer".to_owned()
        } else {
            save.profile_name.clone()
        };
        let profile_bio_input = save.profile_bio.clone();
        if !(0.22..=0.65).contains(&save.enc_split) {
            save.enc_split = 0.38;
        }
        let logo_texture = load_logo_texture(ctx);
        let profile_avatar_input = save.profile_avatar.clone();
        let mut a = Self {
            data,
            save,
            save_path: sp,
            page: Page::Home,
            selected: 0,
            search,
            world,
            tier,
            only_events,
            sort,
            higher_streak: 0,
            note: String::new(),
            left: 0,
            right: n.saturating_sub(1),
            revealed: false,
            minigame: MiniGame::Higher,
            memory_diff: MemoryDifficulty::Easy,
            memory_cards: Vec::new(),
            memory_flipped: Vec::new(),
            memory_hide_at: None,
            memory_moves: 0,
            memory_started: None,
            memory_finished_secs: None,
            guesser_ore: 0,
            guesser_log: 5.0,
            guesser_revealed: false,
            guesser_last_pts: 0,
            guesser_round: 1,
            guesser_score: 0,
            guesser_finished: false,
            wl_mode: v15::WlQuizMode::World,
            wl_ore: 0,
            wl_choices: Vec::new(),
            wl_picked: None,
            wl_streak: 0,
            zoom_mode: v15::ZoomQuizMode::Zoomed,
            zoom_ore: 0,
            zoom_choices: Vec::new(),
            zoom_picked: None,
            zoom_streak: 0,
            zoom_uv: [0.3, 0.3],
            confirm_records: false,
            erase_all_step: 0,
            logo_texture,
            image_tx,
            image_rx,
            decoded_tx,
            decoded_rx,
            image_inflight,
            image_name: String::new(),
            image_source: String::new(),
            image_custom_source: String::new(),
            image_frames: Vec::new(),
            image_texture: None,
            image_frame: 0,
            image_deadline: Instant::now(),
            image_status: String::new(),
            wiki_url_input: String::new(),
            custom_image_input: String::new(),
            wiki_url_error: String::new(),
            icons: icons::Icons::new(ctx, icon_jobs),
            hide_done: false,
            profile_editing: false,
            profile_name_input,
            profile_bio_input,
            profile_avatar_input,
            profile_avatar_error: String::new(),
            profile_avatar_loading: false,
            avatar_texture: None,
            avatar_loaded_source: String::new(),
            avatar_tx,
            avatar_rx,
            picker_tx,
            picker_rx,
            picker_open: false,
            badge_filter: 0,
            fav_ore_search: String::new(),
            share_card_open: false,
            share_card_rect: None,
            share_pending_action: None,
            share_feedback: String::new(),
            share_tx,
            share_rx,
            workbook_tx,
            workbook_rx,
            workbook_loading: false,
            discord_tx,
            discord_rx,
            discord_syncing: false,
            discord_status: String::new(),
            discord_error: false,
            discord_show_token: false,
            discord_next_sync: Instant::now(),
            drop_search: String::new(),
            tracker_tab: v15::TrackerTab::Feed,
            tracker_world: "All".into(),
            tracker_tier: "All".into(),
            tracker_variant: "All".into(),
            tracker_sort: "Newest".into(),
            analytics_weekly: false,
            friend_compare_open: false,
            friend_code_input: String::new(),
            friend_name: String::new(),
            friend_completed: HashSet::new(),
            friend_loaded: false,
            friend_status: String::new(),
            friend_tab: v15::CompareTab::OnlyMe,
            cloud_tx,
            cloud_rx,
            social_tab: social::SocialTab::Account,
            cloud_signup_mode: false,
            cloud_email_input: String::new(),
            cloud_password_input: String::new(),
            cloud_username_input: String::new(),
            cloud_busy: false,
            cloud_status: String::new(),
            cloud_error: false,
            cloud_friends: Vec::new(),
            cloud_add_friend_input: String::new(),
            cloud_chat_peer: None,
            cloud_messages: Vec::new(),
            cloud_chat_input: String::new(),
            cloud_group_drops: Vec::new(),
            cloud_group_friends_only: true,
            cloud_next_poll: Instant::now(),
            cloud_view_profile: None,
            cloud_emoji_open: false,
            cloud_emoji_tab: 0,
            cloud_reply_to: None,
            cloud_chat_jump_to: None,
            cloud_chat_highlight: None,
            cloud_unread_chat: false,
            cloud_last_seen_msg_id: String::new(),
            cloud_ore_picker_open: false,
            cloud_ore_search: String::new(),
            cloud_dirty_at: std::cell::Cell::new(None),
            cloud_applying_remote: std::cell::Cell::new(false),
            cloud_startup_sync: false,
            cloud_leaderboard: Vec::new(),
            cloud_lb_friends_only: false,
            cloud_lb_sort: social::LeaderboardSort::Completion,
            cloud_reactions: Vec::new(),
            cloud_next_presence: Instant::now(),
            cloud_last_activity: String::new(),
            bomb_mode: bomb::BombMode::Solo,
            bomb_cfg_secs: 12,
            bomb_cfg_lives: 2,
            bomb_cfg_dm_enabled: true,
            bomb_cfg_dm_secs: 90,
            bomb_solo_started: Instant::now(),
            bomb_solo_dm_active: false,
            bomb_mp_match_started: Instant::now(),
            bomb_cfg_public: true,
            bomb_public_rooms: Vec::new(),
            bomb_public_next_poll: Instant::now(),
            bomb_hints_enabled: true,
            bomb_last_recorded: String::new(),
            bomb_solo_active: false,
            bomb_solo_over: false,
            bomb_solo_lives: 2,
            bomb_solo_score: 0,
            bomb_solo_world: String::new(),
            bomb_solo_layer: String::new(),
            bomb_solo_used: Vec::new(),
            bomb_solo_turn_secs: 12.0,
            bomb_solo_deadline: Instant::now(),
            bomb_room: None,
            bomb_join_code: String::new(),
            bomb_input: String::new(),
            bomb_feedback: String::new(),
            bomb_focus_input: false,
            bomb_next_poll: Instant::now(),
            bomb_joining: false,
            bomb_poll_inflight: false,
            bomb_turn_rev: 0,
            bomb_turn_started: Instant::now(),
            bomb_timeout_sent_rev: 0,
            duel_quiz_kind: v22::DuelQuizKind::WorldLayer,
            duel_cfg_public: true,
            duel_public_rooms: Vec::new(),
            duel_public_next_poll: Instant::now(),
            duel_room: None,
            peer_avatars: HashMap::new(),
            peer_avatar_loading: HashSet::new(),
            peer_avatar_tx,
            peer_avatar_rx,
            cloud_profile_cache: HashMap::new(),
            duel_join_code: String::new(),
            duel_feedback: String::new(),
            duel_joining: false,
            duel_poll_inflight: false,
            duel_next_poll: Instant::now(),
            duel_started_local: Instant::now(),
            goal_kind_idx: 0,
            goal_world: String::new(),
            goal_layer: String::new(),
            goal_tier: String::new(),
            goal_target_input: "10".into(),
            flex_card_drop: None,
            backup_status: String::new(),
            update_tx,
            update_rx,
            update_busy: false,
            update_status: String::new(),
            update_error: false,
            update_available: None,
            admin_bot_token,
            admin_show_token: false,
            admin_har_path: String::new(),
            admin_roblox_user: String::new(),
            admin_before_date: String::new(),
            admin_preview: None,
            admin_running: false,
            admin_cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            admin_status: String::new(),
            admin_error: false,
            admin_progress: (0, 0),
            admin_last_label: String::new(),
            admin_tx,
            admin_rx,
        };
        if let Some(p) = pending_workbook {
            a.spawn_workbook_load(ctx, p);
        }
        if !a.save.profile_avatar.is_empty() && !a.save.profile_avatar.starts_with("ore:") {
            let src = a.save.profile_avatar.clone();
            a.load_avatar(ctx, &src);
        }
        a.start_memory_game();
        a.start_guesser_game();
        // Write initial local save without triggering a redundant cloud upload before startup download
        a.cloud_applying_remote.set(true);
        a.persist();
        a.cloud_applying_remote.set(false);
        if a.cloud_logged_in() {
            let sess = a.cloud_session();
            a.cloud_startup_sync = true;
            a.cloud_status = "Syncing from cloud…".into();
            cloud::spawn_download_save(sess.clone(), a.cloud_tx.clone(), ctx.clone());
            cloud::spawn_fetch_friends(sess, a.cloud_tx.clone(), ctx.clone());
        }
        a
    }
    fn spawn_workbook_load(&mut self, ctx: &egui::Context, p: PathBuf) {
        self.workbook_loading = true;
        self.note = "Loading workbook…".into();
        let tx = self.workbook_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let res = parse(&p);
            let _ = tx.send((p, res));
            ctx.request_repaint();
        });
    }
    fn poll_workbook(&mut self, ctx: &egui::Context) {
        while let Ok((p, res)) = self.workbook_rx.try_recv() {
            self.workbook_loading = false;
            match res {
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
                        let data_clone = self.data.clone();
                        let cache_path = config_dir().join("data-cache.json");
                        std::thread::spawn(move || {
                            if let Ok(bytes) = serde_json::to_vec(&data_clone) {
                                let _ = fs::write(cache_path, bytes);
                            }
                        });
                    }
                    self.selected = 0;
                    self.left = 0;
                    self.right = self.data.ores.len().saturating_sub(1);
                    self.icons = icons::Icons::new(ctx, Self::icon_jobs(&self.data, &self.save));
                    self.start_memory_game();
                    self.start_guesser_game();
                    self.persist();
                    self.note = format!(
                        "Loaded {} ({} ores).",
                        p.file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| p.display().to_string()),
                        self.data.ores.len()
                    );
                }
                Err(e) => self.note = e,
            }
        }
    }
    fn poll_share(&mut self) {
        while let Ok(msg) = self.share_rx.try_recv() {
            self.share_feedback = msg;
        }
    }
    fn start_guesser_game(&mut self) {
        self.guesser_round = 1;
        self.guesser_score = 0;
        self.guesser_finished = false;
        self.guesser_last_pts = 0;
        self.next_guesser_round();
    }
    fn next_guesser_round(&mut self) {
        let mut valid: Vec<usize> = self
            .data
            .ores
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                o.rarity >= 10_000_000.0
                    && o.rarity <= 50_000_000_000.0
                    && self.icons.has_image(&o.name)
            })
            .map(|(i, _)| i)
            .collect();
        if valid.is_empty() {
            // Fallback while icons are still finishing initial load
            valid = self
                .data
                .ores
                .iter()
                .enumerate()
                .filter(|(_, o)| o.rarity >= 10_000_000.0 && o.rarity <= 50_000_000_000.0)
                .map(|(i, _)| i)
                .collect();
        }
        if valid.is_empty() {
            self.guesser_ore = 0;
            self.guesser_revealed = false;
            return;
        }
        let mut rng = rand::thread_rng();
        let idx = valid[rng.gen_range(0..valid.len())];
        self.guesser_ore = idx;
        self.guesser_log = 8.5;
        self.guesser_revealed = false;
        self.guesser_last_pts = 0;
    }
    fn erase_all_data(&mut self, ctx: &egui::Context) {
        let keep_wb = self.save.workbook.clone();
        let keep_mod = self.save.modified;
        let keep_bytes = self.save.bytes;
        self.save = Save {
            workbook: keep_wb,
            modified: keep_mod,
            bytes: keep_bytes,
            image_mode: "classic".into(),
            show_profile_rarest_periods: true,
            enc_split: 0.38,
            ..Default::default()
        };
        self.higher_streak = 0;
        self.note.clear();
        self.search.clear();
        self.world = "All".into();
        self.tier = "All".into();
        self.only_events = false;
        self.sort = "Rarity ↓".into();
        self.hide_done = false;
        self.profile_editing = false;
        self.profile_name_input = "Explorer".into();
        self.profile_avatar_input.clear();
        self.profile_avatar_error.clear();
        self.avatar_texture = None;
        self.avatar_loaded_source.clear();
        self.discord_status.clear();
        self.discord_error = false;
        self.drop_search.clear();
        self.backup_status = "All user data has been erased.".into();
        self.erase_all_step = 0;
        self.confirm_records = false;
        theme::set_app_theme(&self.save.app_theme);
        theme::set_images_enabled(true);
        theme::apply(ctx);
        theme::apply_font(ctx, "default");
        self.start_memory_game();
        self.start_guesser_game();
        self.persist();
    }
    fn start_memory_game(&mut self) {
        let (cols, rows) = self.memory_diff.grid();
        let pairs = (cols * rows) / 2;
        let mut unique_indices: Vec<usize> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for (i, o) in self.data.ores.iter().enumerate() {
            if self.icons.has_image(&o.name) && seen.insert(o.name.to_lowercase()) {
                unique_indices.push(i);
            }
        }
        if unique_indices.len() < pairs {
            for (i, o) in self.data.ores.iter().enumerate() {
                if seen.insert(o.name.to_lowercase()) {
                    unique_indices.push(i);
                }
            }
        }
        let mut rng = rand::thread_rng();
        // Fisher-Yates shuffle
        for i in (1..unique_indices.len()).rev() {
            let j = rng.gen_range(0..=i);
            unique_indices.swap(i, j);
        }
        let mut deck: Vec<MemoryCard> = Vec::with_capacity(pairs * 2);
        for &ore_idx in unique_indices.iter().take(pairs) {
            deck.push(MemoryCard {
                ore_idx,
                matched: false,
            });
            deck.push(MemoryCard {
                ore_idx,
                matched: false,
            });
        }
        for i in (1..deck.len()).rev() {
            let j = rng.gen_range(0..=i);
            deck.swap(i, j);
        }
        self.memory_cards = deck;
        self.memory_flipped.clear();
        self.memory_hide_at = None;
        self.memory_moves = 0;
        self.memory_started = None;
        self.memory_finished_secs = None;
    }
    fn rarest_drop_periods(
        &self,
    ) -> (
        Option<&discord::DiscordDrop>,
        Option<&discord::DiscordDrop>,
        Option<&discord::DiscordDrop>,
        Option<&discord::DiscordDrop>,
    ) {
        let now_days = std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| (d.as_secs() / 86_400) as i64)
            .unwrap_or(0);
        let (now_y, now_m, now_d) = civil_from_days(now_days);

        let mut today: Option<&discord::DiscordDrop> = None;
        let mut week: Option<&discord::DiscordDrop> = None;
        let mut month: Option<&discord::DiscordDrop> = None;
        let mut year: Option<&discord::DiscordDrop> = None;

        fn update_max<'a>(
            slot: &mut Option<&'a discord::DiscordDrop>,
            cand: &'a discord::DiscordDrop,
        ) {
            if slot
                .as_ref()
                .map_or(true, |cur| cand.rarity_value > cur.rarity_value)
            {
                *slot = Some(cand);
            }
        }

        for drop in &self.save.discord_drops {
            let Some((y, m, d)) = parse_iso_ymd(&drop.timestamp) else {
                continue;
            };
            let drop_days = days_from_civil(y, m, d);
            let age_days = now_days - drop_days;
            if y == now_y && m == now_m && d == now_d {
                update_max(&mut today, drop);
            }
            if (0..=6).contains(&age_days) {
                update_max(&mut week, drop);
            }
            if y == now_y && m == now_m {
                update_max(&mut month, drop);
            }
            if y == now_y {
                update_max(&mut year, drop);
            }
        }
        (today, week, month, year)
    }
    fn check_for_updates(&mut self, ctx: &egui::Context) {
        if self.update_busy {
            return;
        }
        self.update_busy = true;
        self.update_error = false;
        self.update_status = "Checking GitHub for updates…".into();
        updater::spawn_check(self.update_tx.clone(), ctx.clone());
    }
    fn install_update(&mut self, ctx: &egui::Context) {
        if self.update_busy {
            return;
        }
        let Some(info) = self.update_available.clone() else {
            return;
        };
        self.update_busy = true;
        self.update_error = false;
        updater::spawn_install(info, self.update_tx.clone(), ctx.clone());
    }
    fn poll_updater(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.update_rx.try_recv() {
            match ev {
                updater::UpdateEvent::UpToDate { latest_tag } => {
                    self.update_busy = false;
                    self.update_error = false;
                    self.update_available = None;
                    self.update_status = format!("Already up to date ({latest_tag}).");
                }
                updater::UpdateEvent::Available(info) => {
                    self.update_busy = false;
                    self.update_error = false;
                    self.update_status = format!("New version available: {}", info.tag);
                    self.update_available = Some(info);
                }
                updater::UpdateEvent::Downloading(msg) => {
                    self.update_status = msg;
                }
                updater::UpdateEvent::ReadyToRestart(msg) => {
                    self.update_busy = false;
                    self.update_error = false;
                    self.update_status = msg;
                    self.persist();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                updater::UpdateEvent::Error(err) => {
                    self.update_busy = false;
                    self.update_error = true;
                    self.update_status = err;
                }
            }
        }
    }
    fn persist(&self) {
        if let Ok(b) = serde_json::to_vec_pretty(&self.save) {
            let _ = fs::write(&self.save_path, b);
        }
        if !self.cloud_applying_remote.get() && self.cloud_logged_in() {
            self.cloud_dirty_at
                .set(Some(Instant::now() + Duration::from_secs(3)));
        }
    }
    fn rarest_discord_drop(&self) -> Option<&discord::DiscordDrop> {
        self.save
            .discord_drops
            .iter()
            .max_by(|a, b| a.rarity_value.total_cmp(&b.rarity_value))
    }
    fn count_globals(&self) -> usize {
        let ore_tiers: HashMap<String, &str> = self
            .data
            .ores
            .iter()
            .map(|o| (completion_key(&o.world, &o.name), displayed_tier(o)))
            .collect();
        self.save
            .discord_drops
            .iter()
            .filter(|d| {
                let tier = ore_tiers.get(&d.ore_key).copied().unwrap_or("");
                is_global_drop(tier, d.variant)
            })
            .count()
    }
    fn discord_configured(&self) -> bool {
        !self.save.discord_bot_token.trim().is_empty()
            && !self.save.discord_channel_id.trim().is_empty()
    }
    fn discord_old_channel_configured(&self) -> bool {
        !self.save.discord_bot_token.trim().is_empty()
            && !self.save.discord_old_channel_id.trim().is_empty()
    }
    fn start_discord_sync(&mut self, ctx: &egui::Context, mode: discord::SyncMode) {
        let ready = match mode {
            discord::SyncMode::OldTracksOnly => self.discord_old_channel_configured(),
            _ => self.discord_configured(),
        };
        if self.discord_syncing || !ready {
            return;
        }
        self.discord_syncing = true;
        self.discord_error = false;
        self.discord_status = match mode {
            discord::SyncMode::Incremental => "Syncing Discord…".into(),
            discord::SyncMode::FullHistory => "Syncing Discord history…".into(),
            discord::SyncMode::OldTracksOnly => "Syncing Old Tracks channel…".into(),
        };
        let cfg = discord::DiscordConfig {
            token: self.save.discord_bot_token.clone(),
            channel_id: self.save.discord_channel_id.clone(),
            old_channel_id: self.save.discord_old_channel_id.clone(),
            player_name: self.save.discord_player_name.clone(),
            last_message_id: self.save.discord_last_message_id.clone(),
        };
        discord::spawn_sync(
            cfg,
            self.data.ores.clone(),
            mode,
            self.discord_tx.clone(),
            ctx.clone(),
        );
    }
    fn poll_discord(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.discord_rx.try_recv() {
            match event {
                discord::DiscordEvent::Progress { scanned, matched } => {
                    self.discord_status =
                        format!("Syncing… {scanned} messages scanned, {matched} blocks matched");
                }
                discord::DiscordEvent::Finished {
                    mode,
                    scanned,
                    keys,
                    ionized_keys,
                    spectral_keys,
                    drops,
                    newest_message_id,
                } => {
                    self.discord_syncing = false;
                    self.discord_error = false;
                    let sync_secs = if self.save.discord_sync_interval_secs == 0 {
                        20
                    } else {
                        self.save.discord_sync_interval_secs.clamp(5, 300)
                    };
                    self.discord_next_sync = Instant::now() + Duration::from_secs(sync_secs);
                    let mut added = 0usize;
                    let mut new_labels: Vec<String> = Vec::new();
                    for key in keys {
                        if self.save.completed.insert(key.clone()) {
                            added += 1;
                            if let Some((_, name)) = key.split_once("::") {
                                new_labels.push(name.to_owned());
                            }
                        }
                    }
                    let mut added_variants = 0usize;
                    for key in ionized_keys {
                        if self.save.completed_ionized.insert(key.clone()) {
                            added_variants += 1;
                            if let Some((_, name)) = key.split_once("::") {
                                new_labels.push(format!("⚡ Ionized {name}"));
                            }
                        }
                    }
                    for key in spectral_keys {
                        if self.save.completed_spectral.insert(key.clone()) {
                            added_variants += 1;
                            if let Some((_, name)) = key.split_once("::") {
                                new_labels.push(format!("🌌 Spectral {name}"));
                            }
                        }
                    }
                    let mut existing_ids: HashSet<String> = self
                        .save
                        .discord_drops
                        .iter()
                        .map(|d| d.message_id.clone())
                        .collect();
                    let mut existing_sigs: HashSet<(String, u8, String)> = self
                        .save
                        .discord_drops
                        .iter()
                        .filter(|d| d.timestamp.len() >= 16)
                        .map(|d| {
                            (
                                d.ore_key.clone(),
                                d.variant as u8,
                                d.timestamp[..16].to_owned(),
                            )
                        })
                        .collect();
                    let mut added_drops = 0usize;
                    let mut updated_drops = 0usize;
                    let mut new_globals: Vec<String> = Vec::new();
                    let mut new_wishlist: Vec<String> = Vec::new();
                    let ore_tiers: HashMap<String, String> = self
                        .data
                        .ores
                        .iter()
                        .map(|o| (completion_key(&o.world, &o.name), displayed_tier(o).to_owned()))
                        .collect();
                    for drop in drops {
                        if let Some(bm) = drop.blocks_mined {
                            if bm > self.save.max_blocks_mined {
                                self.save.max_blocks_mined = bm;
                            }
                        }
                        if !drop.timestamp.is_empty() {
                            self.save
                                .completed_at
                                .entry(drop.ore_key.clone())
                                .and_modify(|existing| {
                                    if drop.timestamp < *existing {
                                        *existing = drop.timestamp.clone();
                                    }
                                })
                                .or_insert_with(|| drop.timestamp.clone());
                        }
                        let sig = (drop.timestamp.len() >= 16).then(|| {
                            (
                                drop.ore_key.clone(),
                                drop.variant as u8,
                                drop.timestamp[..16].to_owned(),
                            )
                        });
                        let is_dup_sig = sig.as_ref().is_some_and(|s| existing_sigs.contains(s));
                        if !existing_ids.contains(&drop.message_id) && !is_dup_sig {
                            let tier = ore_tiers
                                .get(&drop.ore_key)
                                .map(String::as_str)
                                .unwrap_or("");
                            if is_global_drop(tier, drop.variant) {
                                new_globals.push(format!(
                                    "{} ({})",
                                    drop.display_name(),
                                    drop.rarity_text
                                ));
                            }
                            if self.save.wishlist.contains(&drop.ore_key) {
                                new_wishlist.push(format!(
                                    "{} ({})",
                                    drop.display_name(),
                                    drop.rarity_text
                                ));
                            }
                            existing_ids.insert(drop.message_id.clone());
                            if let Some(s) = sig {
                                existing_sigs.insert(s);
                            }
                            self.save.discord_drops.push(drop);
                            added_drops += 1;
                        } else if !drop.cave.is_empty() {
                            // Backfill cave type onto already-saved drops when re-syncing history
                            if let Some(existing) = self.save.discord_drops.iter_mut().find(|d| {
                                d.message_id == drop.message_id
                                    || (d.timestamp.len() >= 16
                                        && sig.as_ref().is_some_and(|s| {
                                            d.ore_key == s.0
                                                && d.variant as u8 == s.1
                                                && d.timestamp[..16] == s.2
                                        }))
                            }) {
                                if existing.cave.is_empty() {
                                    existing.cave = drop.cave.clone();
                                    updated_drops += 1;
                                }
                            }
                        }
                    }
                    if added_drops > 0 {
                        self.save.discord_drops.sort_by(|a, b| {
                            b.timestamp
                                .cmp(&a.timestamp)
                                .then_with(|| discord::snowflake_cmp(&b.message_id, &a.message_id))
                        });
                        self.save.discord_drops.truncate(5000);
                    }
                    let mut changed =
                        added > 0 || added_variants > 0 || added_drops > 0 || updated_drops > 0;
                    if let Some(newest) = newest_message_id {
                        if self.save.discord_last_message_id != newest {
                            self.save.discord_last_message_id = newest;
                            changed = true;
                        }
                    }
                    if changed {
                        self.persist();
                    }
                    if (added_drops > 0 || updated_drops > 0) && self.cloud_logged_in() {
                        self.trigger_share_group_drops(ctx);
                    }
                    if mode == discord::SyncMode::Incremental {
                        if !new_globals.is_empty() {
                            if self.save.discord_notifications {
                                discord::send_desktop_notification(
                                    "🌍 NEW REX GLOBAL!",
                                    &new_globals.join(", "),
                                );
                            }
                            if self.save.sound_alerts {
                                discord::play_alert_sound(&self.save.custom_sound_path, true);
                            }
                        } else if !new_wishlist.is_empty() {
                            if self.save.discord_notifications {
                                discord::send_desktop_notification(
                                    "★ WISHLIST TARGET FOUND!",
                                    &new_wishlist.join(", "),
                                );
                            }
                            if self.save.sound_alerts {
                                discord::play_alert_sound(&self.save.custom_sound_path, false);
                            }
                        } else if self.save.discord_notifications && !new_labels.is_empty() {
                            let preview: String = new_labels
                                .iter()
                                .take(4)
                                .cloned()
                                .collect::<Vec<_>>()
                                .join(", ");
                            let body = if new_labels.len() > 4 {
                                format!("{preview} (+{} more)", new_labels.len() - 4)
                            } else {
                                preview
                            };
                            discord::send_desktop_notification("New block unlocked!", &body);
                        }
                    }
                    self.discord_status = match (mode, added, added_variants) {
                        (discord::SyncMode::FullHistory, 0, 0) => {
                            format!("History synced · +{added_drops} drops ({scanned} scanned)")
                        }
                        (discord::SyncMode::FullHistory, n, v) => {
                            format!("History synced · +{n} blocks, +{v} variants, +{added_drops} drops ({scanned} scanned)")
                        }
                        (discord::SyncMode::OldTracksOnly, n, v) => {
                            format!("Old Tracks synced · +{n} blocks, +{v} variants, +{added_drops} drops ({scanned} scanned)")
                        }
                        (discord::SyncMode::Incremental, 0, 0) => {
                            if scanned == 0 {
                                "Synced · no new messages".into()
                            } else {
                                format!("Synced · {scanned} new messages, already up to date")
                            }
                        }
                        (discord::SyncMode::Incremental, n, v) => {
                            format!("Synced · +{n} blocks, +{v} variants ({scanned} new)")
                        }
                    };
                }
                discord::DiscordEvent::Error(err) => {
                    self.discord_syncing = false;
                    self.discord_error = true;
                    self.discord_next_sync = Instant::now() + Duration::from_secs(30);
                    self.discord_status = err;
                }
            }
        }
        if self.save.discord_auto_sync && self.discord_configured() && !self.discord_syncing {
            let now = Instant::now();
            if now >= self.discord_next_sync {
                self.start_discord_sync(ctx, discord::SyncMode::Incremental);
            } else {
                ctx.request_repaint_after(self.discord_next_sync - now);
            }
        }
    }
    fn rarity(n: f64) -> String {
        let digits = format!("{n:.0}");
        let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
        for (i, ch) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                grouped.push(' ');
            }
            grouped.push(ch);
        }
        format!("1/{grouped}")
    }
    fn higher(&mut self, right: bool) {
        let ok = (self.data.ores[self.right].rarity > self.data.ores[self.left].rarity) == right;
        if ok {
            self.higher_streak += 1;
            let r = self.save.records.entry("higher".into()).or_default();
            *r = (*r).max(self.higher_streak);
            self.left = self.right;
            self.right = rand::thread_rng().gen_range(0..self.data.ores.len().max(1));
            self.note = "Correct!".into()
        } else {
            self.higher_streak = 0;
            self.note = "Wrong!".into()
        }
        self.revealed = true;
        self.persist()
    }
    fn next_higher_round(&mut self) {
        let mut pool: Vec<usize> = self
            .data
            .ores
            .iter()
            .enumerate()
            .filter(|(_, o)| self.icons.has_image(&o.name))
            .map(|(i, _)| i)
            .collect();
        if pool.len() < 2 {
            pool = (0..self.data.ores.len()).collect();
        }
        if pool.len() < 2 {
            self.revealed = false;
            return;
        }
        let mut rng = rand::thread_rng();
        let right_has_img = self
            .data
            .ores
            .get(self.right)
            .is_some_and(|o| self.icons.has_image(&o.name));
        self.left = if right_has_img {
            self.right
        } else {
            pool[rng.gen_range(0..pool.len())]
        };
        let mut cand = pool[rng.gen_range(0..pool.len())];
        for _ in 0..8 {
            if cand != self.left {
                break;
            }
            cand = pool[rng.gen_range(0..pool.len())];
        }
        self.right = cand;
        self.revealed = false;
    }
    fn load_avatar(&mut self, ctx: &egui::Context, source: &str) {
        let source = source.trim().to_owned();
        self.profile_avatar_error.clear();
        if source.is_empty() || source.starts_with("ore:") {
            self.avatar_texture = None;
            self.avatar_loaded_source = source;
            self.profile_avatar_loading = false;
            return;
        }
        self.avatar_loaded_source = source.clone();
        self.profile_avatar_loading = true;
        let tx = self.avatar_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let res = if source.starts_with("http://") || source.starts_with("https://") {
                let cache_dir = dirs::cache_dir()
                    .unwrap_or_else(std::env::temp_dir)
                    .join("rex-reincarnated")
                    .join("avatars");
                let _ = fs::create_dir_all(&cache_dir);
                let mut h: u64 = 0xcbf29ce484222325;
                for b in source.bytes() {
                    h ^= b as u64;
                    h = h.wrapping_mul(0x100000001b3);
                }
                let cache_path = cache_dir.join(format!("{h:016x}.img"));
                if let Ok(bytes) = fs::read(&cache_path) {
                    badges::circular_avatar_image(&bytes)
                } else {
                    curl_bytes(&source).and_then(|bytes| {
                        let img = badges::circular_avatar_image(&bytes)?;
                        let _ = fs::write(&cache_path, &bytes);
                        Ok(img)
                    })
                }
            } else {
                let path = if let Some(rest) = source.strip_prefix("~/") {
                    dirs::home_dir()
                        .unwrap_or_else(|| PathBuf::from("."))
                        .join(rest)
                } else {
                    PathBuf::from(&source)
                };
                fs::read(&path)
                    .map_err(|e| format!("File not found: {e}"))
                    .and_then(|bytes| badges::circular_avatar_image(&bytes))
            };
            let _ = tx.send((source, res));
            ctx.request_repaint();
        });
    }
    fn poll_peer_avatars(&mut self, ctx: &egui::Context) {
        while let Ok((url, result)) = self.peer_avatar_rx.try_recv() {
            self.peer_avatar_loading.remove(&url);
            if let Ok(img) = result {
                let tex = ctx.load_texture(
                    format!("peer-av-{url}"),
                    img,
                    egui::TextureOptions::LINEAR,
                );
                self.peer_avatars.insert(url, tex);
            }
        }
    }
    fn resolve_profile_avatar(
        &mut self,
        ctx: &egui::Context,
        avatar_src: &str,
    ) -> Option<egui::TextureHandle> {
        let trimmed = avatar_src.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Some(ore_name) = trimmed.strip_prefix("ore:") {
            return self.icons.get(ore_name).cloned();
        }
        if let Some(tex) = self.peer_avatars.get(trimmed) {
            return Some(tex.clone());
        }
        if self.peer_avatar_loading.contains(trimmed) {
            return None;
        }
        let src = trimmed.to_owned();
        if src.starts_with("data:image/") {
            self.peer_avatar_loading.insert(src.clone());
            let tx = self.peer_avatar_tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let res = badges::decode_data_uri(&src)
                    .ok_or_else(|| "Invalid data URI".to_owned())
                    .and_then(|bytes| badges::circular_avatar_image(&bytes));
                let _ = tx.send((src, res));
                ctx.request_repaint();
            });
        } else if src.starts_with("http://") || src.starts_with("https://") {
            self.peer_avatar_loading.insert(src.clone());
            let tx = self.peer_avatar_tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let res = curl_bytes_with_referer(&src, "")
                    .and_then(|bytes| badges::circular_avatar_image(&bytes));
                let _ = tx.send((src, res));
                ctx.request_repaint();
            });
        } else {
            // Local file path fallback (e.g. own avatar before cloud data-URI sync)
            let p = PathBuf::from(&src);
            if p.is_file() {
                self.peer_avatar_loading.insert(src.clone());
                let tx = self.peer_avatar_tx.clone();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let res = fs::read(&p)
                        .map_err(|e| e.to_string())
                        .and_then(|bytes| badges::circular_avatar_image(&bytes));
                    let _ = tx.send((src, res));
                    ctx.request_repaint();
                });
            }
        }
        None
    }
    fn poll_avatar(&mut self, ctx: &egui::Context) {
        while let Ok((source, res)) = self.avatar_rx.try_recv() {
            if source != self.avatar_loaded_source {
                continue;
            }
            self.profile_avatar_loading = false;
            match res {
                Ok(img) => {
                    self.avatar_texture = Some(ctx.load_texture(
                        "profile-avatar",
                        img,
                        egui::TextureOptions::LINEAR,
                    ));
                    self.profile_avatar_error.clear();
                }
                Err(e) => {
                    self.avatar_texture = None;
                    self.profile_avatar_error = e;
                }
            }
        }
        while let Ok((kind, picked)) = self.picker_rx.try_recv() {
            self.picker_open = false;
            if let Some(path) = picked {
                match kind {
                    PickerKind::Avatar => {
                        self.profile_avatar_input = path.clone();
                        self.save.profile_avatar = path.clone();
                        self.persist();
                        self.load_avatar(ctx, &path);
                    }
                    PickerKind::Workbook => {
                        self.load_workbook_from(ctx, PathBuf::from(path));
                    }
                    PickerKind::ExportSave => {
                        self.export_save_to(Path::new(&path));
                    }
                    PickerKind::ImportSave => {
                        self.import_save_from(ctx, Path::new(&path));
                    }
                    PickerKind::Font => {
                        self.save.app_font = path;
                        theme::apply_font(ctx, &self.save.app_font);
                        self.persist();
                    }
                    PickerKind::CompareFriend => {
                        self.load_friend_from_file(Path::new(&path));
                    }
                    PickerKind::AdminHar => {
                        self.admin_har_path = path;
                        self.refresh_admin_har_preview();
                    }
                }
            }
        }
    }
    fn export_save_to(&mut self, path: &Path) {
        match serde_json::to_vec_pretty(&self.save) {
            Ok(bytes) => match fs::write(path, bytes) {
                Ok(()) => {
                    self.backup_status = format!("Save exported to {}", path.display());
                }
                Err(e) => {
                    self.backup_status = format!("Export failed: {e}");
                }
            },
            Err(e) => {
                self.backup_status = format!("Export serialization failed: {e}");
            }
        }
    }
    fn import_save_from(&mut self, ctx: &egui::Context, path: &Path) {
        match fs::read(path) {
            Ok(bytes) => match serde_json::from_slice::<Save>(&bytes) {
                Ok(loaded) => {
                    self.save = loaded;
                    theme::set_app_theme(&self.save.app_theme);
                    theme::set_images_enabled(self.save.image_mode != "none");
                    theme::apply(ctx);
                    theme::apply_font(ctx, &self.save.app_font);
                    self.profile_name_input = if self.save.profile_name.is_empty() {
                        "Explorer".to_owned()
                    } else {
                        self.save.profile_name.clone()
                    };
                    self.profile_avatar_input = self.save.profile_avatar.clone();
                    if !self.save.profile_avatar.is_empty()
                        && !self.save.profile_avatar.starts_with("ore:")
                    {
                        let src = self.save.profile_avatar.clone();
                        self.load_avatar(ctx, &src);
                    } else {
                        self.avatar_texture = None;
                    }
                    self.persist();
                    self.backup_status = format!(
                        "Save imported ({} blocks, {} drops).",
                        self.save.completed.len(),
                        self.save.discord_drops.len()
                    );
                }
                Err(e) => {
                    self.backup_status = format!("Invalid save file: {e}");
                }
            },
            Err(e) => {
                self.backup_status = format!("Could not read file: {e}");
            }
        }
    }
    fn open_avatar_picker(&mut self, ctx: &egui::Context) {
        self.open_file_picker(
            ctx,
            PickerKind::Avatar,
            "Choose a profile picture",
            "Images | *.png *.jpg *.jpeg *.webp *.gif",
            "*.png *.jpg *.jpeg *.webp *.gif|Images",
            false,
            None,
        );
    }
    fn open_workbook_picker(&mut self, ctx: &egui::Context) {
        self.open_file_picker(
            ctx,
            PickerKind::Workbook,
            "Choose an Excel workbook (.xlsx)",
            "Excel Workbooks | *.xlsx",
            "*.xlsx|Excel Workbooks",
            false,
            None,
        );
    }
    fn open_export_save_picker(&mut self, ctx: &egui::Context) {
        self.open_file_picker(
            ctx,
            PickerKind::ExportSave,
            "Export REx Companion save",
            "JSON Files | *.json",
            "*.json|JSON Files",
            true,
            Some("rex-companion-save.json"),
        );
    }
    fn open_import_save_picker(&mut self, ctx: &egui::Context) {
        self.open_file_picker(
            ctx,
            PickerKind::ImportSave,
            "Import REx Companion save",
            "JSON Files | *.json",
            "*.json|JSON Files",
            false,
            None,
        );
    }
    fn open_font_picker(&mut self, ctx: &egui::Context) {
        self.open_file_picker(
            ctx,
            PickerKind::Font,
            "Choose a font file (.ttf / .otf)",
            "Font Files | *.ttf *.otf",
            "*.ttf *.otf|Font Files",
            false,
            None,
        );
    }
    fn open_compare_friend_picker(&mut self, ctx: &egui::Context) {
        self.open_file_picker(
            ctx,
            PickerKind::CompareFriend,
            "Choose a friend's REx Companion save (.json)",
            "JSON Files | *.json",
            "*.json|JSON Files",
            false,
            None,
        );
    }
    fn is_admin(&self) -> bool {
        self.save
            .cloud_username
            .trim()
            .trim_start_matches('@')
            .eq_ignore_ascii_case("gregvreg")
    }
    fn open_admin_har_picker(&mut self, ctx: &egui::Context) {
        self.open_file_picker(
            ctx,
            PickerKind::AdminHar,
            "Choose a Discord search .har file",
            "HAR / All Files | *.har *.json *",
            "*.har *.json *|HAR Files",
            false,
            None,
        );
    }
    fn refresh_admin_har_preview(&mut self) {
        let path = self.admin_har_path.trim().to_owned();
        if path.is_empty() {
            self.admin_preview = None;
            return;
        }
        match discord::preview_har_file(&path, &self.admin_roblox_user, &self.admin_before_date) {
            Ok(prev) => {
                self.admin_error = false;
                self.admin_status = format!(
                    "Ready: {} matching track(s) out of {} in .har ({} -> {}).",
                    prev.matched, prev.total_in_har, prev.oldest_date, prev.newest_date
                );
                self.admin_preview = Some(prev);
            }
            Err(err) => {
                self.admin_preview = None;
                self.admin_error = true;
                self.admin_status = err;
            }
        }
    }
    fn poll_admin_har(&mut self) {
        while let Ok(ev) = self.admin_rx.try_recv() {
            match ev {
                discord::HarImportEvent::Status(msg) => {
                    self.admin_error = false;
                    self.admin_status = msg;
                }
                discord::HarImportEvent::Progress {
                    sent,
                    total,
                    skipped,
                    last_label,
                } => {
                    self.admin_error = false;
                    self.admin_progress = (sent, total);
                    self.admin_last_label = last_label;
                    self.admin_status = format!(
                        "Posting tracks: {sent}/{total} sent ({skipped} duplicate(s) skipped)…"
                    );
                }
                discord::HarImportEvent::Finished {
                    sent,
                    skipped,
                    cancelled,
                } => {
                    self.admin_running = false;
                    self.admin_error = false;
                    self.admin_status = if cancelled {
                        format!("Stopped: {sent} track(s) posted, {skipped} skipped.")
                    } else {
                        format!("Done! {sent} track(s) posted to #old-tracks ({skipped} duplicate(s) skipped).")
                    };
                }
                discord::HarImportEvent::Error(err) => {
                    self.admin_running = false;
                    self.admin_error = true;
                    self.admin_status = err;
                }
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn open_file_picker(
        &mut self,
        ctx: &egui::Context,
        kind: PickerKind,
        title: &'static str,
        zenity_filter: &'static str,
        kdialog_filter: &'static str,
        save_dialog: bool,
        default_name: Option<&'static str>,
    ) {
        if self.picker_open {
            return;
        }
        self.picker_open = true;
        let tx = self.picker_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            #[cfg(windows)]
            let picked: Option<String> = {
                let _ = kdialog_filter;
                let mut dialog = rfd::FileDialog::new().set_title(title);
                if let Some((label, exts_part)) = zenity_filter.split_once('|') {
                    let allow_all = exts_part.split_whitespace().any(|p| p == "*");
                    let exts: Vec<&str> = exts_part
                        .split_whitespace()
                        .filter_map(|p| p.strip_prefix("*."))
                        .collect();
                    if allow_all {
                        dialog = dialog.add_filter("All Files", &["*"]);
                    }
                    if !exts.is_empty() {
                        dialog = dialog.add_filter(label.trim(), &exts);
                    }
                }
                if let Some(name) = default_name {
                    dialog = dialog.set_file_name(name);
                }
                let path = if save_dialog {
                    dialog.save_file()
                } else {
                    dialog.pick_file()
                };
                path.map(|p| p.display().to_string())
            };

            #[cfg(not(windows))]
            let picked: Option<String> = {
                let title_arg = format!("--title={title}");
                let filter_arg = format!("--file-filter={zenity_filter}");
                let mut zenity_args = vec![
                    "--file-selection".to_owned(),
                    title_arg,
                    filter_arg,
                ];
                if save_dialog {
                    zenity_args.push("--save".to_owned());
                    zenity_args.push("--confirm-overwrite".to_owned());
                    if let Some(name) = default_name {
                        zenity_args.push(format!("--filename={name}"));
                    }
                }
                let zenity = std::process::Command::new("zenity")
                    .args(&zenity_args)
                    .output();
                match zenity {
                    Ok(out) if out.status.success() => {
                        let s = String::from_utf8_lossy(&out.stdout).trim().to_owned();
                        (!s.is_empty()).then_some(s)
                    }
                    Err(_) => {
                        let home = dirs::home_dir()
                            .unwrap_or_else(|| PathBuf::from("."))
                            .display()
                            .to_string();
                        let kdialog_mode = if save_dialog {
                            "--getsavefilename"
                        } else {
                            "--getopenfilename"
                        };
                        let start = if let Some(name) = default_name {
                            format!("{home}/{name}")
                        } else {
                            home
                        };
                        std::process::Command::new("kdialog")
                            .args([kdialog_mode, &start, kdialog_filter])
                            .output()
                            .ok()
                            .filter(|o| o.status.success())
                            .and_then(|o| {
                                let s = String::from_utf8_lossy(&o.stdout).trim().to_owned();
                                (!s.is_empty()).then_some(s)
                            })
                    }
                    _ => None,
                }
            };
            let _ = tx.send((kind, picked));
            ctx.request_repaint();
        });
    }
}

fn format_u64_grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_workbook(ctx);
        self.poll_share();
        self.poll_avatar(ctx);
        self.poll_peer_avatars(ctx);
        self.poll_discord(ctx);
        self.poll_admin_har();
        self.poll_cloud(ctx);
        self.poll_updater(ctx);
        if let Some(action) = self.share_pending_action {
            let screenshot = ctx.input(|i| {
                i.raw.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(Arc::clone(image)),
                    _ => None,
                })
            });
            if let Some(img) = screenshot {
                self.share_pending_action = None;
                let cropped = if let Some(rect) = self.share_card_rect {
                    img.region(&rect, Some(ctx.pixels_per_point()))
                } else {
                    (*img).clone()
                };
                let w = cropped.width();
                let h = cropped.height();
                let raw = cropped.as_raw().to_vec();
                let tx = self.share_tx.clone();
                let ctx_c = ctx.clone();
                let profile_name = self.save.profile_name.clone();
                self.share_feedback = "Exporting…".into();
                std::thread::spawn(move || {
                    let msg = match action {
                        ShareAction::CopyImage => {
                            let res = arboard::Clipboard::new().and_then(|mut cb| {
                                cb.set_image(arboard::ImageData {
                                    width: w,
                                    height: h,
                                    bytes: std::borrow::Cow::Borrowed(&raw),
                                })
                            });
                            match res {
                                Ok(()) => "Card copied to clipboard!".into(),
                                Err(e) => format!("Clipboard error: {e}"),
                            }
                        }
                        ShareAction::SavePng => {
                            let name_slug: String = profile_name
                                .trim()
                                .chars()
                                .map(|c| if c.is_alphanumeric() { c } else { '-' })
                                .collect();
                            let slug = if name_slug.is_empty() {
                                "explorer".to_owned()
                            } else {
                                name_slug.to_lowercase()
                            };
                            let dir = dirs::picture_dir().unwrap_or_else(config_dir);
                            let _ = fs::create_dir_all(&dir);
                            let path = dir.join(format!("rex-profile-{slug}.png"));
                            let res = image::RgbaImage::from_raw(w as u32, h as u32, raw)
                                .ok_or_else(|| "Invalid image".to_owned())
                                .and_then(|rgba| {
                                    rgba.save(&path)
                                        .map_err(|e| format!("Save failed: {e}"))
                                });
                            match res {
                                Ok(()) => format!("Saved: {}", path.display()),
                                Err(e) => e,
                            }
                        }
                    };
                    let _ = tx.send(msg);
                    ctx_c.request_repaint();
                });
            }
        }
        self.ui(ctx);
        self.flex_card_modal(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.cloud_logged_in() {
            if let Some(room) = self.bomb_room.take() {
                cloud::leave_bomb_room_sync(self.cloud_session(), &room.code);
            }
            if let Some(duel) = self.duel_room.take() {
                cloud::leave_duel_room_sync(self.cloud_session(), &duel.code);
            }
        }
    }
}

pub(crate) fn display_world(world: &str) -> String {
    match world.trim().to_lowercase().as_str() {
        "aesteria" | "se24" | "se24 • aesteria" => "SE24 • Aesteria".into(),
        "caverna" | "w2" | "w2 • caverna" => "W2 • Caverna".into(),
        "digita" | "w0" | "w0 • digita" => "W0 • Digita".into(),
        "farlight" | "sw2" | "sw2 • farlight" => "SW2 • Farlight".into(),
        "lucernia" | "wu24" | "wu24 • lucernia" => "WU24 • Lucernia".into(),
        "luna refuge" | "sw1" | "sw1 • luna refuge" => "SW1 • Luna Refuge".into(),
        "natura" | "w1" | "w1 • natura" => "W1 • Natura".into(),
        _ => world.trim().to_owned(),
    }
}

fn worlds(d: &GameData) -> Vec<String> {
    let mut v: Vec<_> = d.ores.iter().map(|o| o.world.clone()).collect();
    v.sort();
    v.dedup();
    v
}
fn completion_key(world: &str, name: &str) -> String {
    format!(
        "{}::{}",
        world.trim().to_lowercase(),
        name.trim().to_lowercase()
    )
}
fn badge_layer(ore: &Ore) -> &str {
    if !ore.cave.is_empty()
        || ore.layer.to_lowercase().ends_with(" cave")
        || ore.layer.starts_with("All · ")
    {
        "Cave Exclusive"
    } else {
        ore.layer.as_str()
    }
}
pub(crate) fn is_cave_exclusive_ore(ore: &Ore) -> bool {
    badge_layer(ore) == "Cave Exclusive"
}
fn tier_rank(tier: &str) -> f64 {
    let lower = tier.trim().to_ascii_lowercase();
    let norm = lower
        .trim_end_matches(" ores")
        .trim_end_matches(" ore")
        .trim();
    match norm {
        "zenith" => 140.0,
        "imaginary" => 130.0,
        "otherworldly" => 120.0,
        "unfathomable" => 110.0,
        "enigmatic" => 100.0,
        "transcendent" => 90.0,
        "exquisite" => 80.0,
        "exotic" => 70.0,
        "mythic" => 60.0,
        "surreal" => 50.0,
        "master" => 40.0,
        "rare" => 30.0,
        "uncommon" => 20.0,
        "common" => 10.0,
        _ => 0.0,
    }
}
fn completion_entries(d: &GameData) -> Vec<CompletionEntry> {
    let mut entries: Vec<CompletionEntry> = Vec::new();
    let mut indices: HashMap<String, usize> = HashMap::new();
    for ore in &d.ores {
        let key = completion_key(&ore.world, &ore.name);
        let bl = badge_layer(ore).to_owned();
        if let Some(i) = indices.get(&key).copied() {
            let entry = &mut entries[i];
            if !entry.layers.contains(&ore.layer) {
                entry.layers.push(ore.layer.clone());
            }
            if !entry.badge_layers.contains(&bl) {
                entry.badge_layers.push(bl);
            }
            if tier_rank(&ore.tier) > tier_rank(&entry.tier)
                || (tier_rank(&ore.tier) == tier_rank(&entry.tier) && ore.rarity > entry.rarity)
            {
                entry.rarity = ore.rarity;
                entry.tier = ore.tier.clone();
            }
        } else {
            indices.insert(key.clone(), entries.len());
            entries.push(CompletionEntry {
                key,
                name: ore.name.clone(),
                world: ore.world.clone(),
                layers: vec![ore.layer.clone()],
                badge_layers: vec![bl],
                rarity: ore.rarity,
                tier: ore.tier.clone(),
            });
        }
    }
    entries.sort_by(|a, b| {
        tier_rank(&b.tier)
            .total_cmp(&tier_rank(&a.tier))
            .then_with(|| b.rarity.total_cmp(&a.rarity))
            .then_with(|| a.name.cmp(&b.name))
    });
    entries
}
fn progress(
    ores: &[Ore],
    completed: &HashSet<String>,
    world: Option<&str>,
    layer: Option<&str>,
) -> (usize, usize) {
    let keys: HashSet<String> = ores
        .iter()
        .filter(|ore| {
            world.map_or(true, |w| ore.world == w)
                && layer.map_or(true, |l| badge_layer(ore) == l)
        })
        .map(|ore| completion_key(&ore.world, &ore.name))
        .collect();
    let done = keys.iter().filter(|key| completed.contains(*key)).count();
    (done, keys.len())
}
fn layer_sort_key(layer: &str) -> (u8, String) {
    if layer == "Cave Exclusive" {
        return (2, layer.to_owned());
    }
    let lower = layer.to_lowercase();
    let depth = if lower.contains("stone") && !lower.contains("core") {
        0
    } else if lower.contains("mantle") {
        1
    } else if lower.contains("outer core") {
        2
    } else if lower.contains("core") {
        3
    } else if lower == "rocc" {
        4
    } else {
        5
    };
    if depth < 5 {
        (0, format!("{depth:02}_{lower}"))
    } else {
        (1, lower)
    }
}
fn layers(d: &GameData, world: &str) -> Vec<(String, String)> {
    let mut values: Vec<(String, String)> = d
        .ores
        .iter()
        .filter(|ore| world == "All" || ore.world == world)
        .map(|ore| (ore.world.clone(), badge_layer(ore).to_owned()))
        .collect();
    values.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| layer_sort_key(&a.1).cmp(&layer_sort_key(&b.1)))
    });
    values.dedup();
    values
}
fn ratio(done: usize, total: usize) -> f32 {
    if total == 0 {
        0.0
    } else {
        done as f32 / total as f32
    }
}
fn tier_names(d: &GameData) -> Vec<String> {
    let mut tiers: Vec<String> = d
        .ores
        .iter()
        .map(|ore| ore.tier.clone())
        .filter(|tier| !tier.is_empty())
        .collect();
    tiers.sort();
    tiers.dedup();
    tiers.sort_by(|a, b| tier_rank(b).total_cmp(&tier_rank(a)).then_with(|| a.cmp(b)));
    tiers
}
fn rarity_tier_centers(d: &GameData) -> HashMap<String, f64> {
    let mut out: HashMap<String, f64> = HashMap::new();
    for ore in &d.ores {
        if !ore.tier.is_empty() {
            out.entry(ore.tier.clone())
                .or_insert_with(|| tier_rank(&ore.tier));
        }
    }
    out
}
fn displayed_tier(ore: &Ore) -> &str {
    &ore.tier
}
fn tier_variant_multipliers(tier: &str) -> Option<(f64, f64)> {
    let tier_lower = tier.trim().to_ascii_lowercase();
    let normalized = tier_lower
        .trim_end_matches(" ores")
        .trim_end_matches(" ore")
        .trim();
    match normalized {
        "common" => Some((110.0, 1650.0)),
        "uncommon" => Some((100.0, 1500.0)),
        "rare" => Some((90.0, 1350.0)),
        "master" => Some((80.0, 1200.0)),
        "surreal" => Some((70.0, 1050.0)),
        "mythic" => Some((60.0, 900.0)),
        "exotic" => Some((50.0, 750.0)),
        "exquisite" => Some((45.0, 675.0)),
        "transcendent" => Some((40.0, 600.0)),
        "enigmatic" => Some((30.0, 450.0)),
        "unfathomable" => Some((20.0, 300.0)),
        "otherworldly" => Some((15.0, 225.0)),
        "imaginary" => Some((15.0, 225.0)),
        "zenith" => Some((10.0, 150.0)),
        _ => None,
    }
}
fn ionized_rarity(ore: &Ore) -> Option<f64> {
    ore.ionized
        .or_else(|| tier_variant_multipliers(&ore.tier).map(|(ionized, _)| ore.rarity * ionized))
}
fn spectral_rarity(ore: &Ore) -> Option<f64> {
    ore.spectral
        .or_else(|| tier_variant_multipliers(&ore.tier).map(|(_, spectral)| ore.rarity * spectral))
}
fn format_obtained_timestamp(iso: &str) -> String {
    // Discord ISO 8601 format: "2026-11-25T22:34:12.456000+00:00"
    let s = iso.trim();
    if s.len() >= 19 && s.as_bytes().get(10) == Some(&b'T') {
        let yyyy = &s[0..4];
        let mm = &s[5..7];
        let dd = &s[8..10];
        let time = &s[11..19];
        format!("{dd}/{mm}/{yyyy} {time}")
    } else if s.len() >= 10 {
        s[0..10].to_owned()
    } else {
        s.to_owned()
    }
}
fn tier_color(t: &str) -> egui::Color32 {
    match t {
        "Common" => egui::Color32::from_rgb(170, 180, 185),
        "Uncommon" => egui::Color32::from_rgb(80, 190, 110),
        "Rare" => egui::Color32::from_rgb(75, 145, 240),
        "Master" => egui::Color32::from_rgb(170, 100, 235),
        "Surreal" => egui::Color32::from_rgb(230, 80, 145),
        "Mythic" => egui::Color32::from_rgb(245, 105, 55),
        "Exotic" => egui::Color32::from_rgb(245, 185, 55),
        "Exquisite" => egui::Color32::from_rgb(240, 225, 110),
        "Transcendent" => egui::Color32::from_rgb(0x00, 0x80, 0xFF),
        "Enigmatic" => egui::Color32::from_rgb(0xCD, 0xF6, 0x00),
        "Unfathomable" => egui::Color32::from_rgb(0x03, 0x2C, 0x79),
        "Otherworldly" => egui::Color32::from_rgb(0x5E, 0x0E, 0x32),
        "Imaginary" => egui::Color32::from_rgb(0xFF, 0xE8, 0x9E),
        "Zenith" => egui::Color32::from_rgb(0x38, 0xFF, 0x19),
        _ => egui::Color32::GRAY,
    }
}
fn main() {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if args.first().is_some_and(|a| a == "--inspect-data") {
        let path = args.get(1).cloned().or_else(|| discover(&Save::default()));
        match path.and_then(|p| parse(&p).ok()) {
            Some(data) => {
                let mut by_world: HashMap<String, usize> = HashMap::new();
                let mut by_tier: HashMap<String, usize> = HashMap::new();
                let mut names_by_tier: HashMap<String, std::collections::HashSet<String>> =
                    HashMap::new();
                for ore in &data.ores {
                    *by_world.entry(ore.world.clone()).or_default() += 1;
                    let name = displayed_tier(ore).to_owned();
                    *by_tier.entry(name.clone()).or_default() += 1;
                    names_by_tier
                        .entry(name)
                        .or_default()
                        .insert(ore.name.to_lowercase());
                }
                println!(
                    "Workbook: {}\nConsolidated ores: {}\nEvents: {}\nEvents linked to an ore: {}",
                    data.source,
                    data.ores.len(),
                    data.events.len(),
                    data.events.iter().filter(|e| data.ores.iter().any(|o| o.name.eq_ignore_ascii_case(&e.name))).count()
                );
                for (world, count) in by_world {
                    println!("{world}: {count}");
                }
                for (tier, count) in by_tier {
                    println!(
                        "{tier}: {count} entries, {} names",
                        names_by_tier.get(&tier).map_or(0, |set| set.len())
                    );
                }
            }
            None => eprintln!("Unable to load xlsx workbook."),
        }
        return;
    }
    if args.first().is_some_and(|a| a == "--list-blocks") {
        if let Some(data) = args.get(1).and_then(|p| parse(p).ok()) {
            for ore in data.ores {
                println!(
                    "{}\t{}\t{}\t{}\t{}",
                    displayed_tier(&ore),
                    ore.name,
                    ore.rarity,
                    ore.world,
                    ore.layer
                );
            }
        }
        return;
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_app_id("rex-companion")
        .with_inner_size([1180., 760.])
        .with_min_inner_size([900., 600.]);
    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        // On Wayland/Linux (Arch/Hyprland/KWin/Mutter), OpenGL vsync=true blocks swap_buffers()
        // when the window is unfocused or on another workspace, causing "Application not responding".
        vsync: !cfg!(target_os = "linux"),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "REx: Reincarnated Companion",
        options,
        Box::new(|cc| {
            cc.egui_ctx
                .options_mut(|o| o.theme_preference = egui::ThemePreference::Dark);
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(App::new(&cc.egui_ctx)))
        }),
    );
}

const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

fn load_app_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn load_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    let color = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
    Some(ctx.load_texture("app-logo", color, egui::TextureOptions::LINEAR))
}

fn parse_iso_ymd(iso: &str) -> Option<(i32, u32, u32)> {
    let s = iso.trim();
    if s.len() < 10 {
        return None;
    }
    let y = s.get(0..4)?.parse::<i32>().ok()?;
    let m = s.get(5..7)?.parse::<u32>().ok()?;
    let d = s.get(8..10)?.parse::<u32>().ok()?;
    Some((y, m, d))
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = m as u64;
    let d = d as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

pub(crate) fn parse_variant_str(s: &str) -> discord::Variant {
    let low = s.trim().to_ascii_lowercase();
    if low.contains("spectral") {
        discord::Variant::Spectral
    } else if low.contains("ionized") {
        discord::Variant::Ionized
    } else {
        discord::Variant::Normal
    }
}

/// REx: Reincarnated Global rule:
/// - Any block of tier Unfathomable, Otherworldly, Imaginary, or Zenith (any variant)
/// - Ionized or Spectral Enigmatic
/// - Spectral Transcendent
pub(crate) fn is_global_drop(tier: &str, variant: discord::Variant) -> bool {
    let t = tier.trim().to_ascii_lowercase();
    let norm = t
        .trim_end_matches(" ores")
        .trim_end_matches(" ore")
        .trim();
    match norm {
        "unfathomable" | "otherworldly" | "imaginary" | "zenith" => true,
        "enigmatic" => matches!(variant, discord::Variant::Ionized | discord::Variant::Spectral),
        "transcendent" => matches!(variant, discord::Variant::Spectral),
        _ => false,
    }
}

/// Extracts the pickaxe name (first comma-separated element) from a Discord drop's Loadout field.
pub(crate) fn extract_pickaxe(loadout: &str) -> Option<String> {
    let first = loadout
        .split([',', '\n'])
        .next()?
        .trim()
        .trim_matches(|c| c == '`' || c == '*' || c == '"' || c == '\'')
        .trim();
    if first.is_empty() || first.eq_ignore_ascii_case("none") || first == "—" {
        None
    } else {
        Some(first.to_owned())
    }
}

pub(crate) fn now_sync_timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (y, m, d) = civil_from_days(days);
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    let ss = rem % 60;
    format!("{d:02}/{m:02}/{y:04} {hh:02}:{mm:02}:{ss:02} UTC")
}

#[cfg(test)]
mod global_tests {
    use super::*;

    #[test]
    fn classifies_rex_globals_correctly() {
        use discord::Variant::*;
        assert!(is_global_drop("Unfathomable", Normal));
        assert!(is_global_drop("Otherworldly", Normal));
        assert!(is_global_drop("Imaginary", Ionized));
        assert!(is_global_drop("Zenith", Spectral));
        assert!(!is_global_drop("Enigmatic", Normal));
        assert!(is_global_drop("Enigmatic", Ionized));
        assert!(is_global_drop("Enigmatic", Spectral));
        assert!(!is_global_drop("Transcendent", Normal));
        assert!(!is_global_drop("Transcendent", Ionized));
        assert!(is_global_drop("Transcendent", Spectral));
        assert!(!is_global_drop("Exquisite", Spectral));
    }

    #[test]
    fn extracts_first_loadout_pickaxe() {
        assert_eq!(
            extract_pickaxe("Benthic Bloom, Abyssal Charm, Luck Totem").as_deref(),
            Some("Benthic Bloom")
        );
        assert_eq!(extract_pickaxe("Vortaxe, Star Coil").as_deref(), Some("Vortaxe"));
        assert_eq!(extract_pickaxe("  "), None);
    }
}

