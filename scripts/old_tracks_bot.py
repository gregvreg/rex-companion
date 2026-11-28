#!/usr/bin/env python3
"""
Bot / script CLI pour réécrire d'anciens tracks REx depuis un ou plusieurs fichiers .har
(exportés depuis la recherche Discord dans le navigateur) vers un salon Discord `#old-tracks`.

Zéro dépendance externe (Python 3 uniquement).

Exemples d'utilisation :
  # Tester sans rien envoyer (dry-run) :
  python3 scripts/old_tracks_bot.py --dry-run old-tracks-gregosinges

  # Envoyer vers le salon #old-tracks :
  python3 scripts/old_tracks_bot.py --token "TON_BOT_TOKEN" --channel "ID_SALON_OLD_TRACKS" old-tracks-gregosinges

  # Envoyer plusieurs fichiers .har (les tiens + ceux de tes potes) ou tout un dossier :
  python3 scripts/old_tracks_bot.py --token "TON_BOT_TOKEN" --channel "ID_SALON_OLD_TRACKS" ./dossier_hars/

  # Ne poster que les tracks avant une date donnée (ex: date de début de ton bot relais) :
  python3 scripts/old_tracks_bot.py --token "TON_BOT_TOKEN" --channel "ID_SALON_OLD_TRACKS" --before 2026-01-15 old-tracks-gregosinges

Tu peux aussi définir les variables d'environnement DISCORD_BOT_TOKEN et DISCORD_CHANNEL_ID.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path
from typing import Any

DISCORD_API_BASE = "https://discord.com/api/v10"
USER_AGENT = "REx-OldTracks-Importer/1.0"
ORIGINAL_ID_RE = re.compile(r"Original ID:\s*(\d+)")
ALLOWED_EMBED_KEYS = (
    "title",
    "description",
    "url",
    "color",
    "fields",
    "thumbnail",
    "image",
    "author",
)


def collect_har_files(paths: list[str]) -> list[Path]:
    files: list[Path] = []
    for raw in paths:
        p = Path(raw)
        if not p.exists():
            print(f"[!] Introuvable : {p}", file=sys.stderr)
            continue
        if p.is_dir():
            for child in sorted(p.iterdir()):
                if child.is_file() and not child.name.startswith("."):
                    files.append(child)
        else:
            files.append(p)
    return files


def extract_tracks_from_har(path: Path) -> dict[str, dict[str, Any]]:
    """Extrait tous les messages 'hit' avec embeds depuis les réponses /messages/search d'un .har."""
    with path.open("r", encoding="utf-8") as f:
        har = json.load(f)

    entries = har.get("log", {}).get("entries", [])
    tracks: dict[str, dict[str, Any]] = {}

    for entry in entries:
        url = entry.get("request", {}).get("url", "")
        status = entry.get("response", {}).get("status")
        if "/messages/search" not in url or status != 200:
            continue

        content = entry.get("response", {}).get("content", {})
        text = content.get("text")
        if not text:
            continue

        try:
            payload = json.loads(text)
        except json.JSONDecodeError:
            continue

        for group in payload.get("messages", []):
            if not isinstance(group, list):
                continue
            for msg in group:
                if not isinstance(msg, dict):
                    continue
                if not msg.get("hit"):
                    continue
                embeds = msg.get("embeds")
                msg_id = msg.get("id")
                if not msg_id or not embeds:
                    continue
                tracks[str(msg_id)] = {
                    "id": str(msg_id),
                    "timestamp": msg.get("timestamp", ""),
                    "embeds": embeds,
                }

    return tracks


def build_clean_embeds(track: dict[str, Any]) -> list[dict[str, Any]]:
    """Nettoie les embeds du .har pour qu'ils soient valides pour l'API Discord et garde la date + l'ID d'origine."""
    clean_embeds: list[dict[str, Any]] = []
    msg_id = track["id"]
    timestamp = track.get("timestamp", "")

    for raw_embed in track["embeds"]:
        embed: dict[str, Any] = {}
        for key in ALLOWED_EMBED_KEYS:
            if key in raw_embed and raw_embed[key] is not None:
                embed[key] = raw_embed[key]

        if "fields" in embed and isinstance(embed["fields"], list):
            embed["fields"] = [
                {
                    "name": str(fld.get("name", ""))[:256] or "\u200b",
                    "value": str(fld.get("value", ""))[:1024] or "\u200b",
                    "inline": bool(fld.get("inline", False)),
                }
                for fld in embed["fields"][:25]
            ]

        if timestamp:
            embed["timestamp"] = timestamp

        embed["footer"] = {"text": f"Original ID: {msg_id}"}
        clean_embeds.append(embed)

    return clean_embeds[:10]


