//! Vérification et installation des mises à jour depuis GitHub Releases (Linux & Windows).

use crate::{config_dir, curl_bin, no_window};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::Sender,
    thread,
};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/gregvreg/rex-companion/releases/latest";

#[derive(Clone, Debug)]
pub struct ReleaseInfo {
    pub tag: String,
    pub html_url: String,
    pub asset_name: String,
    pub asset_url: String,
}

#[derive(Debug)]
pub enum UpdateEvent {
    UpToDate { latest_tag: String },
    Available(ReleaseInfo),
    Downloading(String),
    ReadyToRestart(String),
    Error(String),
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

pub fn parse_semver(tag: &str) -> Option<(u32, u32, u32)> {
    let clean = tag.trim().trim_start_matches(['v', 'V']);
    let core = clean.split('-').next().unwrap_or(clean);
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(latest_tag: &str, current: &str) -> bool {
    match (parse_semver(latest_tag), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => latest_tag.trim().trim_start_matches('v') != current.trim().trim_start_matches('v'),
    }
}

fn pick_asset_for_platform(assets: &[GhAsset], windows: bool) -> Option<&GhAsset> {
    if windows {
        assets
            .iter()
            .find(|a| {
                let n = a.name.to_lowercase();
                n.contains("windows") && n.ends_with(".zip")
            })
            .or_else(|| {
                assets.iter().find(|a| {
                    let n = a.name.to_lowercase();
                    n.contains("windows") && n.ends_with(".exe")
                })
            })
    } else {
        assets.iter().find(|a| {
            let n = a.name.to_lowercase();
            n.contains("linux") && n.ends_with(".tar.gz")
        })
    }
}

pub fn spawn_check(tx: Sender<UpdateEvent>, ctx: eframe::egui::Context) {
    thread::spawn(move || {
        match fetch_latest_release() {
            Ok(rel) => {
                if is_newer(&rel.tag_name, CURRENT_VERSION) {
                    let is_win = cfg!(windows);
                    if let Some(asset) = pick_asset_for_platform(&rel.assets, is_win) {
                        let _ = tx.send(UpdateEvent::Available(ReleaseInfo {
                            tag: rel.tag_name,
                            html_url: rel.html_url,
                            asset_name: asset.name.clone(),
                            asset_url: asset.browser_download_url.clone(),
                        }));
                    } else {
                        let _ = tx.send(UpdateEvent::Error(format!(
                            "Release {} found, but no matching binary for this OS yet (CI may still be building).",
                            rel.tag_name
                        )));
                    }
                } else {
                    let _ = tx.send(UpdateEvent::UpToDate {
                        latest_tag: rel.tag_name,
                    });
                }
            }
            Err(e) => {
                let _ = tx.send(UpdateEvent::Error(e));
            }
        }
        ctx.request_repaint();
    });
}

pub fn spawn_install(info: ReleaseInfo, tx: Sender<UpdateEvent>, ctx: eframe::egui::Context) {
    thread::spawn(move || {
        let _ = tx.send(UpdateEvent::Downloading(format!(
            "Downloading {}…",
            info.asset_name
        )));
        ctx.request_repaint();

        match download_and_apply(&info) {
            Ok(msg) => {
                let _ = tx.send(UpdateEvent::ReadyToRestart(msg));
            }
            Err(e) => {
                let _ = tx.send(UpdateEvent::Error(e));
            }
        }
        ctx.request_repaint();
    });
}

fn fetch_latest_release() -> Result<GhRelease, String> {
    match fetch_latest_release_api() {
        Ok(rel) => Ok(rel),
        Err(api_err) => fetch_latest_release_redirect().map_err(|_| api_err),
    }
}

fn fetch_latest_release_api() -> Result<GhRelease, String> {
    let mut cmd = Command::new(curl_bin());
    no_window(&mut cmd);
    let output = cmd
        .args([
            "-L",
            "--proto",
            "=https",
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "15",
            "--connect-timeout",
            "5",
            "--header",
            "Accept: application/vnd.github+json",
            "-A",
            "REx-Companion-Updater",
            LATEST_RELEASE_API,
        ])
        .output()
        .map_err(|e| format!("curl unavailable: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if err.is_empty() {
            "Failed to check GitHub releases.".into()
        } else {
            format!("GitHub API error: {err}")
        });
    }
    serde_json::from_slice(&output.stdout).map_err(|e| format!("Invalid GitHub JSON: {e}"))
}

/// Rate-limit-free fallback: resolve the `github.com/.../releases/latest` redirect
/// to discover the latest tag and construct the deterministic release asset URLs.
fn fetch_latest_release_redirect() -> Result<GhRelease, String> {
    const LATEST_WEB: &str = "https://github.com/gregvreg/rex-companion/releases/latest";
    let mut cmd = Command::new(curl_bin());
    no_window(&mut cmd);
    let output = cmd
        .args([
            "-sS",
            "-I",
            "-L",
            "--proto",
            "=https",
            "--max-time",
            "15",
            "--connect-timeout",
            "5",
            "-A",
            "REx-Companion-Updater",
            "-o",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
            "-w",
            "%{url_effective}",
            LATEST_WEB,
        ])
        .output()
        .map_err(|e| format!("curl unavailable: {e}"))?;
    if !output.status.success() {
        return Err("Failed to resolve latest GitHub release.".into());
    }
    let final_url = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let tag = final_url
        .rsplit("/tag/")
        .next()
        .filter(|t| t.starts_with('v') && !t.contains('/'))
        .ok_or_else(|| "Could not parse latest release tag.".to_owned())?
        .to_owned();

    let base = format!("https://github.com/gregvreg/rex-companion/releases/download/{tag}");
    let linux_name = format!("rex-companion-{tag}-linux-x86_64.tar.gz");
    let win_exe_name = format!("rex-companion-{tag}-windows-x86_64-setup.exe");
    let win_zip_name = format!("rex-companion-{tag}-windows-x86_64.zip");

    Ok(GhRelease {
        tag_name: tag,
        html_url: final_url,
        assets: vec![
            GhAsset {
                browser_download_url: format!("{base}/{linux_name}"),
                name: linux_name,
            },
            GhAsset {
                browser_download_url: format!("{base}/{win_exe_name}"),
                name: win_exe_name,
            },
            GhAsset {
                browser_download_url: format!("{base}/{win_zip_name}"),
                name: win_zip_name,
            },
        ],
    })
}

fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    let mut cmd = Command::new(curl_bin());
    no_window(&mut cmd);
    let output = cmd
        .args([
            "-L",
            "--proto",
            "=https",
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "180",
            "--connect-timeout",
            "10",
            "-A",
            "REx-Companion-Updater",
            "-o",
            &dest.display().to_string(),
            url,
        ])
        .output()
        .map_err(|e| format!("curl unavailable: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(format!("Download failed: {err}"));
    }
    Ok(())
}

fn download_and_apply(info: &ReleaseInfo) -> Result<String, String> {
    let tmp_dir = std::env::temp_dir().join(format!("rex-companion-update-{}", info.tag));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("Could not create temp dir: {e}"))?;
    let archive_path = tmp_dir.join(&info.asset_name);
    download_file(&info.asset_url, &archive_path)?;

