<div align="center">

# ⛏️ REx: Reincarnated Companion

### Your desktop companion for exploring, collecting, and tracking every block.

Built with **Rust** and **egui** for Linux.

![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust&logoColor=white)
![Linux](https://img.shields.io/badge/Platform-Linux-informational?logo=linux&logoColor=white)
![egui](https://img.shields.io/badge/UI-egui-blue)

</div>

---

## 🧭 Contents

- [✨ Features](#features)
- [🎲 Variant odds](#variant-odds)
- [📊 Spreadsheet data](#spreadsheet-data)
- [🚀 Quick start](#quick-start)
- [🛠️ Build from source](#build-from-source)
- [🐧 Arch Linux installation](#arch-linux-installation)
- [💾 Local files](#local-files)
- [🔧 Tech stack](#tech-stack)

<a id="features"></a>
## ✨ Features

| | |
| --- | --- |
| 📚 **Explore** | Search and filter blocks by world and rarity tier. Rarity sorting keeps tiers grouped. |
| 🖼️ **Personalize** | Load artwork from the Fandom wiki, or set a custom wiki page or direct image URL. Animated GIFs are supported. |
| ✅ **Collect** | Mark blocks as collected manually or auto-sync from a Discord tracker channel, follow completion by world and layer, and earn badges. |
| 🎮 **Play** | Compare block rarities in Higher or Lower and track your best streak. |

Your encyclopedia filters, collection, custom image sources, Discord tracker settings, and game records are saved locally and restored on your next launch. Artwork is cached to speed up future visits.

<a id="variant-odds"></a>
## 🎲 Variant odds

Ionized and Spectral odds are calculated from each block's **base rarity** and **rarity tier**. Explicit variant odds in the workbook take priority; otherwise, the tier multipliers below are used.

| Rarity tier | ⚡ Ionized | 🌌 Spectral |
| --- | ---: | ---: |
| Common | 110× | 1,650× |
| Uncommon | 100× | 1,500× |
| Rare | 90× | 1,350× |
| Master | 80× | 1,200× |
| Surreal | 70× | 1,050× |
| Mythic | 60× | 900× |
| Exotic | 50× | 750× |
| Exquisite | 45× | 675× |
| Transcendent | 40× | 600× |
| Enigmatic | 30× | 450× |
| Unfathomable | 20× | 300× |
| Otherworldly | 15× | 225× |
| Imaginary | 15× | 225× |
| Zenith | 10× | 150× |

<a id="spreadsheet-data"></a>
## 📊 Spreadsheet data

The workbook is the source for block names, base rarity, rarity tier, world, layer, cave, and any event or variant data it contains. Missing event data is left absent.

By default, REx loads the most recently modified `.xlsx` file from:

```text
/home/greg/Documents/Rex/rex-table/xlsx/
```

The normalized workbook needs these columns:

| Required | Optional |
| --- | --- |
| `Block Name`, `Rarity`, `Rarity Tier`, `World`, `Layer` | `Cave`, `Ionized`, `Spectral`, `Spawn Message` |

You can pass a workbook path explicitly to override automatic discovery. The parsed-data cache is refreshed when the workbook path, modification time, or file size changes.

<a id="quick-start"></a>
## 🚀 Quick start

```bash
cargo run --release
```

Use a specific workbook:

```bash
cargo run --release -- "/path/to/rex-table.xlsx"
```

<a id="build-from-source"></a>
## 🛠️ Build from source

Install Rust and the Linux development libraries, then build the optimized application:

```bash
cargo build --release
```

Inspect a workbook or print its block list:

```bash
./target/release/rex-companion --inspect-data "/path/to/rex-table.xlsx"
./target/release/rex-companion --list-blocks "/path/to/rex-table.xlsx"
```

<a id="arch-linux-installation"></a>
## 🐧 Arch Linux installation

The included installer is tailored to the author's Arch Linux setup. It checks for Rust and the required packages, builds the release binary, installs a desktop entry, and copies the newest workbook into the app's data directory.

```bash
sudo pacman -S rust base-devel pkgconf libxkbcommon wayland libx11 mesa
./install.sh
```

If it finds `~/.config/hypr/config/keybinds.lua`, the script assigns **Super + P** to REx and **Super + Space** to the Serpantinum launcher. The installer also assumes the workbook folder listed above; review its paths and keybind changes before using it on another setup.

Uninstall the application with:

```bash
./uninstall.sh
```

Your save data and copied workbook remain under `~/.local/share/rex-reincarnated/`.

<a id="local-files"></a>
## 💾 Local files

| Location | Contents |
| --- | --- |
| `~/.local/share/rex-reincarnated/save.json` | Completion, filters, custom links, Discord tracker settings, and records |
| `~/.local/share/rex-reincarnated/data-cache.json` | Parsed workbook data |
| `~/.cache/rex-reincarnated/block-images/` | Downloaded block artwork |
| `~/.cache/rex-reincarnated/icons/` | Ore icons from the Fandom wiki (small PNGs) |

<a id="tech-stack"></a>
## 🔧 Tech stack

- 🦀 [Rust](https://www.rust-lang.org/)
- 🎨 [egui](https://github.com/emilk/egui) and [eframe](https://github.com/emilk/egui/tree/master/crates/eframe)
- 📄 [Calamine](https://github.com/tafia/calamine) for Excel workbook parsing
