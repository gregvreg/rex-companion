<div align="center">

<img src="assets/icon.png" alt="REx Companion Logo" width="96" />

# REx: Reincarnated Companion

### A fast, native desktop companion for exploring, collecting, auto-tracking, and sharing your progress in **REx: Reincarnated** (Linux & Windows).

Built with **Rust** and **egui** — comes with a bundled block spreadsheet so it works out of the box, built-in auto-updates, 6 minigames (including Online **Layer Bomb**), and **Supabase Cloud & Social** features.

![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust&logoColor=white)
![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Windows-informational)
![UI](https://img.shields.io/badge/UI-egui%20%2F%20eframe-blue)
![Version](https://img.shields.io/badge/Version-v2.4.0-blueviolet)

</div>

---

## 🧭 Contents

- [✨ Features](#-features)
- [☁️ Social & Cloud (v2.0+)](#-social--cloud-v20)
- [🚀 Installation & Updates](#-installation--updates)
- [📊 Spreadsheet Data (`.xlsx`)](#-spreadsheet-data-xlsx)
- [🤖 Discord Tracker Auto-Sync](#-discord-tracker-auto-sync)
- [🎲 Variant Odds](#-variant-odds)
- [💾 Local Files](#-local-files)
- [🔧 Tech Stack](#-tech-stack)

---

## ✨ Features

| | |
| --- | --- |
| 🏠 **Home Dashboard** | Uniform quick shortcuts to every section, in-app release changelog, and credits. |
| 📚 **Encyclopedia** | Browse, search, and filter every block by official full world name (**W0 • Digita**, **W1 • Natura**, **W2 • Caverna**, **SW1 • Luna Refuge**, **SW2 • Farlight**, **SE24 • Aesteria**, **WU24 • Lucernia**), rarity tier, and event. Resizable list/details split, large block artwork preview, recorded **Obtained on** timestamps, and keyboard shortcuts (`/` search, `↑`/`↓` navigate, `Space` toggle obtained). |
| ✅ **Collection, Variants & Wishlist** | Responsive world & layer column grids (with **Cave Exclusive** grouping and `Obtained on` timestamps), **⚡ Ionized** & **🌌 Spectral** variant tracking, **★ Hunting Targets** (Wishlist), and **Best Layers to Hunt** recommendations. |
| 🤖 **Tracker, Out-of-Layer & Analytics** | Dedicated personal Tracker with multi-channel Discord bot sync (**Live Channel** + optional **`#old-tracker-<username>`** channel, up to **5,000 drops** with cross-channel deduplication & true date sorting: **Newest / Oldest / Rarest**), **Cave Type & `Out of Layer` badges** (always shows the cave type like `Cosmonolitus (Gilded Cave)` and flags non-cave-exclusive cave drops as `Out of Layer`), **🔊 Sound Alerts & special notifications**, **📸 Global Flex Card** export (PNG / Clipboard), **Globals Counter & Curve (Daily/Weekly)**, **Drops Timeline**, **⛏ Pickaxe Comparator**, and **Tier/World Breakdowns**. |
| 💬 **Social, Pings, PPs & Full Profiles** | Dedicated **Social** section with **🔔 unread chat indicator**, Friends & 1-click Compare, real-time **Online Status & Activity**, **circular player PPs in Chat & Friends**, clickable players opening the **full rich Profile** (banner, theme, PP, `@username`, titles, stats, favorite ores & badges), **`@username` chat mentions & pings** (autocomplete, highlighted ping bubbles & desktop notifications), categorized **Emoji Picker**, clickable **`↗ Voir le message`** reply jumps, **🌍 Global Track** & **Group Tracker** showing **Rarest Ore** + full `Ionized`/`Spectral` + cave names & live **🔥 💀 🍀 👑 Reactions**, and **🏆 Global & Friends Leaderboards**. |
| 🪪 **Profile, Titles, Goals & Badges** | Full-page scrolling Profile with `@username` handle, **Globals Counter**, **Rarest Ore** periods with full variant + cave names, auto-unlocked **🎖 Community Titles** & **Rank Titles** with full descriptions and unlock requirements, **🎯 Custom Goals & Challenges** with live progress bars, responsive wrapping **World & Layer Badges**, and Shareable Profile Cards. |
| 🎮 **7 Minigames (incl. Public Lobbies, Custom Layer Bomb & 1v1 Duel)** | **🌐 Public Lobbies** for **Layer Bomb** & **1v1 Quiz Duel** (create open rooms and join in 1 click without a room code), **inline ghost autocomplete** across all blocks in Layer Bomb (type `vitri` → dimmed `ol` → Enter submits `Vitriol`), **Host-customizable match settings** (*Bomb Timer 5–30s*, *Starting Hearts 1–5*, toggleable *☠️ Deathmatch*), automatic empty lobby deletion, **Higher or Lower**, **Memory Match**, **Rarity Guesser**, **World / Layer Quiz**, and **Zoomed Quiz**. |
| 🎨 **Customization & Settings** | Dedicated **Customization** page for 17 **App Themes** (incl. 6 REx Rarity Tier themes), **Custom Fonts**, **Images & Performance** modes (*Classic*, *Static GIFs*, *No Images*), **Workbook (`.xlsx`)**, and **Wiki Icons** — plus a clean **Settings** page for **☁ Cloud Account & Sync**, **Discord Tracker**, **1-click in-place auto-updates**, and **Backup & Restore**. |

---

## ☁️ Social & Cloud (v2.0+)

Sign in under **Settings → ☁ Cloud Account & Sync**, then open **Social** in the sidebar to:
- **Account & Automatic Cloud Sync**: Create an account or sign in — your progress, profile avatar, theme, and favorite ores automatically sync to Supabase in the background whenever you make changes, automatically download every time you launch the app, and show your **last cloud save date & time**. Your full save (`cloud_saves`) is strictly private via PostgreSQL Row Level Security (RLS).
- **Friends, Live Presence & Full Rich Profiles**: Search and add friends by `@username`, see their circular PP, green **● Online** status & live activity (*"In Layer Bomb"*, *"Last seen 5m ago"*), click any player in Chat or Friends to inspect their **full rich Profile** (banner, theme, PP, titles, stats, favorite ores & World/Layer Badges), or click **Compare**.
- **Chat with PPs & `@mentions`**: Talk in `# Global Chat` or private DMs with player PPs, **`@username` autocomplete & ping notifications**, **Reply (`↩`)** with clickable **`↗ Voir le message`** jump-to-original-message & highlight, **Delete (`🗑`)**, a categorized **Emoji Picker (`😀`)**, **Share Block (`💎`)** tags, **🔔 unread notifications** in the sidebar, and clickable **💣 Join Layer Bomb** / **⚔️ Join Quiz Duel** invites.
- **🌍 Global Track & Group Tracker**: Live community feed of tracked drops & REx **Globals** showing **Rarest Ore**, full **`Ionized`/`Spectral`** & **`(<Cave>)`** labels, **`Out of Layer`** badges, and **🔥 💀 🍀 👑 Reactions** in real time.
- **🏆 Leaderboards**: Rank everyone or just your friends by **Completion %**, **Globals**, **Rarest Drop**, **Layer Bomb Solo**, **Layer Bomb Multi Wins**, or **Blocks Mined**.

> If you are self-hosting your own Supabase project, run [`supabase/schema.sql`](supabase/schema.sql) in the Supabase SQL Editor to create all tables, RLS policies, and `GRANT` permissions.

---

## 🚀 Installation & Updates

### 🔄 Built-in Updater (Windows & Linux)
Once installed, go to **Settings → Updates → Check for Updates** to download and install the latest GitHub Release automatically (with a rate-limit-free `github.com/releases/latest` fallback).

### 🪟 Windows (Recommended — `.exe` Installer)

1. Download **`rex-companion-v*-windows-x86_64-setup.exe`** from the **[GitHub Releases](https://github.com/gregvreg/rex-companion/releases)** page.
2. Run the installer (no admin rights required — installs per-user with Start Menu shortcuts, bundled `data\rex-table.xlsx`, and a dedicated **`uninstall.exe`** at the install root).
3. Alternatively, download **`rex-companion-v*-windows-x86_64.zip`** for a portable version you can extract and run directly.

### 🐧 Linux — Prebuilt release (no Rust required)

Download the latest **`rex-companion-v*-linux-x86_64.tar.gz`** from the **[GitHub Releases](https://github.com/gregvreg/rex-companion/releases)** page, extract it, and run:

```bash
tar -xzf rex-companion-*-linux-x86_64.tar.gz
cd rex-companion-*-linux-x86_64
./rex-companion
```

### 🛠️ Build from source (Linux & Windows)

#### 1. Install system dependencies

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

> **Optional:** Install `zenity` (GTK) or `kdialog` (KDE) for native file dialogs, and `libnotify` (`notify-send`) for desktop drop notifications.

#### 2. Clone & install

```bash
git clone https://github.com/gregvreg/rex-companion.git
cd rex-companion
./install.sh
```

`install.sh` builds the optimized release binary, installs it to `~/.local/bin/rex-companion`, installs the app icon to both `hicolor` and `pixmaps` with `StartupWMClass=rex-companion` (Wayland/Arch ready), creates the `.desktop` launcher entry, and copies the default `.xlsx` workbook from `data/` into `~/.local/share/rex-reincarnated/`.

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
5. Open **Settings → Discord Tracker** in REx Companion, paste your **Bot Token**, **Channel ID**, optional **Old Tracks Channel ID** (e.g. your personal `#old-tracker-<username>` archive channel), and **Roblox Username**, then click **Sync Full History** (or **Sync Old Tracks** to pull only your archive channel) and enable **Auto-sync** for live updates every 20s.
6. In the **Tracker** tab, sort your merged drop feed by **Newest**, **Oldest** (chronologically by true original find date), or **Rarest**.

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
| `~/.local/share/rex-reincarnated/save.json` | Collection progress, filters, sessions, Discord & Cloud settings, and records |
| `~/.local/share/rex-reincarnated/data-cache.json` | Parsed workbook cache |
| `~/.local/share/rex-reincarnated/*.xlsx` | Installed default workbook |
| `~/.cache/rex-reincarnated/block-images/` | Downloaded block artwork |
| `~/.cache/rex-reincarnated/icons/` | Cached Fandom wiki ore icons |

---

## 🔧 Tech Stack

- 🦀 [Rust](https://www.rust-lang.org/)
- 🎨 [egui](https://github.com/emilk/egui) & [eframe](https://github.com/emilk/egui/tree/master/crates/eframe)
- 📄 [calamine](https://github.com/tafia/calamine) for `.xlsx` parsing
- ☁️ [Supabase](https://supabase.com/) (Auth + PostgreSQL + RLS) for optional Cloud & Social features