    #[cfg(windows)]
    {
        if info.asset_name.to_lowercase().ends_with(".zip") {
            let extract_dir = tmp_dir.join("extracted");
            fs::create_dir_all(&extract_dir)
                .map_err(|e| format!("Could not create extract dir: {e}"))?;
            let file = fs::File::open(&archive_path)
                .map_err(|e| format!("Could not open update zip: {e}"))?;
            let mut archive = zip::ZipArchive::new(file)
                .map_err(|e| format!("Invalid update zip archive: {e}"))?;
            for i in 0..archive.len() {
                let mut entry = archive
                    .by_index(i)
                    .map_err(|e| format!("Zip read error: {e}"))?;
                let Some(enclosed) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
                    continue;
                };
                let out_path = extract_dir.join(enclosed);
                if entry.is_dir() {
                    let _ = fs::create_dir_all(&out_path);
                } else {
                    if let Some(parent) = out_path.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    if let Ok(mut out_file) = fs::File::create(&out_path) {
                        let _ = std::io::copy(&mut entry, &mut out_file);
                    }
                }
            }

            let new_bin = find_file_named(&extract_dir, "rex-companion.exe")
                .ok_or_else(|| "rex-companion.exe not found inside zip archive.".to_owned())?;

            // Update bundled workbook in config dir if present
            if let Some(xlsx) = find_first_xlsx(&extract_dir) {
                let data_dir = config_dir();
                let _ = fs::create_dir_all(&data_dir);
                if let Some(name) = xlsx.file_name() {
                    let _ = fs::copy(&xlsx, data_dir.join(name));
                }
            }

            let target_exe = std::env::current_exe()
                .map_err(|e| format!("Could not locate current executable: {e}"))?;
            let pid = std::process::id();
            let esc = |p: &Path| p.display().to_string().replace('\'', "''");
            let ps_script = format!(
                "$pidToWait = {pid}\n\
                 $src = '{}'\n\
                 $dst = '{}'\n\
                 $tmp = '{}'\n\
                 for ($i = 0; $i -lt 60; $i++) {{\n\
                   if (-not (Get-Process -Id $pidToWait -ErrorAction SilentlyContinue)) {{ break }}\n\
                   Start-Sleep -Milliseconds 250\n\
                 }}\n\
                 for ($i = 0; $i -lt 20; $i++) {{\n\
                   try {{\n\
                     Copy-Item -LiteralPath $src -Destination $dst -Force -ErrorAction Stop\n\
                     break\n\
                   }} catch {{\n\
                     Start-Sleep -Milliseconds 250\n\
                   }}\n\
                 }}\n\
                 Start-Process -FilePath $dst\n\
                 Start-Sleep -Seconds 2\n\
                 Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue\n",
                esc(&new_bin),
                esc(&target_exe),
                esc(&tmp_dir)
            );
            let script_path = tmp_dir.join("apply-update.ps1");
            fs::write(&script_path, ps_script)
                .map_err(|e| format!("Could not write updater script: {e}"))?;

            let mut cmd = Command::new("powershell.exe");
            no_window(&mut cmd);
            cmd.args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                &script_path.display().to_string(),
            ])
            .spawn()
            .map_err(|e| format!("Could not launch updater helper: {e}"))?;

            return Ok(format!("Updated to {}! Restarting…", info.tag));
        }
        if info.asset_name.to_lowercase().ends_with(".exe") {
            Command::new(&archive_path)
                .arg("/CLOSEAPPLICATIONS")
                .spawn()
                .map_err(|e| format!("Could not launch installer: {e}"))?;
            return Ok(format!(
                "Installer for {} launched. Closing app to finish update…",
                info.tag
            ));
        }
        return Err(format!(
            "Downloaded {} to {}. Extract it to replace your current folder.",
            info.asset_name,
            archive_path.display()
        ));
    }

    #[cfg(not(windows))]
    {
        let extract_dir = tmp_dir.join("extracted");
        fs::create_dir_all(&extract_dir)
            .map_err(|e| format!("Could not create extract dir: {e}"))?;
        let status = Command::new("tar")
            .args([
                "-xzf",
                &archive_path.display().to_string(),
                "-C",
                &extract_dir.display().to_string(),
            ])
            .status()
            .map_err(|e| format!("tar unavailable: {e}"))?;
        if !status.success() {
            return Err("Failed to extract downloaded .tar.gz archive.".into());
        }

        let new_bin = find_file_named(&extract_dir, "rex-companion")
            .ok_or_else(|| "rex-companion binary not found inside archive.".to_owned())?;

        // Update bundled workbook in ~/.local/share/rex-reincarnated if present
        if let Some(xlsx) = find_first_xlsx(&extract_dir) {
            let data_dir = config_dir();
            let _ = fs::create_dir_all(&data_dir);
            if let Some(name) = xlsx.file_name() {
                let _ = fs::copy(&xlsx, data_dir.join(name));
            }
        }

        // Update desktop icon & .desktop entry on Linux (Arch/Wayland/X11)
        if let Some(icon_src) = find_file_named(&extract_dir, "icon.png") {
            if let Some(data_home) = dirs::data_dir() {
                let hicolor_apps = data_home.join("icons/hicolor/256x256/apps");
                let pixmaps = data_home.join("pixmaps");
                let _ = fs::create_dir_all(&hicolor_apps);
                let _ = fs::create_dir_all(&pixmaps);
                let icon_dest = hicolor_apps.join("rex-companion.png");
                let _ = fs::copy(&icon_src, &icon_dest);
                let _ = fs::copy(&icon_src, pixmaps.join("rex-companion.png"));

                let desktop_file = data_home.join("applications/rex-companion.desktop");
                if let Ok(content) = fs::read_to_string(&desktop_file) {
                    let mut lines: Vec<String> = Vec::new();
                    let mut has_wmclass = false;
                    for line in content.lines() {
                        if line.starts_with("Icon=") {
                            lines.push(format!("Icon={}", icon_dest.display()));
                        } else {
                            if line.starts_with("StartupWMClass=") {
                                has_wmclass = true;
                            }
                            lines.push(line.to_owned());
                        }
                    }
                    if !has_wmclass {
                        lines.push("StartupWMClass=rex-companion".to_owned());
                    }
                    let _ = fs::write(&desktop_file, format!("{}\n", lines.join("\n")));
                }

                let hicolor_root = data_home.join("icons/hicolor");
                let _ = Command::new("gtk-update-icon-cache")
                    .args(["-f", "-t", &hicolor_root.display().to_string()])
                    .status();
                let apps_dir = data_home.join("applications");
                let _ = Command::new("update-desktop-database")
                    .arg(&apps_dir)
                    .status();
            }
        }

        let target_exe = std::env::current_exe()
            .map_err(|e| format!("Could not locate current executable: {e}"))?;
        let staged = target_exe.with_extension("new");
        fs::copy(&new_bin, &staged)
            .map_err(|e| format!("Could not write new binary next to {}: {e}", target_exe.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&staged, fs::Permissions::from_mode(0o755));
        }
        fs::rename(&staged, &target_exe)
            .map_err(|e| format!("Could not replace executable {}: {e}", target_exe.display()))?;

        let _ = fs::remove_dir_all(&tmp_dir);
        let _ = Command::new(&target_exe).spawn();
        Ok(format!("Updated to {}! Restarting…", info.tag))
    }
}

