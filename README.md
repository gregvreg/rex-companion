<div align="center">

# ⛏️ REx: Reincarnated Companion

### A fast, native Linux desktop companion for exploring, collecting, and auto-tracking every block in **REx: Reincarnated**.

Built with **Rust** and **egui** — comes with a bundled block spreadsheet so it works out of the box, and lets you load your own `.xlsx` at any time.

![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust&logoColor=white)
![Platform](https://img.shields.io/badge/Platform-Linux-informational?logo=linux&logoColor=white)
![UI](https://img.shields.io/badge/UI-egui%20%2F%20eframe-blue)

</div>

---

## 🧭 Contents

- [✨ Features](#-features)
- [🚀 Installation](#-installation)
- [📊 Spreadsheet Data (`.xlsx`)](#-spreadsheet-data-xlsx)
- [🤖 Discord Tracker Auto-Sync](#-discord-tracker-auto-sync)
- [🎲 Variant Odds](#-variant-odds)
- [💾 Local Files](#-local-files)
- [🔧 Tech Stack](#-tech-stack)

---

## ✨ Features

| | |
| --- | --- |
| 📚 **Encyclopedia** | Browse, search, and filter every block by world, rarity tier, and event. Rarity sorting keeps tiers cleanly grouped. |
| ✅ **Collection & Badges** | Track your completion across worlds and layers, unlock progression badges, and generate shareable profile cards. |
| 🤖 **Discord Auto-Sync** | Connect a read-only Discord bot to your tracker channel to automatically check off mined blocks (including **Ionized** and **Spectral** variants) in real time or from full channel history. |
| 🖼️ **Wiki Art & Custom Themes** | Automatically fetches block icons and artwork (including animated GIFs) from the Fandom wiki, supports custom image URLs, and includes multiple app themes. |
| 🎮 **Higher or Lower** | Test your rarity knowledge with a fast Higher or Lower mini-game and track your best streak. |

All filters, collection progress, custom artwork links, Discord tracker settings, and records are saved locally and restored on launch.

---

## 🚀 Installation

### 1. Install system dependencies

<details>
<summary><b>Arch Linux / EndeavourOS / CachyOS</b></summary>

```bash
sudo pacman -S rust base-devel pkgconf libxkbcommon wayland libx11 mesa curl
```

</details>

<details>
<summary><b>Ubuntu / Debian</b></summary>

```bash
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev curl
# Install Rust via rustup if not already installed:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

</details>

<details>
<summary><b>Fedora</b></summary>

```bash
sudo dnf install gcc pkgconf-pkg-config libxkbcommon-devel wayland-devel libX11-devel mesa-libGL-devel curl rust cargo
```

</details>

> **Optional:** Install `zenity` (GTK) or `kdialog` (KDE) for the native file picker when choosing custom `.xlsx` workbooks or profile avatars.

### 2. Clone & install

```bash
git clone https://github.com/gregvreg/rex-companion.git
cd rex-companion
./install.sh
```

`install.sh` builds the optimized release binary, installs it to `~/.local/bin/rex-companion`, creates an application launcher entry, and copies the default `.xlsx` workbook from `data/` into `~/.local/share/rex-reincarnated/`.

To run directly without installing:

```bash
cargo run --release
```

To uninstall (keeps your save data in `~/.local/share/rex-reincarnated/`):

```bash
./uninstall.sh
```

---

## 📊 Spreadsheet Data (`.xlsx`)

A default block workbook is bundled in [`data/`](data/) so the app works immediately with all blocks loaded.

You can switch to your own `.xlsx` workbook at any time:
- **In the app:** Go to **Settings → Workbook** and click **Choose `.xlsx`…** (or **Use Bundled Default** to switch back).
- **Via CLI:** Pass any `.xlsx` path directly:
  ```bash
  rex-companion /path/to/your-workbook.xlsx
  ```
- **During install:** Pass a custom workbook to the installer:
  ```bash
  ./install.sh /path/to/your-workbook.xlsx
  ```

### Expected columns

| Required | Optional |
| --- | --- |
| `Block Name`, `Rarity`, `Rarity Tier`, `World`, `Layer` | `Cave`, `Ionized`, `Spectral`, `Spawn Message` |

The parsed cache refreshes automatically whenever the workbook path, modification time, or file size changes. You can also inspect any workbook from the terminal:

```bash
rex-companion --inspect-data /path/to/workbook.xlsx
rex-companion --list-blocks /path/to/workbook.xlsx
```

---

## 🤖 Discord Tracker Auto-Sync

If your drops are logged to a Discord channel (e.g. `player has found Block`, `player has found an ionized Block`, `player has found a spectral Block`), REx Companion can check them off in **Collection** automatically:

1. Go to the [Discord Developer Portal](https://discord.com/developers/applications) → **New Application** → **Bot**.
2. Enable **Message Content Intent** under *Privileged Gateway Intents* and copy your **Bot Token**.
3. Under **OAuth2 → URL Generator**, select scope `bot` with permissions **View Channels** and **Read Message History**, then invite the bot to your server.
4. Enable *Developer Mode* in Discord, right-click your tracker channel → **Copy Channel ID**.
5. Open **Settings → Discord Tracker** in REx Companion, paste your **Bot Token**, **Channel ID**, and **Roblox Username**, then click **Sync Full History** (and enable **Auto-sync** for live updates every 20s).

---

## 🎲 Variant Odds

Ionized and Spectral odds are calculated from each block's **base rarity** and **rarity tier**. Explicit variant odds in the workbook take priority; otherwise, the tier multipliers below are used:

| Rarity Tier | ⚡ Ionized | 🌌 Spectral |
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

---

## 💾 Local Files

| Location | Contents |
| --- | --- |
| `~/.local/share/rex-reincarnated/save.json` | Collection progress, filters, custom links, Discord tracker settings, and records |
| `~/.local/share/rex-reincarnated/data-cache.json` | Parsed workbook cache |
| `~/.local/share/rex-reincarnated/*.xlsx` | Installed default workbook |
| `~/.cache/rex-reincarnated/block-images/` | Downloaded block artwork |
| `~/.cache/rex-reincarnated/icons/` | Cached Fandom wiki ore icons |

---

## 🔧 Tech Stack

- 🦀 [Rust](https://www.rust-lang.org/)
- 🎨 [egui](https://github.com/emilk/egui) & [eframe](https://github.com/emilk/egui/tree/master/crates/eframe)
- 📄 [calamine](https://github.com/tafia/calamine) for `.xlsx` parsing
