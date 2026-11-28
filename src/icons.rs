//! Icônes des minerais, récupérées sur le wiki Fandom REx: Reincarnated.
//!
//! Au démarrage, un thread lit d'abord le cache disque, puis interroge l'API
//! MediaWiki par lots de 50 titres (`prop=pageimages`) pour obtenir la vignette
//! de chaque page. Les minerais introuvables par titre exact passent par la
//! recherche complète déjà utilisée pour les fiches détaillées.

use super::{curl_bytes, decode_image, fetch_block_image, url_encode, FANDOM_API};
use eframe::egui;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::PathBuf,
    sync::{
        mpsc::{self, Receiver, Sender},
        Arc, Mutex,
    },
};

const ICON_PX: u32 = 96;
const WORKERS: usize = 6;
const MAX_UPLOADS_PER_FRAME: usize = 4;

#[derive(Clone)]
pub struct IconJob {
    pub name: String,
    pub wiki_page: Option<String>,
    pub image_url: Option<String>,
}

impl IconJob {
    fn custom(&self) -> bool {
        self.wiki_page.is_some() || self.image_url.is_some()
    }
}

type Msg = (String, Result<egui::ColorImage, String>);

pub struct Icons {
    textures: HashMap<String, egui::TextureHandle>,
    failed: HashSet<String>,
    total: usize,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    /// Icônes demandées par l'image en cours : téléchargées en priorité.
    wanted: Arc<Mutex<Vec<String>>>,
}

impl Icons {
    pub fn new(ctx: &egui::Context, jobs: Vec<IconJob>) -> Self {
        let (tx, rx) = mpsc::channel();
        let icons = Self {
            textures: HashMap::new(),
            failed: HashSet::new(),
            total: jobs.len(),
            tx,
            rx,
            wanted: Arc::new(Mutex::new(Vec::new())),
        };
        icons.spawn(ctx, jobs);
        icons
    }

    fn spawn(&self, ctx: &egui::Context, jobs: Vec<IconJob>) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let wanted = Arc::clone(&self.wanted);
        std::thread::spawn(move || load_all(jobs, tx, ctx, wanted));
    }

    /// Recharge une icône (après modification d'un lien personnalisé).
    pub fn refresh(&mut self, ctx: &egui::Context, job: IconJob) {
        let _ = fs::remove_file(icon_path(&job));
        self.textures.remove(&job.name);
        self.failed.remove(&job.name);
        self.spawn(ctx, vec![job]);
    }

    /// Vide le cache et retélécharge toutes les icônes.
    pub fn reload_all(&mut self, ctx: &egui::Context, jobs: Vec<IconJob>) {
        let _ = fs::remove_dir_all(icon_dir());
        self.textures.clear();
        self.failed.clear();
        self.total = jobs.len();
        self.spawn(ctx, jobs);
    }

    /// Transfère les images décodées vers des textures (thread UI).
    pub fn poll(&mut self, ctx: &egui::Context) {
        if let Ok(mut wanted) = self.wanted.lock() {
            wanted.clear();
        }
        let mut processed = 0;
        while processed < MAX_UPLOADS_PER_FRAME {
            let Ok((name, result)) = self.rx.try_recv() else {
                break;
            };
            processed += 1;
            match result {
                Ok(image) => {
                    let texture = ctx.load_texture(
                        format!("icon-{name}"),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    self.failed.remove(&name);
                    self.textures.insert(name, texture);
                }
                Err(_) => {
                    self.failed.insert(name);
                }
            }
        }
        if processed == MAX_UPLOADS_PER_FRAME && ctx.input(|i| i.focused) {
            ctx.request_repaint_after(std::time::Duration::from_millis(32));
        }
    }

    pub fn has_image(&self, name: &str) -> bool {
        self.textures.contains_key(name)
    }

    pub fn get(&self, name: &str) -> Option<&egui::TextureHandle> {
        let texture = self.textures.get(name);
        if texture.is_none() && !self.failed.contains(name) {
            if let Ok(mut wanted) = self.wanted.lock() {
                if wanted.len() < 256 {
                    wanted.push(name.to_owned());
                }
            }
        }
        texture
    }

    pub fn loaded(&self) -> usize {
        self.textures.len()
    }

    pub fn failed(&self) -> usize {
        self.failed.len()
    }

    pub fn total(&self) -> usize {
        self.total
    }
}

fn icon_dir() -> PathBuf {
    let dir = dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("rex-reincarnated")
        .join("icons");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn icon_path(job: &IconJob) -> PathBuf {
    let key = format!(
        "icon-v2:{}:{}:{}",
        job.name,
        job.wiki_page.as_deref().unwrap_or_default(),
        job.image_url.as_deref().unwrap_or_default()
    )
    .bytes()
    .fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    icon_dir().join(format!("{key:x}.png"))
}

/// Première image, réduite à `ICON_PX` pixels de côté.
fn shrink(bytes: &[u8]) -> Result<image::RgbaImage, String> {
    let frame = decode_image(bytes)?
        .into_iter()
        .next()
        .ok_or_else(|| "image vide".to_owned())?;
    let [w, h] = frame.size;
    let image = image::RgbaImage::from_raw(w as u32, h as u32, frame.rgba)
        .ok_or_else(|| "image invalide".to_owned())?;
    let scale = (ICON_PX as f32 / w.max(h) as f32).min(1.0);
    Ok(if scale < 1.0 {
        image::imageops::resize(
            &image,
            ((w as f32 * scale).round() as u32).max(1),
            ((h as f32 * scale).round() as u32).max(1),
            image::imageops::FilterType::CatmullRom,
        )
    } else {
        image
    })
}

fn to_color_image(image: &image::RgbaImage) -> egui::ColorImage {
    let size = [image.width() as usize, image.height() as usize];
    egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw())
}

