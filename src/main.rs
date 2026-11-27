use calamine::{open_workbook_auto, Data, Reader};
use eframe::egui;
use rand::{seq::SliceRandom, Rng};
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

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
struct Ore {
    name: String,
    world: String,
    layer: String,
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
struct GameData {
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
}
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Save {
    workbook: String,
    modified: u64,
    bytes: u64,
    inventory: HashMap<String, u64>,
    drops: Vec<String>,
    rolls: u64,
    records: HashMap<String, u64>,
    completed: HashSet<String>,
    wiki_pages: HashMap<String, String>,
    custom_images: HashMap<String, String>,
    encyclopedia_search: String,
    encyclopedia_world: String,
    encyclopedia_tier: String,
    encyclopedia_only_events: bool,
    encyclopedia_sort: String,
}
#[derive(PartialEq, Clone, Copy)]
enum Page {
    Encyclopedia,
    Completionist,
    Profile,
    Games,
    Inventory,
    Settings,
}
#[derive(PartialEq, Clone, Copy)]
enum Game {
    Quiz,
    Higher,
    Mining,
}
struct App {
    data: GameData,
    save: Save,
    save_path: PathBuf,
    page: Page,
    game: Game,
    selected: usize,
    search: String,
    world: String,
    tier: String,
    only_events: bool,
    sort: String,
    quiz_mode: usize,
    quiz_idx: usize,
    quiz_options: Vec<usize>,
    streak: u64,
    higher_streak: u64,
    answer: String,
    note: String,
    left: usize,
    right: usize,
    revealed: bool,
    luck: u32,
    batch: u32,
    auto: bool,
    inv_sort: String,
    confirm_inventory: bool,
    confirm_records: bool,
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
    custom_links_visible: bool,
}

struct DecodedImageFrame {
    size: [usize; 2],
    rgba: Vec<u8>,
    delay: Duration,
}

const FANDOM_API: &str = "https://rex-reincarnated.fandom.com/api.php";

fn curl_bytes(url: &str) -> Result<Vec<u8>, String> {
    curl_bytes_with_referer(url, "https://rex-reincarnated.fandom.com/")
}

fn curl_bytes_with_referer(url: &str, referer: &str) -> Result<Vec<u8>, String> {
    let output = std::process::Command::new("curl")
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
        .map_err(|e| format!("curl indisponible : {e}"))?;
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
        .map_err(|e| format!("Téléchargement de l’image Fandom : {e}"))?;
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
        .map_err(|e| format!("Image illisible : {e}"))?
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
    .ok_or_else(|| "Le lien doit être une page du wiki REx: Reincarnated".to_owned())?;
    let encoded = path.split(['?', '#']).next().unwrap_or_default();
    if encoded.is_empty() {
        return Err("Le lien ne contient pas de titre de page".into());
    }
    let mut decoded = Vec::new();
    let mut bytes = encoded.as_bytes().iter().copied();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let a = bytes.next().ok_or("Lien wiki mal encodé")?;
            let b = bytes.next().ok_or("Lien wiki mal encodé")?;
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
                &curl_bytes(&api).map_err(|e| format!("Recherche du fichier GIF Fandom : {e}"))?,
            )
            .map_err(|e| format!("Réponse imageinfo invalide : {e}"))?;
            let file_url = response["query"]["pages"]
                .as_object()
                .and_then(|pages| pages.values().next())
                .and_then(|page| page["imageinfo"].as_array())
                .and_then(|images| images.first())
                .and_then(|image| image["url"].as_str())
                .ok_or_else(|| format!("Fichier introuvable sur le wiki : {file}"))?;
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
        .map_err(|e| format!("Réponse de recherche Fandom invalide : {e}"))?;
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
                .map_err(|e| format!("Image principale Fandom « {page} » : {e}"))?;
            let response: serde_json::Value = serde_json::from_slice(&body)
                .map_err(|e| format!("Réponse image principale invalide : {e}"))?;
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
    let file = file.ok_or_else(|| format!("Image de l’infobox absente pour « {name} »"))?;
    let api = format!(
        "{FANDOM_API}?action=query&format=json&prop=imageinfo&iiprop=url&titles={}",
        url_encode(&file)
    );
    let response: serde_json::Value = serde_json::from_slice(
        &curl_bytes(&api).map_err(|e| format!("Métadonnées de l’image Fandom : {e}"))?,
    )
    .map_err(|e| format!("Métadonnées Fandom invalides : {e}"))?;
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
    "Événement".into()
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
const USER_XLSX_DIR: &str = "/home/greg/Documents/Rex/rex-table/xlsx";

fn parse(path: &Path) -> Result<GameData, String> {
    let mut wb = open_workbook_auto(path).map_err(|e| e.to_string())?;
    let mut out = GameData {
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
                let cave = cave_col.map(|i| cell(data_row, i)).unwrap_or_default();
                let location = match (layer.is_empty(), cave.is_empty()) {
                    (true, true) => String::new(),
                    (false, true) => layer,
                    (true, false) => cave,
                    (false, false) => format!("{layer} · {cave}"),
                };
                canonical.ores.push(Ore {
                    name,
                    world,
                    layer: location,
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
                    layer: "Événement".into(),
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
fn discover(save: &Save) -> Option<PathBuf> {
    if let Some(path) = workbook_arg().filter(|p| p.is_file()) {
        return Some(path);
    }
    let newest_in = |dir: &Path| -> Option<PathBuf> {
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
    };
    newest_in(Path::new(USER_XLSX_DIR))
        .or_else(|| {
            let p = PathBuf::from(&save.workbook);
            p.is_file().then_some(p)
        })
        .or_else(|| newest_in(&config_dir()))
        .or_else(|| newest_in(&dirs::download_dir().unwrap_or_default()))
}
impl App {
    fn new() -> Self {
        let dir = config_dir();
        let _ = fs::create_dir_all(&dir);
        let sp = dir.join("save.json");
        let cp = dir.join("data-cache.json");
        let mut save = fs::read(&sp)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let mut data = GameData::default();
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
                    if data.ores.is_empty() {
                        if let Ok(d) = parse(&p) {
                            data = d;
                            if let Ok(b) = serde_json::to_vec(&data) {
                                let _ = fs::write(&cp, b);
                            }
                        }
                    }
                } else if let Ok(d) = parse(&p) {
                    data = d;
                    save.workbook = p.display().to_string();
                    save.modified = mt;
                    save.bytes = m.len();
                    if let Ok(b) = serde_json::to_vec(&data) {
                        let _ = fs::write(&cp, b);
                    }
                }
            }
        }
        let n = data.ores.len();
        let search = save.encyclopedia_search.clone();
        let world = if worlds(&data).contains(&save.encyclopedia_world) {
            save.encyclopedia_world.clone()
        } else {
            "Tous".into()
        };
        let tier = if save.encyclopedia_tier.is_empty()
            || tier_names(&data).contains(&save.encyclopedia_tier)
        {
            if save.encyclopedia_tier.is_empty() {
                "Tous".into()
            } else {
                save.encyclopedia_tier.clone()
            }
        } else {
            "Tous".into()
        };
        let only_events = save.encyclopedia_only_events;
        let sort = if ["Rareté ↑", "Rareté ↓", "A → Z"].contains(&save.encyclopedia_sort.as_str())
        {
            save.encyclopedia_sort.clone()
        } else {
            "Rareté ↓".into()
        };
        let (image_tx, image_rx) = mpsc::channel();
        let (decoded_tx, decoded_rx) = mpsc::channel();
        let image_inflight = Arc::new(Mutex::new(HashSet::new()));
        let mut a = Self {
            data,
            save,
            save_path: sp,
            page: Page::Encyclopedia,
            game: Game::Quiz,
            selected: 0,
            search,
            world,
            tier,
            only_events,
            sort,
            quiz_mode: 0,
            quiz_idx: 0,
            quiz_options: vec![],
            streak: 0,
            higher_streak: 0,
            answer: String::new(),
            note: String::new(),
            left: 0,
            right: n.saturating_sub(1),
            revealed: false,
            luck: 1,
            batch: 1,
            auto: false,
            inv_sort: "Quantité".into(),
            confirm_inventory: false,
            confirm_records: false,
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
            custom_links_visible: false,
        };
        a.next_quiz();
        a.persist();
        a
    }
    fn persist(&self) {
        if let Ok(b) = serde_json::to_vec_pretty(&self.save) {
            let _ = fs::write(&self.save_path, b);
        }
    }
    fn next_quiz(&mut self) {
        let eligible: Vec<usize> = self
            .data
            .ores
            .iter()
            .enumerate()
            .filter(|(_, o)| !o.spawn.is_empty())
            .map(|(i, _)| i)
            .collect();
        if eligible.is_empty() {
            return;
        }
        let mut rng = rand::thread_rng();
        self.quiz_idx = *eligible.choose(&mut rng).unwrap();
        let distractors: Vec<usize> = eligible
            .iter()
            .copied()
            .filter(|i| *i != self.quiz_idx)
            .collect();
        self.quiz_options = distractors
            .choose_multiple(&mut rng, 3.min(distractors.len()))
            .copied()
            .chain([self.quiz_idx])
            .collect();
        self.quiz_options.shuffle(&mut rng);
        self.answer.clear();
    }
    fn mine(&mut self) {
        let list: Vec<usize> = self
            .data
            .ores
            .iter()
            .enumerate()
            .filter(|(_, o)| self.world == "Tous" || o.world == self.world)
            .map(|(i, _)| i)
            .collect();
        if list.is_empty() {
            return;
        }
        let mut rng = rand::thread_rng();
        let mut last_drop = String::new();
        let mut rare_alert: Option<String> = None;
        for _ in 0..self.batch {
            let weights: Vec<f64> = list
                .iter()
                .map(|i| {
                    let base = self.data.ores[*i].rarity.max(1.0);
                    1.0 / (1.0 + (base - 1.0) / self.luck as f64)
                })
                .collect();
            let sum: f64 = weights.iter().sum();
            let mut roll = rng.gen::<f64>() * sum;
            let mut pick = list[0];
            for (i, w) in list.iter().zip(weights) {
                roll -= w;
                if roll <= 0.0 {
                    pick = *i;
                    break;
                }
            }
            let o = &self.data.ores[pick];
            last_drop = format!("{} — {}", o.name, Self::rarity(o.rarity));
            *self.save.inventory.entry(o.name.clone()).or_default() += 1;
            self.save.rolls += 1;
            if o.rarity >= 10_000.0 || !o.event.is_empty() {
                rare_alert = Some(o.name.clone());
                self.save.drops.insert(
                    0,
                    format!(
                        "{} — {}{}",
                        o.name,
                        Self::rarity(o.rarity),
                        if o.event.is_empty() {
                            String::new()
                        } else {
                            format!(" · {}", o.event)
                        }
                    ),
                );
                self.save.drops.truncate(20);
            }
        }
        self.note = if let Some(name) = rare_alert {
            format!("✦ Drop rare : {name} · dernier tirage : {last_drop}")
        } else {
            format!("Dernier tirage : {last_drop}")
        };
        self.persist();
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
    fn ui(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("nav")
            .exact_width(205.)
            .frame(
                egui::Frame::side_top_panel(&ctx.style()).fill(egui::Color32::from_rgb(25, 27, 32)),
            )
            .show(ctx, |ui| {
                ui.add_space(14.);
                ui.heading("REx Companion");
                ui.label("Reincarnated");
                ui.add_space(26.);
                for (p, t) in [
                    (Page::Encyclopedia, "Encyclopédie"),
                    (Page::Completionist, "Completionist"),
                    (Page::Profile, "Profil & badges"),
                    (Page::Games, "Mini-jeux"),
                    (Page::Inventory, "Inventaire & Stats"),
                    (Page::Settings, "Paramètres"),
                ] {
                    if ui.selectable_label(self.page == p, t).clicked() {
                        self.page = p
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label(format!("{} minerais chargés", self.data.ores.len()));
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.);
            match self.page {
                Page::Encyclopedia => self.encyclopedia(ui),
                Page::Completionist => self.completionist(ui),
                Page::Profile => self.profile(ui),
                Page::Games => self.games(ui),
                Page::Inventory => self.inventory(ui),
                Page::Settings => self.settings(ui),
            }
        });
        if self.confirm_inventory {
            egui::Window::new("Confirmer la réinitialisation")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("Supprimer l’inventaire, les tirages et l’historique des drops ?");
                    ui.horizontal(|ui| {
                        if ui.button("Confirmer").clicked() {
                            self.save.inventory.clear();
                            self.save.drops.clear();
                            self.save.rolls = 0;
                            self.confirm_inventory = false;
                            self.persist();
                        }
                        if ui.button("Annuler").clicked() {
                            self.confirm_inventory = false;
                        }
                    });
                });
        }
        if self.confirm_records {
            egui::Window::new("Confirmer la réinitialisation des records")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("Supprimer tous les records des mini-jeux ?");
                    ui.horizontal(|ui| {
                        if ui.button("Confirmer").clicked() {
                            self.save.records.clear();
                            self.confirm_records = false;
                            self.persist();
                        }
                        if ui.button("Annuler").clicked() {
                            self.confirm_records = false;
                        }
                    });
                });
        }
        if self.auto && self.page == Page::Games && self.game == Game::Mining {
            self.mine();
            ctx.request_repaint_after(std::time::Duration::from_millis(240));
        }
    }
    fn encyclopedia(&mut self, ui: &mut egui::Ui) {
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
                ui.ctx(),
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
            let ctx = ui.ctx().clone();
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
                    self.image_texture = Some(ui.ctx().load_texture(
                        format!("block-{name}"),
                        image,
                        Default::default(),
                    ));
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
                ui.ctx(),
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
            ui.ctx().request_repaint_after(
                self.image_deadline
                    .saturating_duration_since(Instant::now())
                    .max(Duration::from_millis(10)),
            );
        }
        ui.heading("Encyclopédie des minerais");
        ui.horizontal(|ui| {
            ui.label("Recherche");
            ui.text_edit_singleline(&mut self.search);
            egui::ComboBox::from_label("Monde")
                .selected_text(&self.world)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.world, "Tous".into(), "Tous");
                    for w in worlds(&self.data) {
                        ui.selectable_value(&mut self.world, w.clone(), w);
                    }
                });
            egui::ComboBox::from_label("Tier")
                .selected_text(&self.tier)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.tier, "Tous".into(), "Tous");
                    for t in tier_names(&self.data) {
                        ui.selectable_value(&mut self.tier, t.clone(), t);
                    }
                });
            egui::ComboBox::from_label("Tri")
                .selected_text(&self.sort)
                .show_ui(ui, |ui| {
                    for s in ["Rareté ↑", "Rareté ↓", "A → Z"] {
                        ui.selectable_value(&mut self.sort, s.into(), s);
                    }
                });
            ui.checkbox(&mut self.only_events, "Événement");
        });
        ui.separator();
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
        let mut rare_first = ids.clone();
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
                    ui.ctx(),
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
                        ui.ctx(),
                        &self.image_tx,
                        &self.image_inflight,
                    );
                }
            }
        }
        let mut apply_wiki_url = false;
        let mut apply_custom_image = false;
        ui.columns(2, |c| {
            egui::ScrollArea::vertical().show_rows(&mut c[0], 24.0, ids.len(), |ui, range| {
                for row in range {
                    let i = ids[row];
                    let o = &self.data.ores[i];
                    ui.horizontal(|ui| {
                        let label = displayed_tier(o);
                        if !label.is_empty() {
                            ui.colored_label(tier_color(label), label);
                        }
                        if ui
                            .selectable_label(
                                self.selected == i,
                                format!("{}   {}", o.name, Self::rarity(o.rarity)),
                            )
                            .clicked()
                        {
                            self.selected = i;
                        }
                    });
                }
            });
            if let Some(o) = self.data.ores.get(self.selected) {
                c[1].horizontal(|ui| {
                    ui.heading(&o.name);
                    if ui
                        .small_button("🔗")
                        .on_hover_text("Afficher ou masquer les liens personnalisés")
                        .clicked()
                    {
                        self.custom_links_visible = !self.custom_links_visible;
                    }
                });
                if let Some(texture) = &self.image_texture {
                    c[1].add(egui::Image::new(texture).max_size(egui::vec2(320.0, 240.0)));
                } else if !self.image_status.is_empty() {
                    c[1].weak(&self.image_status);
                }
                if self.custom_links_visible {
                    c[1].label("Page wiki personnalisée :");
                    c[1].horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.wiki_url_input)
                                .desired_width(260.0)
                                .hint_text("https://rex-reincarnated.fandom.com/wiki/…"),
                        );
                        if ui.button("Appliquer").clicked() {
                            apply_wiki_url = true;
                        }
                    });
                    c[1].label("URL directe de l’image (PNG, WebP ou GIF) :");
                    c[1].horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.custom_image_input)
                                .desired_width(260.0)
                                .hint_text("https://…/image.gif"),
                        );
                        if ui.button("Appliquer").clicked() {
                            apply_custom_image = true;
                        }
                    });
                    if !self.wiki_url_error.is_empty() {
                        c[1].colored_label(egui::Color32::LIGHT_RED, &self.wiki_url_error);
                    }
                }
                c[1].label(format!("{} · {} · {}", o.world, o.layer, displayed_tier(o)));
                c[1].label(format!("Rareté de base : {}", Self::rarity(o.rarity)));
                c[1].label(format!(
                    "Ionized : {}",
                    ionized_rarity(o).map(Self::rarity).unwrap_or("—".into())
                ));
                c[1].label(format!(
                    "Spectral : {}",
                    spectral_rarity(o).map(Self::rarity).unwrap_or("—".into())
                ));
                if !o.spawn.is_empty() {
                    c[1].separator();
                    c[1].strong(format!("Événement : {}", o.event));
                    c[1].label(&o.spawn);
                    if c[1].button("Copier le message").clicked() {
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            let _ = cb.set_text(o.spawn.clone());
                        }
                    }
                }
                if let Some(e) = self.data.events.iter().find(|e| e.name == o.event) {
                    c[1].label(format!(
                        "Durée {} · Taux {} · Rareté {}",
                        e.duration, e.rate, e.rarity
                    ));
                    c[1].label(&e.effects);
                }
            }
        });
        if apply_wiki_url {
            let selected_name = self
                .data
                .ores
                .get(self.selected)
                .map(|ore| ore.name.clone());
            if let Some(name) = selected_name {
                let value = self.wiki_url_input.trim().to_owned();
                if value.is_empty() {
                    self.save.wiki_pages.remove(&name);
                    self.wiki_url_error.clear();
                } else if wiki_title_from_url(&value).is_ok() {
                    self.save.wiki_pages.insert(name, value.clone());
                    self.wiki_url_input = value;
                    self.wiki_url_error.clear();
                } else {
                    self.wiki_url_error = "Colle le lien d’une page de ce wiki Fandom.".into();
                }
                if self.wiki_url_error.is_empty() {
                    self.persist();
                    self.image_name.clear();
                    self.image_source.clear();
                    self.image_custom_source.clear();
                    self.image_frames.clear();
                    self.image_texture = None;
                }
            }
        }
        if apply_custom_image {
            let selected_name = self
                .data
                .ores
                .get(self.selected)
                .map(|ore| ore.name.clone());
            if let Some(name) = selected_name {
                let value = self.custom_image_input.trim().to_owned();
                if value.is_empty() {
                    self.save.custom_images.remove(&name);
                    self.wiki_url_error.clear();
                } else if valid_image_url(&value) {
                    self.save.custom_images.insert(name, value.clone());
                    self.custom_image_input = value;
                    self.wiki_url_error.clear();
                } else {
                    self.wiki_url_error =
                        "L’URL d’image doit commencer par http:// ou https://".into();
                }
                if self.wiki_url_error.is_empty() {
                    self.persist();
                    self.image_name.clear();
                    self.image_source.clear();
                    self.image_custom_source.clear();
                    self.image_frames.clear();
                    self.image_texture = None;
                }
            }
        }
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
    fn games(&mut self, ui: &mut egui::Ui) {
        ui.heading("Mini-jeux");
        ui.horizontal(|ui| {
            for (g, s) in [
                (Game::Quiz, "Devine le bloc"),
                (Game::Higher, "Plus ou Moins"),
                (Game::Mining, "Simulateur de minage"),
            ] {
                if ui.selectable_label(self.game == g, s).clicked() {
                    self.game = g;
                }
            }
        });
        ui.separator();
        match self.game {
            Game::Quiz => {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.quiz_mode, 0, "QCM");
                    ui.selectable_value(&mut self.quiz_mode, 1, "Saisie libre");
                    ui.label(format!(
                        "Série : {} · Record : {}",
                        self.streak,
                        self.save
                            .records
                            .get(if self.quiz_mode == 0 { "qcm" } else { "libre" })
                            .unwrap_or(&0)
                    ));
                });
                if let Some(o) = self.data.ores.get(self.quiz_idx) {
                    ui.add_space(15.);
                    ui.label("À quel minerai correspond ce message ?");
                    ui.group(|ui| {
                        ui.label(&o.spawn);
                    });
                    if self.quiz_mode == 0 {
                        let opts = self.quiz_options.clone();
                        for chunk in opts.chunks(2) {
                            ui.horizontal(|ui| {
                                for i in chunk {
                                    if let Some(x) = self.data.ores.get(*i) {
                                        if ui.button(&x.name).clicked() {
                                            self.quiz_answer(*i)
                                        }
                                    }
                                }
                            });
                        }
                    } else {
                        ui.text_edit_singleline(&mut self.answer);
                        egui::ScrollArea::vertical()
                            .max_height(125.)
                            .show(ui, |ui| {
                                let q = self.answer.to_lowercase();
                                let suggestions: Vec<(usize, String)> = self
                                    .data
                                    .ores
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, x)| {
                                        !q.is_empty() && x.name.to_lowercase().contains(&q)
                                    })
                                    .take(8)
                                    .map(|(i, x)| (i, x.name.clone()))
                                    .collect();
                                for (i, name) in suggestions {
                                    if ui.button(name).clicked() {
                                        self.quiz_answer(i)
                                    }
                                }
                            });
                        if ui.button("Valider").clicked() {
                            if let Some(i) = self
                                .data
                                .ores
                                .iter()
                                .position(|x| x.name.eq_ignore_ascii_case(&self.answer))
                            {
                                self.quiz_answer(i)
                            }
                        }
                    }
                }
                ui.label(&self.note);
            }
            Game::Higher => {
                if self.data.ores.len() < 2 {
                    return;
                }
                ui.label(format!(
                    "Record : {}",
                    self.save.records.get("higher").unwrap_or(&0)
                ));
                let a = &self.data.ores[self.left];
                let b = &self.data.ores[self.right];
                ui.horizontal(|ui| {
                    ui.group(|ui| {
                        ui.heading(&a.name);
                        ui.label(Self::rarity(a.rarity));
                    });
                    ui.heading("VS");
                    ui.group(|ui| {
                        ui.heading(&b.name);
                        ui.label(if self.revealed {
                            Self::rarity(b.rarity)
                        } else {
                            "?".into()
                        });
                    });
                });
                if !self.revealed {
                    ui.horizontal(|ui| {
                        if ui.button("Celui de droite est plus rare").clicked() {
                            self.higher(true)
                        }
                        if ui.button("Celui de gauche est plus rare").clicked() {
                            self.higher(false)
                        }
                    });
                } else if ui.button("Manche suivante").clicked() {
                    self.left = self.right;
                    self.right = rand::thread_rng().gen_range(0..self.data.ores.len());
                    self.revealed = false
                }
                ui.label(&self.note);
            }
            Game::Mining => {
                ui.horizontal(|ui| {
                    egui::ComboBox::from_label("Chance")
                        .selected_text(format!("{}x", self.luck))
                        .show_ui(ui, |ui| {
                            for x in [1, 2, 5, 10, 50, 250] {
                                ui.selectable_value(&mut self.luck, x, format!("{x}x"));
                            }
                        });
                    egui::ComboBox::from_label("Lot")
                        .selected_text(format!("x{}", self.batch))
                        .show_ui(ui, |ui| {
                            for x in [1, 10, 100, 500] {
                                ui.selectable_value(&mut self.batch, x, format!("x{x}"));
                            }
                        });
                    ui.checkbox(&mut self.auto, "Auto-Roll");
                    egui::ComboBox::from_label("Monde")
                        .selected_text(&self.world)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.world, "Tous".into(), "Tous");
                            for w in worlds(&self.data) {
                                ui.selectable_value(&mut self.world, w.clone(), w);
                            }
                        });
                    if ui.button("Lancer").clicked() {
                        self.mine()
                    }
                });
                ui.label(format!(
                    "Tirages : {} · Minerais uniques : {} / {}",
                    self.save.rolls,
                    self.data
                        .ores
                        .iter()
                        .filter(|o| self.save.inventory.contains_key(&o.name))
                        .count(),
                    self.data.ores.len()
                ));
                ui.label(&self.note);
                ui.label(&self.note);
                ui.heading("Drops rares récents");
                for d in &self.save.drops {
                    ui.label(d);
                }
            }
        }
    }
    fn quiz_answer(&mut self, i: usize) {
        let ok = i == self.quiz_idx;
        if ok {
            self.streak += 1
        } else {
            self.streak = 0
        }
        let key = if self.quiz_mode == 0 { "qcm" } else { "libre" };
        let r = self.save.records.entry(key.into()).or_default();
        *r = (*r).max(self.streak);
        self.note = if ok {
            "Bonne réponse !".to_owned()
        } else {
            format!("Raté : {}", self.data.ores[self.quiz_idx].name)
        }
        .into();
        self.persist();
        self.next_quiz();
    }
    fn higher(&mut self, right: bool) {
        let ok = (self.data.ores[self.right].rarity > self.data.ores[self.left].rarity) == right;
        if ok {
            self.higher_streak += 1;
            let r = self.save.records.entry("higher".into()).or_default();
            *r = (*r).max(self.higher_streak);
            self.left = self.right;
            self.right = rand::thread_rng().gen_range(0..self.data.ores.len().max(1));
            self.note = "Bonne réponse !".into()
        } else {
            self.higher_streak = 0;
            self.note = "Raté !".into()
        }
        self.revealed = true;
        self.persist()
    }
    fn completionist(&mut self, ui: &mut egui::Ui) {
        ui.heading("Completionist");
        ui.label("Coche les blocs que tu as obtenus. La progression et les badges sont sauvegardés localement.");
        ui.horizontal(|ui| {
            ui.label("Recherche");
            ui.text_edit_singleline(&mut self.search);
            egui::ComboBox::from_label("Monde")
                .selected_text(&self.world)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.world, "Tous".into(), "Tous");
                    for w in worlds(&self.data) {
                        ui.selectable_value(&mut self.world, w.clone(), w);
                    }
                });
        });
        let (done, total) = progress(&self.data.ores, &self.save.completed, None, None);
        ui.add(
            egui::ProgressBar::new(ratio(done, total))
                .text(format!("Progression globale : {done}/{total}")),
        );
        ui.horizontal_wrapped(|ui| {
            for w in worlds(&self.data) {
                let (done, total) = progress(&self.data.ores, &self.save.completed, Some(&w), None);
                ui.group(|ui| {
                    ui.strong(if total > 0 && done == total {
                        format!("🏆 {w}")
                    } else {
                        w.clone()
                    });
                    ui.label(format!("{done}/{total} blocs"));
                });
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (w, layer) in layers(&self.data, &self.world) {
                let (done, total) = progress(
                    &self.data.ores,
                    &self.save.completed,
                    Some(&w),
                    Some(&layer),
                );
                if total > 0 && done == total {
                    ui.colored_label(
                        egui::Color32::from_rgb(230, 195, 95),
                        format!("✦ {w} · {layer}"),
                    );
                }
            }
        });
        ui.separator();
        let query = self.search.to_lowercase();
        let entries: Vec<_> = completion_entries(&self.data)
            .into_iter()
            .filter(|entry| {
                (self.world == "Tous" || entry.world == self.world)
                    && (query.is_empty()
                        || format!("{} {} {}", entry.name, entry.world, entry.layers.join(" "))
                            .to_lowercase()
                            .contains(&query))
            })
            .collect();
        egui::ScrollArea::vertical().show_rows(ui, 30.0, entries.len(), |ui, range| {
            for i in range {
                let entry = &entries[i];
                let mut checked = self.save.completed.contains(&entry.key);
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut checked, &entry.name).changed() {
                        if checked {
                            self.save.completed.insert(entry.key.clone());
                        } else {
                            self.save.completed.remove(&entry.key);
                        }
                        self.persist();
                    }
                    ui.weak(format!("{} · {}", entry.world, entry.layers.join(" · ")));
                });
            }
        });
    }

    fn profile(&mut self, ui: &mut egui::Ui) {
        ui.heading("Profil & badges");
        let (done, total) = progress(&self.data.ores, &self.save.completed, None, None);
        ui.add(
            egui::ProgressBar::new(ratio(done, total))
                .text(format!("Blocs cochés : {done}/{total}")),
        );
        ui.add_space(8.0);
        for world in worlds(&self.data) {
            let (done, total) = progress(&self.data.ores, &self.save.completed, Some(&world), None);
            let completed = total > 0 && done == total;
            egui::CollapsingHeader::new(if completed {
                format!("🏆 {world} — Monde complété")
            } else {
                world.clone()
            })
            .default_open(true)
            .show(ui, |ui| {
                ui.label(format!("{done}/{total} blocs cochés"));
                for (_, layer) in layers(&self.data, &world) {
                    let (layer_done, layer_total) = progress(
                        &self.data.ores,
                        &self.save.completed,
                        Some(&world),
                        Some(&layer),
                    );
                    let badge = if layer_total > 0 && layer_done == layer_total {
                        "✦ Badge obtenu"
                    } else {
                        "Badge à compléter"
                    };
                    ui.horizontal(|ui| {
                        ui.label(format!("{layer} — {layer_done}/{layer_total}"));
                        ui.small(badge);
                    });
                }
            });
        }
    }

    fn inventory(&mut self, ui: &mut egui::Ui) {
        ui.heading("Inventaire & statistiques");
        let rarest = self
            .data
            .ores
            .iter()
            .filter(|o| self.save.inventory.contains_key(&o.name))
            .max_by(|a, b| a.rarity.total_cmp(&b.rarity))
            .map(|o| format!("{} ({})", o.name, Self::rarity(o.rarity)))
            .unwrap_or_else(|| "Aucun".into());
        let discovered = self
            .data
            .ores
            .iter()
            .filter(|o| self.save.inventory.contains_key(&o.name))
            .count();
        ui.horizontal_wrapped(|ui| {
            for (t, v) in [
                ("Tirages", self.save.rolls.to_string()),
                (
                    "Découverts",
                    format!("{} / {}", discovered, self.data.ores.len()),
                ),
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
                    "Record Plus ou Moins",
                    self.save.records.get("higher").unwrap_or(&0).to_string(),
                ),
            ] {
                ui.group(|ui| {
                    ui.weak(t);
                    ui.heading(v);
                });
            }
        });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.search);
            egui::ComboBox::from_label("Tri")
                .selected_text(&self.inv_sort)
                .show_ui(ui, |ui| {
                    for s in ["Quantité", "Rareté"] {
                        ui.selectable_value(&mut self.inv_sort, s.into(), s);
                    }
                });
        });
        let mut v: Vec<_> = self.save.inventory.iter().collect();
        v.retain(|(n, _)| n.to_lowercase().contains(&self.search.to_lowercase()));
        if self.inv_sort == "Rareté" {
            v.sort_by(|a, b| rarity_for(&self.data, b.0).total_cmp(&rarity_for(&self.data, a.0)))
        } else {
            v.sort_by(|a, b| b.1.cmp(a.1))
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (n, q) in v {
                ui.label(format!("{n}  ×{q}"));
            }
        });
    }
    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("Paramètres");
        ui.label(format!(
            "Classeur : {}",
            if self.data.source.is_empty() {
                "introuvable"
            } else {
                &self.data.source
            }
        ));
        if ui.button("Forcer le re-parsing du classeur").clicked() {
            if let Some(p) = discover(&self.save) {
                match parse(&p) {
                    Ok(d) => {
                        self.data = d;
                        if let Some(meta) = fs::metadata(&p).ok() {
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
                        self.persist();
                        self.note = "Classeur rechargé.".into()
                    }
                    Err(e) => self.note = e,
                }
            }
        }
        ui.label(&self.note);
        ui.separator();
        if ui
            .button("Réinitialiser l’inventaire et l’historique")
            .clicked()
        {
            self.confirm_inventory = true;
        }
        if ui.button("Réinitialiser les records").clicked() {
            self.confirm_records = true;
        }
        ui.label("Les données sont sauvegardées automatiquement dans ~/.local/share/rex-reincarnated/save.json");
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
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
fn completion_entries(d: &GameData) -> Vec<CompletionEntry> {
    let mut entries: Vec<CompletionEntry> = Vec::new();
    let mut indices: HashMap<String, usize> = HashMap::new();
    for ore in &d.ores {
        let key = completion_key(&ore.world, &ore.name);
        if let Some(i) = indices.get(&key).copied() {
            let entry = &mut entries[i];
            if !entry.layers.contains(&ore.layer) {
                entry.layers.push(ore.layer.clone());
            }
        } else {
            indices.insert(key.clone(), entries.len());
            entries.push(CompletionEntry {
                key,
                name: ore.name.clone(),
                world: ore.world.clone(),
                layers: vec![ore.layer.clone()],
            });
        }
    }
    entries.sort_by(|a, b| a.world.cmp(&b.world).then(a.name.cmp(&b.name)));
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
            world.map_or(true, |w| ore.world == w) && layer.map_or(true, |l| ore.layer == l)
        })
        .map(|ore| completion_key(&ore.world, &ore.name))
        .collect();
    let done = keys.iter().filter(|key| completed.contains(*key)).count();
    (done, keys.len())
}
fn layers(d: &GameData, world: &str) -> Vec<(String, String)> {
    let mut values: Vec<(String, String)> = d
        .ores
        .iter()
        .filter(|ore| world == "Tous" || ore.world == world)
        .map(|ore| (ore.world.clone(), ore.layer.clone()))
        .collect();
    values.sort();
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
    tiers
}
fn rarity_tier_centers(d: &GameData) -> HashMap<String, f64> {
    let mut values: HashMap<String, Vec<f64>> = HashMap::new();
    for ore in &d.ores {
        if !ore.tier.is_empty() {
            values.entry(ore.tier.clone()).or_default().push(ore.rarity);
        }
    }
    values
        .into_iter()
        .map(|(tier, mut rarities)| {
            rarities.sort_by(f64::total_cmp);
            let middle = rarities.len() / 2;
            let center = if rarities.len() % 2 == 0 {
                (rarities[middle - 1] + rarities[middle]) / 2.0
            } else {
                rarities[middle]
            };
            (tier, center)
        })
        .collect()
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
fn rarity_for(d: &GameData, n: &str) -> f64 {
    d.ores
        .iter()
        .find(|o| o.name == n)
        .map(|o| o.rarity)
        .unwrap_or(f64::MAX)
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
        "Transcendent" => egui::Color32::from_rgb(80, 205, 210),
        "Enigmatic" => egui::Color32::from_rgb(210, 210, 230),
        "Unfathomable" => egui::Color32::from_rgb(130, 110, 255),
        "Otherworldly" => egui::Color32::from_rgb(115, 230, 225),
        "Imaginary" => egui::Color32::from_rgb(255, 150, 225),
        "Zenith" => egui::Color32::from_rgb(170, 170, 190),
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
                    "Classeur: {}\nMinerais consolidés: {}\nÉvénements: {}\nÉvénements reliés à un minerai: {}",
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
                        "{tier}: {count} entrées, {} noms",
                        names_by_tier.get(&tier).map_or(0, |set| set.len())
                    );
                }
            }
            None => eprintln!("Impossible de charger le classeur xlsx."),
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
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180., 760.])
            .with_min_inner_size([900., 600.]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "REx: Reincarnated Companion",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(App::new()))
        }),
    );
}
