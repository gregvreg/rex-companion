//! Synchronisation automatique de la collection et historique des drops depuis Discord.

use crate::{completion_key, Ore};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    io::Write,
    process::{Command, Stdio},
    sync::mpsc::Sender,
    thread,
    time::Duration,
};

const DISCORD_API_BASE: &str = "https://discord.com/api/v10";
const MAX_HISTORY_PAGES: usize = 100;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum Variant {
    #[default]
    Normal,
    Ionized,
    Spectral,
}

impl Variant {
    pub fn label(self) -> &'static str {
        match self {
            Variant::Normal => "Normal",
            Variant::Ionized => "Ionized",
            Variant::Spectral => "Spectral",
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            Variant::Normal => "",
            Variant::Ionized => "⚡ Ionized",
            Variant::Spectral => "🌌 Spectral",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DiscordDrop {
    pub message_id: String,
    pub ore_key: String,
    pub ore_name: String,
    pub world: String,
    pub variant: Variant,
    pub rarity_value: f64,
    pub rarity_text: String,
    pub blocks_mined: Option<u64>,
    pub event: String,
    pub loadout: String,
    pub timestamp: String,
    pub cave: String,
}

pub fn clean_cave_name(raw: &str) -> String {
    let trimmed = raw
        .trim()
        .trim_matches(|c: char| matches!(c, '_' | '*' | '`' | '~' | '(' | ')' | '.' | '!'))
        .trim();
    if trimmed.ends_with("Caves") {
        format!("{}Cave", &trimmed[..trimmed.len() - 5])
    } else if trimmed.ends_with("caves") {
        format!("{}cave", &trimmed[..trimmed.len() - 5])
    } else {
        trimmed.to_owned()
    }
}

impl DiscordDrop {
    pub fn cave_label(&self) -> Option<String> {
        let c = clean_cave_name(&self.cave);
        if !c.is_empty() {
            return Some(c);
        }
        extract_cave_from_rarity_text(&self.rarity_text)
    }

    pub fn display_name(&self) -> String {
        let cave = self.cave_label();
        format_drop_name(&self.ore_name, self.variant, cave.as_deref())
    }
}

pub fn extract_cave_from_rarity_text(rarity_text: &str) -> Option<String> {
    let lower = rarity_text.to_lowercase();
    if let Some(idx) = lower.find(" in ") {
        let rest = clean_cave_name(&rarity_text[idx + 4..]);
        if !rest.is_empty() && rest.to_lowercase().contains("cave") {
            return Some(rest);
        }
    }
    extract_cave_from_title(rarity_text)
}

pub fn extract_cave_from_title(raw_ore: &str) -> Option<String> {
    let open = raw_ore.rfind('(')?;
    let close = raw_ore[open..].find(')')?;
    let inside = clean_cave_name(&raw_ore[open + 1..open + close]);
    if inside.to_lowercase().contains("cave") {
        Some(inside)
    } else {
        None
    }
}

pub fn format_drop_name(ore_name: &str, variant: Variant, cave: Option<&str>) -> String {
    let prefix = match variant {
        Variant::Normal => "",
        Variant::Ionized => "Ionized ",
        Variant::Spectral => "Spectral ",
    };
    let clean_cave = cave.map(clean_cave_name).filter(|c| !c.is_empty());
    match clean_cave {
        Some(c) => format!("{prefix}{ore_name} ({c})"),
        None => format!("{prefix}{ore_name}"),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SyncMode {
    Incremental,
    FullHistory,
    OldTracksOnly,
}

#[derive(Clone, Debug)]
pub struct DiscordConfig {
    pub token: String,
    pub channel_id: String,
    pub old_channel_id: String,
    pub player_name: String,
    pub last_message_id: String,
}

#[derive(Debug)]
pub enum DiscordEvent {
    Progress {
        scanned: usize,
        matched: usize,
    },
    Finished {
        mode: SyncMode,
        scanned: usize,
        keys: Vec<String>,
        ionized_keys: Vec<String>,
        spectral_keys: Vec<String>,
        drops: Vec<DiscordDrop>,
        newest_message_id: Option<String>,
    },
    Error(String),
}

#[derive(Deserialize)]
struct DiscordMessage {
    id: String,
    #[serde(default)]
    timestamp: String,
    #[serde(default)]
    embeds: Vec<DiscordEmbed>,
}

#[derive(Deserialize)]
struct DiscordEmbed {
    title: Option<String>,
    description: Option<String>,
    #[serde(default)]
    timestamp: Option<String>,
    #[serde(default)]
    footer: Option<DiscordEmbedFooter>,
    #[serde(default)]
    fields: Vec<DiscordEmbedField>,
}

#[derive(Deserialize)]
struct DiscordEmbedFooter {
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
struct DiscordEmbedField {
    #[serde(default)]
    name: String,
    #[serde(default)]
    value: String,
}

#[derive(Deserialize)]
struct DiscordErrorBody {
    message: Option<String>,
    retry_after: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedFind {
    pub player: String,
    pub raw_ore: String,
    pub variant: Variant,
    pub world_hint: Option<String>,
    pub rarity_text: String,
    pub rarity_value: Option<f64>,
    pub blocks_mined: Option<u64>,
    pub event: String,
    pub loadout: String,
    pub cave: Option<String>,
}

pub fn send_desktop_notification(title: &str, body: &str) {
    let title = title.to_owned();
    let body = body.to_owned();
    thread::spawn(move || {
        #[cfg(not(windows))]
        {
            let _ = Command::new("notify-send")
                .args([
                    "--app-name=REx Companion",
                    "--icon=applications-games",
                    &title,
                    &body,
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        #[cfg(windows)]
        {
            let esc = |s: &str| s.replace('\'', "''").replace(['\r', '\n'], " ");
            let script = format!(
                "Add-Type -AssemblyName System.Windows.Forms; \
                 $n = New-Object System.Windows.Forms.NotifyIcon; \
                 $n.Icon = [System.Drawing.SystemIcons]::Information; \
                 $n.Visible = $true; \
                 $n.ShowBalloonTip(4000, '{}', '{}', [System.Windows.Forms.ToolTipIcon]::Info); \
                 Start-Sleep -Seconds 5; \
                 $n.Dispose()",
                esc(&title),
                esc(&body)
            );
            let mut cmd = Command::new("powershell.exe");
            crate::no_window(&mut cmd);
            let _ = cmd
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                    &script,
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    });
}

pub fn play_alert_sound(custom_path: &str, is_global: bool) {
    let custom = custom_path.trim().to_owned();
    thread::spawn(move || {
        #[cfg(not(windows))]
        {
            if !custom.is_empty() && std::path::Path::new(&custom).is_file() {
                let ok = Command::new("paplay")
                    .arg(&custom)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .is_ok_and(|s| s.success());
                if !ok {
                    let _ = Command::new("aplay")
                        .arg(&custom)
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status();
                }
                return;
            }
            let candidates: &[&str] = if is_global {
                &[
                    "/usr/share/sounds/freedesktop/stereo/complete.oga",
                    "/usr/share/sounds/freedesktop/stereo/message-new-instant.oga",
                    "/usr/share/sounds/freedesktop/stereo/bell.oga",
                ]
            } else {
                &[
                    "/usr/share/sounds/freedesktop/stereo/message.oga",
                    "/usr/share/sounds/freedesktop/stereo/bell.oga",
                ]
            };
            for path in candidates {
                if std::path::Path::new(path).is_file() {
                    let _ = Command::new("paplay")
                        .arg(path)
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status();
                    return;
                }
            }
            let _ = std::io::stdout().write_all(b"\x07");
        }
        #[cfg(windows)]
        {
            let script = if !custom.is_empty() && std::path::Path::new(&custom).is_file() {
                let esc = custom.replace('\'', "''");
                format!("(New-Object Media.SoundPlayer '{}').PlaySync()", esc)
            } else if is_global {
                "[console]::beep(880,120); [console]::beep(1174,140); [console]::beep(1568,200)".into()
            } else {
                "[console]::beep(784,130); [console]::beep(1046,160)".into()
            };
            let mut cmd = Command::new("powershell.exe");
            crate::no_window(&mut cmd);
            let _ = cmd
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                    &script,
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    });
}

pub fn spawn_sync(
    config: DiscordConfig,
    ores: Vec<Ore>,
    mode: SyncMode,
    tx: Sender<DiscordEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let result = run_sync(&config, &ores, mode, &tx, &ctx);
        if let Err(err) = result {
            let _ = tx.send(DiscordEvent::Error(err));
            ctx.request_repaint();
        }
    });
}

fn run_sync(
    config: &DiscordConfig,
    ores: &[Ore],
    mode: SyncMode,
    tx: &Sender<DiscordEvent>,
    ctx: &eframe::egui::Context,
) -> Result<(), String> {
    let token = config.token.trim();
    let channel_id = config.channel_id.trim();
    let old_channel_id = config.old_channel_id.trim();
    if token.is_empty() {
        return Err("Discord bot token is empty.".into());
    }
    if mode != SyncMode::OldTracksOnly
        && (channel_id.is_empty() || !channel_id.chars().all(|c| c.is_ascii_digit()))
    {
        return Err("Discord channel ID must be numeric.".into());
    }
    if !old_channel_id.is_empty() && !old_channel_id.chars().all(|c| c.is_ascii_digit()) {
        return Err("Old Tracks Channel ID must be numeric.".into());
    }
    if mode == SyncMode::OldTracksOnly && old_channel_id.is_empty() {
        return Err("Old Tracks Channel ID is empty.".into());
    }
    let player_filter = config.player_name.trim().to_lowercase();

    let mut matched_keys: HashSet<String> = HashSet::new();
    let mut ionized_keys: HashSet<String> = HashSet::new();
    let mut spectral_keys: HashSet<String> = HashSet::new();
    let mut drops_by_id: HashMap<String, DiscordDrop> = HashMap::new();
    let mut scanned = 0usize;
    let mut newest_id: Option<String> = None;

    let mut process_batch = |messages: &[DiscordMessage], track_cursor: bool| -> (usize, usize) {
        for msg in messages {
            if track_cursor
                && newest_id
                    .as_deref()
                    .map_or(true, |cur| snowflake_gt(&msg.id, cur))
            {
                newest_id = Some(msg.id.clone());
            }
            for embed in &msg.embeds {
                let Some(found) = parse_embed_find(embed) else {
                    continue;
                };
                if !player_filter.is_empty() && found.player.to_lowercase() != player_filter {
                    continue;
                }
                let matched_ores =
                    match_ores(ores, &found.raw_ore, found.world_hint.as_deref());
                for ore in &matched_ores {
                    let key = completion_key(&ore.world, &ore.name);
                    matched_keys.insert(key.clone());
                    match found.variant {
                        Variant::Normal => {}
                        Variant::Ionized => {
                            ionized_keys.insert(key.clone());
                        }
                        Variant::Spectral => {
                            spectral_keys.insert(key.clone());
                        }
                    }
                }
                if let Some(first) = matched_ores.first() {
                    let key = completion_key(&first.world, &first.name);
                    let rarity_value = found.rarity_value.unwrap_or(first.rarity);
                    let rarity_text = if found.rarity_text.is_empty() {
                        format!("1/{:.0}", rarity_value)
                    } else {
                        found.rarity_text.clone()
                    };
                    let drop_id = embed
                        .footer
                        .as_ref()
                        .and_then(|f| extract_original_id(&f.text))
                        .unwrap_or_else(|| msg.id.clone());
                    drops_by_id.entry(drop_id.clone()).or_insert_with(|| DiscordDrop {
                        message_id: drop_id,
                        ore_key: key,
                        ore_name: first.name.clone(),
                        world: first.world.clone(),
                        variant: found.variant,
                        rarity_value,
                        rarity_text,
                        blocks_mined: found.blocks_mined,
                        event: found.event.clone(),
                        loadout: found.loadout.clone(),
                        timestamp: embed
                            .timestamp
                            .as_deref()
                            .filter(|s| !s.trim().is_empty())
                            .map(str::to_owned)
                            .unwrap_or_else(|| msg.timestamp.clone()),
                        cave: found.cave.clone().unwrap_or_default(),
                    });
                }
            }
        }
        scanned += messages.len();
        (scanned, matched_keys.len())
    };

    let mut scan_full_channel = |ch_id: &str, track_cursor: bool| -> Result<(), String> {
        let mut before: Option<String> = None;
        for page in 0..MAX_HISTORY_PAGES {
            let url = match &before {
                Some(id) => format!(
                    "{DISCORD_API_BASE}/channels/{ch_id}/messages?limit=100&before={id}"
                ),
                None => format!("{DISCORD_API_BASE}/channels/{ch_id}/messages?limit=100"),
            };
            let messages = fetch_messages(token, &url)?;
            if messages.is_empty() {
                break;
            }
            let oldest_in_batch = messages
                .iter()
                .map(|m| m.id.as_str())
                .min_by(|a, b| snowflake_cmp(a, b))
                .map(str::to_owned);
            let (cur_scanned, cur_matched) = process_batch(&messages, track_cursor);
            let _ = tx.send(DiscordEvent::Progress {
                scanned: cur_scanned,
                matched: cur_matched,
            });
            ctx.request_repaint();
            if messages.len() < 100 {
                break;
            }
            if oldest_in_batch == before {
                break;
            }
            before = oldest_in_batch;
            if page > 0 {
                thread::sleep(Duration::from_millis(350));
            }
        }
        Ok(())
    };

    match mode {
        SyncMode::Incremental => {
            if config.last_message_id.trim().is_empty() {
                let url = format!("{DISCORD_API_BASE}/channels/{channel_id}/messages?limit=100");
                let messages = fetch_messages(token, &url)?;
                process_batch(&messages, true);
            } else {
                let mut after = config.last_message_id.trim().to_owned();
                for page in 0..MAX_HISTORY_PAGES {
                    let url = format!(
                        "{DISCORD_API_BASE}/channels/{channel_id}/messages?limit=100&after={after}"
                    );
                    let messages = fetch_messages(token, &url)?;
                    if messages.is_empty() {
                        break;
                    }
                    let max_in_batch = messages
                        .iter()
                        .map(|m| m.id.as_str())
                        .max_by(|a, b| snowflake_cmp(a, b))
                        .map(str::to_owned);
                    let (cur_scanned, cur_matched) = process_batch(&messages, true);
                    let _ = tx.send(DiscordEvent::Progress {
                        scanned: cur_scanned,
                        matched: cur_matched,
                    });
                    ctx.request_repaint();
                    if messages.len() < 100 {
                        break;
                    }
                    let Some(next_after) = max_in_batch else {
                        break;
                    };
                    if next_after == after {
                        break;
                    }
                    after = next_after;
                    if page > 0 {
                        thread::sleep(Duration::from_millis(250));
                    }
                }
            }
        }
        SyncMode::FullHistory => {
            scan_full_channel(channel_id, true)?;
            if !old_channel_id.is_empty() && old_channel_id != channel_id {
                scan_full_channel(old_channel_id, false)?;
            }
        }
        SyncMode::OldTracksOnly => {
            scan_full_channel(old_channel_id, false)?;
        }
    }

    let mut keys: Vec<String> = matched_keys.into_iter().collect();
    keys.sort();
    let mut ionized: Vec<String> = ionized_keys.into_iter().collect();
    ionized.sort();
    let mut spectral: Vec<String> = spectral_keys.into_iter().collect();
    spectral.sort();
    let mut drops: Vec<DiscordDrop> = drops_by_id.into_values().collect();
    drops.sort_by(|a, b| {
        b.timestamp
            .cmp(&a.timestamp)
            .then_with(|| snowflake_cmp(&b.message_id, &a.message_id))
    });

    let _ = tx.send(DiscordEvent::Finished {
        mode,
        scanned,
        keys,
        ionized_keys: ionized,
        spectral_keys: spectral,
        drops,
        newest_message_id: newest_id,
    });
    ctx.request_repaint();
    Ok(())
}

fn fetch_messages(token: &str, url: &str) -> Result<Vec<DiscordMessage>, String> {
    for attempt in 0..3 {
        let (status, body) = curl_discord_get(token, url)?;
        if status == 200 {
            return serde_json::from_slice(&body)
                .map_err(|e| format!("Invalid Discord response: {e}"));
        }
        if status == 429 && attempt < 2 {
            let wait_secs = serde_json::from_slice::<DiscordErrorBody>(&body)
                .ok()
                .and_then(|b| b.retry_after)
                .unwrap_or(1.5)
                .clamp(0.5, 10.0);
            thread::sleep(Duration::from_secs_f64(wait_secs));
            continue;
        }
        let detail = serde_json::from_slice::<DiscordErrorBody>(&body)
            .ok()
            .and_then(|b| b.message)
            .unwrap_or_else(|| String::from_utf8_lossy(&body).trim().to_owned());
        return Err(match status {
            401 => "Discord 401: Invalid bot token.".into(),
            403 => format!(
                "Discord 403: Missing channel permissions (View Channel + Read Message History). {detail}"
            ),
            404 => "Discord 404: Channel not found (check Channel ID).".into(),
            _ => format!("Discord HTTP {status}: {detail}"),
        });
    }
    Err("Discord rate limit exceeded, try again shortly.".into())
}

fn curl_discord_get(token: &str, url: &str) -> Result<(u16, Vec<u8>), String> {
    let mut cmd = Command::new(crate::curl_bin());
    crate::no_window(&mut cmd);
    let mut child = cmd
        .args([
            "--proto",
            "=https",
            "--silent",
            "--show-error",
            "--max-time",
            "15",
            "--connect-timeout",
            "5",
            "--config",
            "-",
            "-w",
            "\n%{http_code}",
            url,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl unavailable: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        let safe_token = token.replace(['\r', '\n', '"', '\\'], "");
        let config = format!(
            "header = \"Authorization: Bot {safe_token}\"\n\
             header = \"Accept: application/json\"\n\
             user-agent = \"REx-Companion/0.1\"\n"
        );
        stdin
            .write_all(config.as_bytes())
            .map_err(|e| format!("curl stdin error: {e}"))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("curl execution error: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if stderr.is_empty() {
            "Network error while contacting Discord.".into()
        } else {
            stderr
        });
    }

    let stdout = output.stdout;
    let split = stdout
        .iter()
        .rposition(|&b| b == b'\n')
        .ok_or_else(|| "Unexpected curl output.".to_owned())?;
    let body = stdout[..split].to_vec();
    let code_str = std::str::from_utf8(&stdout[split + 1..])
        .unwrap_or("")
        .trim();
    let status = code_str
        .parse::<u16>()
        .map_err(|_| format!("Invalid HTTP status: {code_str}"))?;
    Ok((status, body))
}

pub fn snowflake_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    match (a.parse::<u64>(), b.parse::<u64>()) {
        (Ok(x), Ok(y)) => x.cmp(&y),
        _ => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
    }
}

fn snowflake_gt(a: &str, b: &str) -> bool {
    snowflake_cmp(a, b) == std::cmp::Ordering::Greater
}

fn strip_markdown(text: &str) -> String {
    let trimmed = text.trim().trim_start_matches('#').trim();
    trimmed
        .replace("**", "")
        .replace("__", "")
        .replace("~~", "")
        .replace('`', "")
        .replace('*', "")
        .trim()
        .to_owned()
}

fn detect_variant(raw_ore: &str) -> Variant {
    let lower = raw_ore.trim().to_lowercase();
    if lower.starts_with("an ionized ")
        || lower.starts_with("a ionized ")
        || lower.starts_with("ionized ")
        || lower.contains("(ionized)")
    {
        Variant::Ionized
    } else if lower.starts_with("a spectral ")
        || lower.starts_with("an spectral ")
        || lower.starts_with("spectral ")
        || lower.contains("(spectral)")
    {
        Variant::Spectral
    } else {
        Variant::Normal
    }
}

fn parse_rarity_denominator(value: &str) -> Option<f64> {
    let clean = strip_markdown(value);
    let denom = clean
        .split_once('/')
        .map(|(_, rhs)| rhs)
        .unwrap_or(&clean)
        .trim();
    let digits: String = denom
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, ',' | '.' | ' '))
        .collect();
    digits.replace([',', ' '], "").parse::<f64>().ok()
}

fn parse_u64_grouped(value: &str) -> Option<u64> {
    let digits: String = value.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u64>().ok()
    }
}

fn parse_embed_find(embed: &DiscordEmbed) -> Option<ParsedFind> {
    parse_embed_parts(
        embed.title.as_deref(),
        embed.description.as_deref(),
        &embed.fields,
    )
}

fn parse_embed_parts(
    title: Option<&str>,
    description: Option<&str>,
    fields: &[DiscordEmbedField],
) -> Option<ParsedFind> {
    let mut lines: Vec<String> = Vec::new();
    if let Some(t) = title {
        for line in t.lines() {
            let clean = strip_markdown(line);
            if !clean.is_empty() {
                lines.push(clean);
            }
        }
    }
    if let Some(d) = description {
        for line in d.lines() {
            let clean = strip_markdown(line);
            if !clean.is_empty() {
                lines.push(clean);
            }
        }
    }

    let mut rarity_text = String::new();
    let mut rarity_value = None;
    let mut blocks_mined = None;
    let mut event = String::new();
    let mut loadout = String::new();

    for f in fields {
        let name = strip_markdown(&f.name).to_lowercase();
        let val = strip_markdown(&f.value);
        if val.is_empty() {
            continue;
        }
        if name.contains("rarity") {
            rarity_value = parse_rarity_denominator(&val);
            rarity_text = val;
        } else if name.contains("blocks mined") || name == "blocks" {
            blocks_mined = parse_u64_grouped(&val);
        } else if name.contains("event") {
            if !val.eq_ignore_ascii_case("none") && val != "—" && val != "-" {
                event = val;
            }
        } else if name.contains("loadout") {
            loadout = val;
        }
    }

    for (idx, line) in lines.iter().enumerate() {
        let lower = line.to_lowercase();
        let Some(pos) = lower.find(" has found ") else {
            continue;
        };
        let player = line[..pos].trim().to_owned();
        let raw_ore = line[pos + " has found ".len()..]
            .trim()
            .trim_end_matches(['!', '.'])
            .trim()
            .to_owned();
        if player.is_empty() || raw_ore.is_empty() {
            continue;
        }
        let variant = detect_variant(&raw_ore);
        let cave = extract_cave_from_title(&raw_ore)
            .or_else(|| extract_cave_from_rarity_text(&rarity_text));
        let world_hint = lines.get(idx + 1).cloned();
        return Some(ParsedFind {
            player,
            raw_ore,
            variant,
            world_hint,
            rarity_text,
            rarity_value,
            blocks_mined,
            event,
            loadout,
            cave,
        });
    }
    None
}

fn ore_name_candidates(raw_ore: &str) -> Vec<String> {
    let trimmed = raw_ore.trim();
    let mut candidates = Vec::new();
    let mut push_unique = |s: &str| {
        let s = s.trim();
        if !s.is_empty() && !candidates.iter().any(|c: &String| c.eq_ignore_ascii_case(s)) {
            candidates.push(s.to_owned());
        }
    };

    push_unique(trimmed);

    let lower = trimmed.to_lowercase();
    for prefix in [
        "an ionized ",
        "a spectral ",
        "a ionized ",
        "an spectral ",
        "ionized ",
        "spectral ",
        "an ",
        "a ",
    ] {
        if lower.starts_with(prefix) {
            push_unique(&trimmed[prefix.len()..]);
        }
    }

    if let Some((before, _)) = trimmed.split_once(" (") {
        push_unique(before);
    }

    candidates
}

fn match_ores<'a>(ores: &'a [Ore], raw_ore: &str, world_hint: Option<&str>) -> Vec<&'a Ore> {
    for candidate in ore_name_candidates(raw_ore) {
        let matches: Vec<&Ore> = ores
            .iter()
            .filter(|o| o.name.eq_ignore_ascii_case(&candidate))
            .collect();
        if matches.is_empty() {
            continue;
        }
        if let Some(hint) = world_hint.map(str::trim).filter(|s| !s.is_empty()) {
            let by_world: Vec<&Ore> = dedup_ores(
                matches
                    .iter()
                    .copied()
                    .filter(|o| o.world.eq_ignore_ascii_case(hint)),
            );
            if !by_world.is_empty() {
                return by_world;
            }
            let by_layer: Vec<&Ore> = dedup_ores(
                matches
                    .iter()
                    .copied()
                    .filter(|o| o.layer.eq_ignore_ascii_case(hint)),
            );
            if !by_layer.is_empty() {
                return by_layer;
            }
        }
        return dedup_ores(matches.into_iter());
    }
    Vec::new()
}

fn dedup_ores<'a>(iter: impl Iterator<Item = &'a Ore>) -> Vec<&'a Ore> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for o in iter {
        let key = completion_key(&o.world, &o.name);
        if seen.insert(key) {
            out.push(o);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Admin Panel: .har -> Discord #old-tracks reposter
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct HarTrack {
    pub id: String,
    pub timestamp: String,
    pub embeds: Vec<serde_json::Value>,
    pub summary: String,
}

#[derive(Clone, Debug)]
pub struct HarPreview {
    pub total_in_har: usize,
    pub matched: usize,
    pub oldest_date: String,
    pub newest_date: String,
    pub samples: Vec<String>,
}

#[derive(Debug)]
pub enum HarImportEvent {
    Status(String),
    Progress {
        sent: usize,
        total: usize,
        skipped: usize,
        last_label: String,
    },
    Finished {
        sent: usize,
        skipped: usize,
        cancelled: bool,
    },
    Error(String),
}

fn extract_original_id(footer_text: &str) -> Option<String> {
    let idx = footer_text.find("Original ID:")?;
    let rest = footer_text[idx + "Original ID:".len()..].trim();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    (!digits.is_empty()).then_some(digits)
}

fn track_matches_roblox_user(embeds: &[serde_json::Value], roblox_filter: &str) -> bool {
    if roblox_filter.is_empty() {
        return true;
    }
    let needle = roblox_filter.to_lowercase();
    for raw in embeds {
        if let Ok(parsed_embed) = serde_json::from_value::<DiscordEmbed>(raw.clone()) {
            if let Some(found) = parse_embed_find(&parsed_embed) {
                if found.player.to_lowercase() == needle {
                    return true;
                }
            }
        }
        if let Some(title) = raw.get("title").and_then(|v| v.as_str()) {
            if strip_markdown(title).to_lowercase().contains(&needle) {
                return true;
            }
        }
        if let Some(desc) = raw.get("description").and_then(|v| v.as_str()) {
            if strip_markdown(desc).to_lowercase().contains(&needle) {
                return true;
            }
        }
    }
    false
}

fn parse_har_tracks(
    path: &str,
    roblox_user: &str,
    before_date: &str,
) -> Result<(usize, Vec<HarTrack>), String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("Cannot read .har file: {e}"))?;
    let root: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid .har JSON: {e}"))?;
    let entries = root
        .get("log")
        .and_then(|l| l.get("entries"))
        .and_then(|e| e.as_array())
        .ok_or_else(|| "Invalid .har format: missing log.entries".to_owned())?;

    let mut by_id: HashMap<String, HarTrack> = HashMap::new();
    for entry in entries {
        let url = entry
            .get("request")
            .and_then(|r| r.get("url"))
            .and_then(|u| u.as_str())
            .unwrap_or("");
        let status = entry
            .get("response")
            .and_then(|r| r.get("status"))
            .and_then(|s| s.as_u64())
            .unwrap_or(0);
        if !url.contains("/messages/search") || status != 200 {
            continue;
        }
        let Some(text) = entry
            .get("response")
            .and_then(|r| r.get("content"))
            .and_then(|c| c.get("text"))
            .and_then(|t| t.as_str())
        else {
            continue;
        };
        let Ok(payload) = serde_json::from_str::<serde_json::Value>(text) else {
            continue;
        };
        let Some(groups) = payload.get("messages").and_then(|m| m.as_array()) else {
            continue;
        };
        for group in groups {
            let Some(msgs) = group.as_array() else {
                continue;
            };
            for msg in msgs {
                if !msg.get("hit").and_then(|h| h.as_bool()).unwrap_or(false) {
                    continue;
                }
                let Some(id) = msg.get("id").and_then(|v| v.as_str()) else {
                    continue;
                };
                let Some(embeds) = msg.get("embeds").and_then(|v| v.as_array()) else {
                    continue;
                };
                if embeds.is_empty() {
                    continue;
                }
                let timestamp = msg
                    .get("timestamp")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_owned();
                let title = embeds[0]
                    .get("title")
                    .and_then(|v| v.as_str())
                    .map(strip_markdown)
                    .unwrap_or_else(|| format!("Track #{id}"));
                let date_short = timestamp.get(..10).unwrap_or("?");
                let summary = format!("[{date_short}] {title}");
                by_id.insert(
                    id.to_owned(),
                    HarTrack {
                        id: id.to_owned(),
                        timestamp,
                        embeds: embeds.clone(),
                        summary,
                    },
                );
            }
        }
    }

    let total_in_har = by_id.len();
    let user_filter = roblox_user.trim();
    let before_filter = before_date.trim();

    let mut tracks: Vec<HarTrack> = by_id
        .into_values()
        .filter(|t| track_matches_roblox_user(&t.embeds, user_filter))
        .filter(|t| before_filter.is_empty() || t.timestamp.as_str() < before_filter)
        .collect();

    tracks.sort_by(|a, b| snowflake_cmp(&a.id, &b.id));
    Ok((total_in_har, tracks))
}

pub fn preview_har_file(
    path: &str,
    roblox_user: &str,
    before_date: &str,
) -> Result<HarPreview, String> {
    let (total_in_har, tracks) = parse_har_tracks(path, roblox_user, before_date)?;
    let oldest_date = tracks
        .first()
        .and_then(|t| t.timestamp.get(..10))
        .unwrap_or("—")
        .to_owned();
    let newest_date = tracks
        .last()
        .and_then(|t| t.timestamp.get(..10))
        .unwrap_or("—")
        .to_owned();
    let samples = tracks.iter().take(5).map(|t| t.summary.clone()).collect();
    Ok(HarPreview {
        total_in_har,
        matched: tracks.len(),
        oldest_date,
        newest_date,
        samples,
    })
}

fn build_repost_embeds(track: &HarTrack) -> Vec<serde_json::Value> {
    const ALLOWED: [&str; 8] = [
        "title",
        "description",
        "url",
        "color",
        "fields",
        "thumbnail",
        "image",
        "author",
    ];
    let mut out = Vec::new();
    for raw in track.embeds.iter().take(10) {
        let Some(obj) = raw.as_object() else {
            continue;
        };
        let mut map = serde_json::Map::new();
        for key in ALLOWED {
            if let Some(val) = obj.get(key) {
                if !val.is_null() {
                    map.insert(key.to_owned(), val.clone());
                }
            }
        }
        if !track.timestamp.is_empty() {
            map.insert(
                "timestamp".to_owned(),
                serde_json::Value::String(track.timestamp.clone()),
            );
        }
        map.insert(
            "footer".to_owned(),
            serde_json::json!({ "text": format!("Original ID: {}", track.id) }),
        );
        out.push(serde_json::Value::Object(map));
    }
    out
}

fn curl_discord_post(token: &str, url: &str, json_body: &str) -> Result<(u16, Vec<u8>), String> {
    let tmp_path = std::env::temp_dir().join(format!(
        "rex_discord_post_{}_{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::write(&tmp_path, json_body.as_bytes())
        .map_err(|e| format!("Temp payload write error: {e}"))?;

    let data_arg = format!("@{}", tmp_path.display());
    let mut cmd = Command::new(crate::curl_bin());
    crate::no_window(&mut cmd);
    let mut child = cmd
        .args([
            "--proto",
            "=https",
            "--silent",
            "--show-error",
            "--max-time",
            "20",
            "--connect-timeout",
            "5",
            "-X",
            "POST",
            "--data-binary",
            &data_arg,
            "--config",
            "-",
            "-w",
            "\n%{http_code}",
            url,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            let _ = std::fs::remove_file(&tmp_path);
            format!("curl unavailable: {e}")
        })?;

    if let Some(mut stdin) = child.stdin.take() {
        let safe_token = token.replace(['\r', '\n', '"', '\\'], "");
        let config = format!(
            "header = \"Authorization: Bot {safe_token}\"\n\
             header = \"Content-Type: application/json\"\n\
             header = \"Accept: application/json\"\n\
             user-agent = \"REx-Companion/0.1\"\n"
        );
        let _ = stdin.write_all(config.as_bytes());
    }

    let output = child.wait_with_output();
    let _ = std::fs::remove_file(&tmp_path);

    let output = output.map_err(|e| format!("curl execution error: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if stderr.is_empty() {
            "Network error while posting to Discord.".into()
        } else {
            stderr
        });
    }

    let stdout = output.stdout;
    let split = stdout
        .iter()
        .rposition(|&b| b == b'\n')
        .ok_or_else(|| "Unexpected curl output.".to_owned())?;
    let body = stdout[..split].to_vec();
    let code_str = std::str::from_utf8(&stdout[split + 1..])
        .unwrap_or("")
        .trim();
    let status = code_str
        .parse::<u16>()
        .map_err(|_| format!("Invalid HTTP status: {code_str}"))?;
    Ok((status, body))
}

fn fetch_existing_original_ids(
    token: &str,
    channel_id: &str,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<HashSet<String>, String> {
    let mut existing = HashSet::new();
    let mut before: Option<String> = None;
    for page in 0..200 {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            break;
        }
        let url = match &before {
            Some(id) => format!(
                "{DISCORD_API_BASE}/channels/{channel_id}/messages?limit=100&before={id}"
            ),
            None => format!("{DISCORD_API_BASE}/channels/{channel_id}/messages?limit=100"),
        };
        let messages = fetch_messages(token, &url)?;
        if messages.is_empty() {
            break;
        }
        let oldest = messages
            .iter()
            .map(|m| m.id.as_str())
            .min_by(|a, b| snowflake_cmp(a, b))
            .map(str::to_owned);
        for msg in &messages {
            for emb in &msg.embeds {
                if let Some(footer) = &emb.footer {
                    if let Some(oid) = extract_original_id(&footer.text) {
                        existing.insert(oid);
                    }
                }
            }
        }
        if messages.len() < 100 || oldest == before {
            break;
        }
        before = oldest;
        if page > 0 {
            thread::sleep(Duration::from_millis(250));
        }
    }
    Ok(existing)
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_har_repost(
    token: String,
    channel_id: String,
    har_path: String,
    roblox_user: String,
    before_date: String,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    tx: Sender<HarImportEvent>,
    ctx: eframe::egui::Context,
) {
    thread::spawn(move || {
        let res = run_har_repost(
            &token,
            &channel_id,
            &har_path,
            &roblox_user,
            &before_date,
            &cancel,
            &tx,
            &ctx,
        );
        if let Err(err) = res {
            let _ = tx.send(HarImportEvent::Error(err));
            ctx.request_repaint();
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn run_har_repost(
    token: &str,
    channel_id: &str,
    har_path: &str,
    roblox_user: &str,
    before_date: &str,
    cancel: &std::sync::atomic::AtomicBool,
    tx: &Sender<HarImportEvent>,
    ctx: &eframe::egui::Context,
) -> Result<(), String> {
    let token = token.trim();
    let channel_id = channel_id.trim();
    if token.is_empty() {
        return Err("Discord bot token is empty.".into());
    }
    if channel_id.is_empty() || !channel_id.chars().all(|c| c.is_ascii_digit()) {
        return Err("Discord #old-tracks Channel ID must be numeric.".into());
    }

    let _ = tx.send(HarImportEvent::Status("Reading .har file…".into()));
    ctx.request_repaint();
    let (_, tracks) = parse_har_tracks(har_path, roblox_user, before_date)?;
    if tracks.is_empty() {
        return Err("No matching tracks found in this .har file.".into());
    }

    let _ = tx.send(HarImportEvent::Status(
        "Scanning #old-tracks channel to skip duplicates…".into(),
    ));
    ctx.request_repaint();
    let existing = fetch_existing_original_ids(token, channel_id, cancel)?;

    let original_count = tracks.len();
    let to_post: Vec<HarTrack> = tracks
        .into_iter()
        .filter(|t| !existing.contains(&t.id))
        .collect();
    let skipped = original_count.saturating_sub(to_post.len());
    let total = to_post.len();
    if total == 0 {
        let _ = tx.send(HarImportEvent::Finished {
            sent: 0,
            skipped,
            cancelled: false,
        });
        ctx.request_repaint();
        return Ok(());
    }

    let post_url = format!("{DISCORD_API_BASE}/channels/{channel_id}/messages");
    let mut sent = 0usize;
    let mut cancelled = false;

    for track in &to_post {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            cancelled = true;
            break;
        }
        let body = serde_json::json!({ "embeds": build_repost_embeds(track) }).to_string();
        let mut posted = false;
        for attempt in 0..5 {
            let (status, resp_body) = curl_discord_post(token, &post_url, &body)?;
            if status == 200 || status == 201 {
                posted = true;
                break;
            }
            if status == 429 && attempt < 4 {
                let wait = serde_json::from_slice::<DiscordErrorBody>(&resp_body)
                    .ok()
                    .and_then(|b| b.retry_after)
                    .unwrap_or(2.0)
                    .clamp(0.5, 15.0)
                    + 0.2;
                thread::sleep(Duration::from_secs_f64(wait));
                continue;
            }
            if status >= 500 && attempt < 4 {
                thread::sleep(Duration::from_secs(2));
                continue;
            }
            let detail = serde_json::from_slice::<DiscordErrorBody>(&resp_body)
                .ok()
                .and_then(|b| b.message)
                .unwrap_or_else(|| String::from_utf8_lossy(&resp_body).trim().to_owned());
            return Err(match status {
                401 => "Discord 401: Invalid bot token.".into(),
                403 => format!(
                    "Discord 403: Bot missing Send Messages / Embed Links permission. {detail}"
                ),
                404 => "Discord 404: Channel not found (check Channel ID).".into(),
                _ => format!("Discord HTTP {status}: {detail}"),
            });
        }
        if !posted {
            return Err(format!("Rate-limited after retries on track {}", track.id));
        }

        sent += 1;
        let _ = tx.send(HarImportEvent::Progress {
            sent,
            total,
            skipped,
            last_label: track.summary.clone(),
        });
        ctx.request_repaint();
        thread::sleep(Duration::from_millis(450));
    }

    let _ = tx.send(HarImportEvent::Finished {
        sent,
        skipped,
        cancelled,
    });
    ctx.request_repaint();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ore(name: &str, world: &str, layer: &str) -> Ore {
        Ore {
            name: name.into(),
            world: world.into(),
            layer: layer.into(),
            ..Default::default()
        }
    }

    #[test]
    fn parses_normal_embed_with_fields() {
        let fields = vec![
            DiscordEmbedField {
                name: "Rarity".into(),
                value: "1/26,666,666".into(),
            },
            DiscordEmbedField {
                name: "Blocks Mined".into(),
                value: "1,706,937,343".into(),
            },
            DiscordEmbedField {
                name: "Event".into(),
                value: "Polaris".into(),
            },
            DiscordEmbedField {
                name: "Loadout".into(),
                value: "Benthic Bloom, Deconstructor, SGR_A-Catalyst".into(),
            },
        ];
        let parsed = parse_embed_parts(
            Some("**gregosinges** has found **Vlasovale**"),
            Some("Lucernia"),
            &fields,
        )
        .unwrap();
        assert_eq!(parsed.player, "gregosinges");
        assert_eq!(parsed.raw_ore, "Vlasovale");
        assert_eq!(parsed.variant, Variant::Normal);
        assert_eq!(parsed.world_hint.as_deref(), Some("Lucernia"));
        assert_eq!(parsed.rarity_value, Some(26_666_666.0));
        assert_eq!(parsed.blocks_mined, Some(1_706_937_343));
        assert_eq!(parsed.event, "Polaris");
        assert_eq!(
            parsed.loadout,
            "Benthic Bloom, Deconstructor, SGR_A-Catalyst"
        );
    }

    #[test]
    fn parses_ionized_embed_in_description() {
        let parsed = parse_embed_parts(
            None,
            Some("### **gregosinges** has found an ionized **Lucifyx**\nAesteria"),
            &[],
        )
        .unwrap();
        assert_eq!(parsed.player, "gregosinges");
        assert_eq!(parsed.raw_ore, "an ionized Lucifyx");
        assert_eq!(parsed.variant, Variant::Ionized);
        assert_eq!(parsed.world_hint.as_deref(), Some("Aesteria"));
    }

    #[test]
    fn matches_variants_and_disambiguates_world() {
        let ores = vec![
            ore("Vlasovale", "Lucernia", "Layer 1"),
            ore("Lucifyx", "Aesteria", "Layer 2"),
            ore("Lucifyx", "World 1", "Layer 1"),
            ore("Prismarine", "World 2", "Abyss"),
        ];
        let keys = |raw: &str, hint: Option<&str>| -> Vec<String> {
            match_ores(&ores, raw, hint)
                .into_iter()
                .map(|o| completion_key(&o.world, &o.name))
                .collect()
        };
        assert_eq!(
            keys("Vlasovale", Some("Lucernia")),
            vec!["lucernia::vlasovale"]
        );
        assert_eq!(
            keys("an ionized Lucifyx", Some("Aesteria")),
            vec!["aesteria::lucifyx"]
        );
        assert_eq!(
            keys("a spectral Prismarine", Some("World 2")),
            vec!["world 2::prismarine"]
        );
        assert_eq!(detect_variant("a spectral Prismarine"), Variant::Spectral);
    }
}