def discord_request(
    method: str,
    url: str,
    token: str,
    payload: dict[str, Any] | None = None,
) -> tuple[int, dict[str, str], bytes]:
    headers = {
        "Authorization": f"Bot {token}",
        "User-Agent": USER_AGENT,
        "Accept": "application/json",
    }
    data: bytes | None = None
    if payload is not None:
        headers["Content-Type"] = "application/json"
        data = json.dumps(payload, ensure_ascii=False).encode("utf-8")

    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=20) as resp:
            resp_headers = {k.lower(): v for k, v in resp.headers.items()}
            return resp.status, resp_headers, resp.read()
    except urllib.error.HTTPError as err:
        resp_headers = {k.lower(): v for k, v in err.headers.items()}
        return err.code, resp_headers, err.read()


def fetch_existing_original_ids(token: str, channel_id: str, max_pages: int = 200) -> set[str]:
    """Scanne le salon #old-tracks pour récupérer les Original ID déjà postés et éviter les doublons."""
    existing: set[str] = set()
    before: str | None = None

    for _ in range(max_pages):
        url = f"{DISCORD_API_BASE}/channels/{channel_id}/messages?limit=100"
        if before:
            url += f"&before={before}"

        for attempt in range(4):
            status, headers, body = discord_request("GET", url, token)
            if status == 429:
                wait = _parse_retry_after(headers, body)
                time.sleep(wait)
                continue
            break
        else:
            raise RuntimeError("Trop de rate-limits (429) pendant le scan du salon.")

        if status != 200:
            raise RuntimeError(f"Erreur Discord {status} lors de la lecture du salon : {body.decode('utf-8', 'replace')}")

        messages = json.loads(body.decode("utf-8"))
        if not messages:
            break

        for msg in messages:
            for emb in msg.get("embeds", []):
                footer_text = (emb.get("footer") or {}).get("text", "")
                m = ORIGINAL_ID_RE.search(footer_text)
                if m:
                    existing.add(m.group(1))

        if len(messages) < 100:
            break

        oldest_id = min((m["id"] for m in messages), key=int)
        if oldest_id == before:
            break
        before = oldest_id
        time.sleep(0.25)

    return existing


def _parse_retry_after(headers: dict[str, str], body: bytes) -> float:
    try:
        data = json.loads(body.decode("utf-8"))
        if "retry_after" in data:
            return max(0.5, float(data["retry_after"]) + 0.15)
    except Exception:
        pass
    if "retry-after" in headers:
        try:
            return max(0.5, float(headers["retry-after"]) + 0.15)
        except ValueError:
            pass
    return 2.0


def post_track(token: str, channel_id: str, track: dict[str, Any]) -> None:
    url = f"{DISCORD_API_BASE}/channels/{channel_id}/messages"
    payload = {"embeds": build_clean_embeds(track)}

    for attempt in range(5):
        status, headers, body = discord_request("POST", url, token, payload)
        if status in (200, 201):
            remaining = headers.get("x-ratelimit-remaining")
            reset_after = headers.get("x-ratelimit-reset-after")
            if remaining == "0" and reset_after:
                try:
                    time.sleep(max(0.2, float(reset_after) + 0.1))
                except ValueError:
                    time.sleep(1.0)
            else:
                time.sleep(0.35)
            return

        if status == 429:
            wait = _parse_retry_after(headers, body)
            print(f"  [rate-limit 429] pause de {wait:.2f}s...", file=sys.stderr)
            time.sleep(wait)
            continue

        if status >= 500 and attempt < 4:
            time.sleep(2.0 * (attempt + 1))
            continue

        raise RuntimeError(
            f"Erreur Discord {status} sur message {track['id']} : {body.decode('utf-8', 'replace')}"
        )

    raise RuntimeError(f"Échec après plusieurs tentatives pour le message {track['id']}")


def load_state(state_path: Path) -> set[str]:
    if not state_path.exists():
        return set()
    try:
        data = json.loads(state_path.read_text(encoding="utf-8"))
        if isinstance(data, list):
            return {str(x) for x in data}
    except Exception:
        pass
    return set()


