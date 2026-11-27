# REx: Reincarnated Companion

**A native desktop companion for REx: Reincarnated.** Browse blocks, track your collection, calculate variant odds, and keep your progress close at hand.

Built with Rust and [egui](https://github.com/emilk/egui) for Linux desktops.

## Features

- **Block encyclopedia** — search and filter by world, rarity tier, and event status. Rarity sorting keeps tiers together, then sorts blocks within each tier.
- **Wiki artwork** — load each block's lead image from the REx: Reincarnated Fandom wiki. Animated GIFs are supported and images are cached locally.
- **Custom image sources** — override a block's wiki page or paste a direct image URL, including a GIF. Open both fields from the link icon in the block details.
- **Completionist and badges** — mark collected blocks, track progress by world and layer, and earn completion badges.
- **Mini-games** — identify blocks from spawn messages, compare rarity, or try the mining simulator.
- **Inventory and stats** — record simulated drops, track discoveries, and keep mini-game records.
- **Saved preferences** — encyclopedia filters, custom image links, completion, inventory, and records are stored locally and restored on the next launch.
- **Native Wayland and X11 support**.

## Variant odds

The workbook's base rarity and rarity tier are used to calculate Ionized and Spectral odds. If the workbook provides explicit variant odds, those values take precedence. Otherwise, the companion multiplies base rarity by the tier multipliers below:

| Rarity tier | Ionized | Spectral |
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

## Data source

The spreadsheet is the source of block names, base rarity, rarity tier, world, layer, cave, and any optional event or variant data it contains. The app does not invent missing event data.

By default, the app selects the most recently modified `.xlsx` file in:

```text
/home/greg/Documents/Rex/rex-table/xlsx/
```

The normalized workbook should include these columns:

| Required | Optional |
| --- | --- |
| `Block Name`, `Rarity`, `Rarity Tier`, `World`, `Layer` | `Cave`, `Ionized`, `Spectral`, `Spawn Message` |

An explicit workbook path overrides automatic discovery. The data cache is refreshed when the workbook path, modification time, or file size changes.

## Build and run

Install Rust and the Linux development libraries, then build from the project directory:

```bash
cargo build --release
```

Launch with the default workbook:

```bash
cargo run --release
```

Or pass a workbook explicitly:

```bash
cargo run --release -- "/path/to/rex-table.xlsx"
```

### Inspect workbook data

After building, use the binary to inspect the workbook or list its blocks:

```bash
./target/release/rex-companion --inspect-data "/path/to/rex-table.xlsx"
./target/release/rex-companion --list-blocks "/path/to/rex-table.xlsx"
```

## Arch Linux installation

The project includes an installation helper for the author's Arch Linux setup. It checks for Rust and these system packages, builds the release binary, installs a desktop entry, and copies the latest workbook into the app's data directory:

```bash
sudo pacman -S rust base-devel pkgconf libxkbcommon wayland libx11 mesa
./install.sh
```

The helper expects the workbook folder shown above and a Hyprland Lua keybind file at `~/.config/hypr/config/keybinds.lua`. When that file exists, it configures **Super + P** for REx and **Super + Space** for the Serpantinum launcher. Review `install.sh` and adjust its paths and keybindings if your setup differs.

To remove the installed binary and desktop entry:

```bash
./uninstall.sh
```

Your save data and downloaded workbook are kept under `~/.local/share/rex-reincarnated/`.

## Local files

| Path | Contents |
| --- | --- |
| `~/.local/share/rex-reincarnated/save.json` | Completion, filters, custom links, inventory, and records |
| `~/.local/share/rex-reincarnated/data-cache.json` | Parsed workbook data |
| `~/.cache/rex-reincarnated/block-images/` | Downloaded block artwork |

## Tech stack

- Rust
- [egui](https://github.com/emilk/egui) / [eframe](https://github.com/emilk/egui/tree/master/crates/eframe)
- [Calamine](https://github.com/tafia/calamine) for Excel workbook parsing