/// Les icônes sont mises en cache en PNG statique (quelques Ko) plutôt que
/// dans le WebP animé servi par Fandom (souvent plusieurs centaines de Ko).
fn store(job: &IconJob, image: &image::RgbaImage) {
    let mut png = std::io::Cursor::new(Vec::new());
    if image.write_to(&mut png, image::ImageFormat::Png).is_ok() {
        let _ = fs::write(icon_path(job), png.into_inner());
    }
}

fn valid_image(bytes: &[u8]) -> bool {
    !bytes.is_empty()
        && (image::guess_format(bytes).is_ok()
            || bytes.starts_with(b"GIF87a")
            || bytes.starts_with(b"GIF89a"))
}

/// Résout les vignettes de 50 pages en une requête.
fn resolve_batch(names: &[String]) -> HashMap<String, String> {
    let titles = names.join("|");
    let url = format!(
        "{FANDOM_API}?action=query&format=json&redirects=1&prop=pageimages&piprop=thumbnail%7Cname&pithumbsize={ICON_PX}&titles={}",
        url_encode(&titles)
    );
    let mut out = HashMap::new();
    let Ok(body) = curl_bytes(&url) else {
        return out;
    };
    let Ok(response) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return out;
    };
    let query = &response["query"];
    let mut alias: HashMap<String, String> = HashMap::new();
    for key in ["normalized", "redirects"] {
        for entry in query[key].as_array().into_iter().flatten() {
            if let (Some(from), Some(to)) = (entry["from"].as_str(), entry["to"].as_str()) {
                alias.insert(from.to_owned(), to.to_owned());
            }
        }
    }
    let mut by_title: HashMap<String, String> = HashMap::new();
    for page in query["pages"]
        .as_object()
        .into_iter()
        .flat_map(|p| p.values())
    {
        let (Some(title), Some(source)) =
            (page["title"].as_str(), page["thumbnail"]["source"].as_str())
        else {
            continue;
        };
        let file = page["pageimage"]
            .as_str()
            .unwrap_or_default()
            .to_lowercase();
        if file.contains("ionized") || file.contains("spectral") {
            continue;
        }
        by_title.insert(title.to_owned(), source.to_owned());
    }
    for name in names {
        let mut title = name.clone();
        for _ in 0..3 {
            match alias.get(&title) {
                Some(next) => title = next.clone(),
                None => break,
            }
        }
        if let Some(src) = by_title.get(&title) {
            out.insert(name.clone(), src.clone());
        }
    }
    out
}

fn load_all(
    jobs: Vec<IconJob>,
    tx: Sender<Msg>,
    ctx: egui::Context,
    wanted: Arc<Mutex<Vec<String>>>,
) {
    // 1. Cache disque.
    let mut missing = Vec::new();
    for job in jobs {
        match fs::read(icon_path(&job)) {
            Ok(bytes) if valid_image(&bytes) => {
                let result = image::load_from_memory(&bytes)
                    .map(|i| to_color_image(&i.to_rgba8()))
                    .map_err(|e| e.to_string());
                let _ = tx.send((job.name.clone(), result));
            }
            _ => missing.push(job),
        }
    }
    ctx.request_repaint();
    if missing.is_empty() {
        return;
    }

    // 2. Résolution groupée des titres exacts.
    let plain: Vec<String> = missing
        .iter()
        .filter(|j| !j.custom())
        .map(|j| j.name.clone())
        .collect();
    let mut urls: HashMap<String, String> = HashMap::new();
    for chunk in plain.chunks(50) {
        urls.extend(resolve_batch(chunk));
    }

    // 3. Téléchargements en parallèle.
    let queue: Arc<Queue> = Arc::new(Mutex::new(
        missing
            .into_iter()
            .rev()
            .map(|job| {
                let url = if job.custom() {
                    None
                } else {
                    urls.get(&job.name).cloned()
                };
                (job, url)
            })
            .collect(),
    ));
    let handles: Vec<_> = (0..WORKERS)
        .map(|_| {
            let queue = Arc::clone(&queue);
            let wanted = Arc::clone(&wanted);
            let tx = tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || loop {
                let Some((job, url)) = next_job(&queue, &wanted) else {
                    break;
                };
                let bytes = match url {
                    Some(url) => curl_bytes(&url),
                    None => fetch_block_image(
                        &job.name,
                        job.wiki_page.as_deref(),
                        job.image_url.as_deref(),
                    ),
                };
                let result = bytes.and_then(|bytes| {
                    if !valid_image(&bytes) {
                        return Err("format non pris en charge".into());
                    }
                    let image = shrink(&bytes)?;
                    store(&job, &image);
                    Ok(to_color_image(&image))
                });
                let _ = tx.send((job.name, result));
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            })
        })
        .collect();
    for handle in handles {
        let _ = handle.join();
    }
    ctx.request_repaint();
}

type Queue = Mutex<Vec<(IconJob, Option<String>)>>;

/// Prend en priorité une icône actuellement affichée, sinon la suivante.
fn next_job(queue: &Queue, wanted: &Mutex<Vec<String>>) -> Option<(IconJob, Option<String>)> {
    let wanted: HashSet<String> = wanted
        .lock()
        .map(|w| w.iter().cloned().collect())
        .unwrap_or_default();
    let mut queue = queue.lock().ok()?;
    match queue
        .iter()
        .rposition(|(job, _)| wanted.contains(&job.name))
    {
        Some(i) => Some(queue.remove(i)),
        None => queue.pop(),
    }
}