def save_state(state_path: Path, posted_ids: set[str]) -> None:
    state_path.write_text(
        json.dumps(sorted(posted_ids, key=int), indent=2),
        encoding="utf-8",
    )


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Réécrit d'anciens tracks REx (.har Discord) dans un salon Discord #old-tracks."
    )
    parser.add_argument(
        "inputs",
        nargs="+",
        help="Un ou plusieurs fichiers .har (ou dossiers contenant des .har).",
    )
    parser.add_argument(
        "--token",
        default=os.environ.get("DISCORD_BOT_TOKEN", ""),
        help="Token du bot Discord (ou variable d'env DISCORD_BOT_TOKEN).",
    )
    parser.add_argument(
        "--channel",
        default=os.environ.get("DISCORD_CHANNEL_ID", ""),
        help="ID numérique du salon #old-tracks (ou variable d'env DISCORD_CHANNEL_ID).",
    )
    parser.add_argument(
        "--before",
        default="",
        help="Optionnel : ne garder que les tracks strictement avant cette date ISO (ex: 2026-01-15).",
    )
    parser.add_argument(
        "--state-file",
        default=".old_tracks_posted.json",
        help="Fichier local mémorisant les IDs déjà postés pour reprise après interruption.",
    )
    parser.add_argument(
        "--no-channel-scan",
        action="store_true",
        help="Ne pas scanner les messages déjà présents dans #old-tracks avant l'envoi.",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Analyse les fichiers .har et affiche le résumé sans rien envoyer sur Discord.",
    )
    args = parser.parse_args()

    har_files = collect_har_files(args.inputs)
    if not har_files:
        print("Aucun fichier .har valide trouvé.", file=sys.stderr)
        return 1

    all_tracks: dict[str, dict[str, Any]] = {}
    for path in har_files:
        try:
            extracted = extract_tracks_from_har(path)
            print(f"[HAR] {path.name} -> {len(extracted)} tracks uniques")
            all_tracks.update(extracted)
        except Exception as exc:
            print(f"[!] Impossible de lire {path} : {exc}", file=sys.stderr)

    if not all_tracks:
        print("Aucun track trouvé dans les fichiers fournis.")
        return 0

    ordered = sorted(all_tracks.values(), key=lambda t: int(t["id"]))
    if args.before:
        before_prefix = args.before.strip()
        ordered = [t for t in ordered if t.get("timestamp", "") < before_prefix]
        print(f"[Filtre --before {before_prefix}] -> {len(ordered)} tracks conservés")

    if not ordered:
        print("Aucun track restant après filtrage.")
        return 0

    print(
        f"\nTotal fusionné : {len(ordered)} tracks "
        f"(du {ordered[0]['timestamp'][:10]} au {ordered[-1]['timestamp'][:10]})"
    )

    if args.dry_run:
        print("\nAperçu des 3 premiers tracks :")
        for t in ordered[:3]:
            title = (t["embeds"][0].get("title") or "").replace("**", "")
            print(f"  - [{t['timestamp'][:10]}] {title} (ID {t['id']})")
        print("\nMode --dry-run actif : rien n'a été envoyé sur Discord.")
        return 0

    token = args.token.strip()
    channel_id = args.channel.strip()
    if not token:
        print("Erreur : fournis --token ou la variable DISCORD_BOT_TOKEN.", file=sys.stderr)
        return 1
    if not channel_id or not channel_id.isdigit():
        print("Erreur : fournis un --channel numérique (ID du salon #old-tracks).", file=sys.stderr)
        return 1

    state_path = Path(args.state_file)
    already_posted = load_state(state_path)

    if not args.no_channel_scan:
        print(f"Scan du salon {channel_id} pour éviter les doublons...")
        channel_ids = fetch_existing_original_ids(token, channel_id)
        already_posted.update(channel_ids)
        print(f"  -> {len(channel_ids)} tracks déjà présents dans le salon.")

    to_post = [t for t in ordered if t["id"] not in already_posted]
    skipped = len(ordered) - len(to_post)
    if skipped:
        print(f"{skipped} tracks déjà postés (ignorés).")

    if not to_post:
        print("Tout est déjà présent dans #old-tracks, rien à envoyer !")
        return 0

    print(f"Envoi de {len(to_post)} tracks vers le salon {channel_id} (du plus ancien au plus récent)...")
    sent = 0
    try:
        for idx, track in enumerate(to_post, start=1):
            post_track(token, channel_id, track)
            already_posted.add(track["id"])
            sent += 1
            if idx % 10 == 0 or idx == len(to_post):
                save_state(state_path, already_posted)
                title = (track["embeds"][0].get("title") or "").replace("**", "")
                print(f"  [{idx}/{len(to_post)}] {track['timestamp'][:10]} — {title}")
    except KeyboardInterrupt:
        save_state(state_path, already_posted)
        print(f"\nInterrompu par l'utilisateur après {sent} envois. Progression sauvegardée dans {state_path}.")
        return 130
    except Exception as exc:
        save_state(state_path, already_posted)
        print(f"\nErreur après {sent} envois : {exc}", file=sys.stderr)
        print(f"Progression sauvegardée dans {state_path} : relance simplement la commande pour reprendre.")
        return 1

    save_state(state_path, already_posted)
    print(f"\nTerminé ! {sent} tracks ajoutés dans #old-tracks.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