fn find_file_named(dir: &Path, target: &str) -> Option<PathBuf> {
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let p = entry.path();
        if p.is_file() && p.file_name().is_some_and(|n| n == target) {
            return Some(p);
        }
        if p.is_dir() {
            if let Some(found) = find_file_named(&p, target) {
                return Some(found);
            }
        }
    }
    None
}

fn find_first_xlsx(dir: &Path) -> Option<PathBuf> {
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let p = entry.path();
        if p.is_file()
            && p.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("xlsx"))
        {
            return Some(p);
        }
        if p.is_dir() {
            if let Some(found) = find_first_xlsx(&p) {
                return Some(found);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions() {
        assert!(is_newer("v1.2.0", "1.1.0"));
        assert!(is_newer("v2.0.0", "1.9.9"));
        assert!(!is_newer("v1.1.0", "1.1.0"));
        assert!(!is_newer("v1.0.9", "1.1.0"));
    }

    #[test]
    fn picks_platform_specific_assets() {
        let assets = vec![
            GhAsset {
                name: "rex-companion-v1.2.0-linux-x86_64.tar.gz".into(),
                browser_download_url: "https://example/linux.tar.gz".into(),
            },
            GhAsset {
                name: "rex-companion-v1.2.0-windows-x86_64.zip".into(),
                browser_download_url: "https://example/win.zip".into(),
            },
            GhAsset {
                name: "rex-companion-v1.2.0-windows-x86_64-setup.exe".into(),
                browser_download_url: "https://example/win-setup.exe".into(),
            },
        ];
        assert_eq!(
            pick_asset_for_platform(&assets, true).unwrap().name,
            "rex-companion-v1.2.0-windows-x86_64.zip"
        );
        assert_eq!(
            pick_asset_for_platform(&assets, false).unwrap().name,
            "rex-companion-v1.2.0-linux-x86_64.tar.gz"
        );
    }
}
