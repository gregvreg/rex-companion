//! Synchronisation automatique de la collection depuis un salon Discord tracker.

use crate::{completion_key, Ore};
use serde::Deserialize;
use std::{
    collections::HashSet,
    io::Write,
    process::{Command, Stdio},
    sync::mpsc::Sender,
    thread,
    time::Duration,
};

const DISCORD_API_BASE: &str = "https://discord.com/api/v10";
const MAX_HISTORY_PAGES: usize = 100;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SyncMode {
    Incremental,
    FullHistory,
}

#[derive(Clone, Debug)]
pub struct DiscordConfig {
    pub token: String,
    pub channel_id: String,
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
        newest_message_id: Option<String>,
    },
    Error(String),
}

#[derive(Deserialize)]
struct DiscordMessage {
    id: String,
    #[serde(default)]
    embeds: Vec<DiscordEmbed>,
}

#[derive(Deserialize)]
struct DiscordEmbed {
    title: Option<String>,
    description: Option<String>,
}

#[derive(Deserialize)]
struct DiscordErrorBody {
    message: Option<String>,
    retry_after: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedFind {
    pub player: String,
    pub raw_ore: String,
    pub world_hint: Option<String>,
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
    if token.is_empty() {
        return Err("Discord bot token is empty.".into());
    }
    if channel_id.is_empty() || !channel_id.chars().all(|c| c.is_ascii_digit()) {
        return Err("Discord channel ID must be numeric.".into());
    }
    let player_filter = config.player_name.trim().to_lowercase();

    let mut matched_keys: HashSet<String> = HashSet::new();
    let mut scanned = 0usize;
    let mut newest_id: Option<String> = None;

    let mut process_batch = |messages: &[DiscordMessage]| -> (usize, usize) {
        for msg in messages {
            if newest_id
                .as_deref()
                .map_or(true, |cur| snowflake_gt(&msg.id, cur))
            {
                newest_id = Some(msg.id.clone());
            }
            for embed in &msg.embeds {
                let Some(found) =
                    parse_embed_find(embed.title.as_deref(), embed.description.as_deref())
                else {
                    continue;
                };
                if !player_filter.is_empty() && found.player.to_lowercase() != player_filter {
                    continue;
                }
                for key in match_ore_keys(ores, &found.raw_ore, found.world_hint.as_deref()) {
                    matched_keys.insert(key);
                }
            }
        }
        scanned += messages.len();
        (scanned, matched_keys.len())
    };

    match mode {
        SyncMode::Incremental => {
            if config.last_message_id.trim().is_empty() {
                let url = format!("{DISCORD_API_BASE}/channels/{channel_id}/messages?limit=100");
                let messages = fetch_messages(token, &url)?;
                process_batch(&messages);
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
                    let (cur_scanned, cur_matched) = process_batch(&messages);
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
            let mut before: Option<String> = None;
            for page in 0..MAX_HISTORY_PAGES {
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
                let oldest_in_batch = messages
                    .iter()
                    .map(|m| m.id.as_str())
                    .min_by(|a, b| snowflake_cmp(a, b))
                    .map(str::to_owned);
                let (cur_scanned, cur_matched) = process_batch(&messages);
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
        }
    }

    let mut keys: Vec<String> = matched_keys.into_iter().collect();
    keys.sort();
    let _ = tx.send(DiscordEvent::Finished {
        mode,
        scanned,
        keys,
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
    let mut child = Command::new("curl")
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

fn snowflake_cmp(a: &str, b: &str) -> std::cmp::Ordering {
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

pub fn parse_embed_find(title: Option<&str>, description: Option<&str>) -> Option<ParsedFind> {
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
        let world_hint = lines.get(idx + 1).cloned();
        return Some(ParsedFind {
            player,
            raw_ore,
            world_hint,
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

pub fn match_ore_keys(ores: &[Ore], raw_ore: &str, world_hint: Option<&str>) -> Vec<String> {
    for candidate in ore_name_candidates(raw_ore) {
        let matches: Vec<&Ore> = ores
            .iter()
            .filter(|o| o.name.eq_ignore_ascii_case(&candidate))
            .collect();
        if matches.is_empty() {
            continue;
        }
        if let Some(hint) = world_hint.map(str::trim).filter(|s| !s.is_empty()) {
            let by_world: Vec<String> = dedup_keys(
                matches
                    .iter()
                    .filter(|o| o.world.eq_ignore_ascii_case(hint))
                    .map(|o| completion_key(&o.world, &o.name)),
            );
            if !by_world.is_empty() {
                return by_world;
            }
            let by_layer: Vec<String> = dedup_keys(
                matches
                    .iter()
                    .filter(|o| o.layer.eq_ignore_ascii_case(hint))
                    .map(|o| completion_key(&o.world, &o.name)),
            );
            if !by_layer.is_empty() {
                return by_layer;
            }
        }
        return dedup_keys(matches.iter().map(|o| completion_key(&o.world, &o.name)));
    }
    Vec::new()
}

fn dedup_keys(iter: impl Iterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for k in iter {
        if seen.insert(k.clone()) {
            out.push(k);
        }
    }
    out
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
    fn parses_normal_embed() {
        let parsed = parse_embed_find(
            Some("**gregosinges** has found **Vlasovale**"),
            Some("Lucernia"),
        )
        .unwrap();
        assert_eq!(parsed.player, "gregosinges");
        assert_eq!(parsed.raw_ore, "Vlasovale");
        assert_eq!(parsed.world_hint.as_deref(), Some("Lucernia"));
    }

    #[test]
    fn parses_ionized_embed_in_description() {
        let parsed = parse_embed_find(
            None,
            Some("### **gregosinges** has found an ionized **Lucifyx**\nAesteria"),
        )
        .unwrap();
        assert_eq!(parsed.player, "gregosinges");
        assert_eq!(parsed.raw_ore, "an ionized Lucifyx");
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
        assert_eq!(
            match_ore_keys(&ores, "Vlasovale", Some("Lucernia")),
            vec!["lucernia::vlasovale"]
        );
        assert_eq!(
            match_ore_keys(&ores, "an ionized Lucifyx", Some("Aesteria")),
            vec!["aesteria::lucifyx"]
        );
        assert_eq!(
            match_ore_keys(&ores, "a spectral Prismarine", Some("World 2")),
            vec!["world 2::prismarine"]
        );
    }
}
