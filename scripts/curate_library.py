#!/usr/bin/env python3
"""Analisi storica in sola lettura. Per le modifiche usare l’Editor universale.
Vedi docs/PIANO_LIBRERIA_EDITOR.md e agent-skill/references/workflows.md.
"""

from __future__ import annotations

import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LIBRARY = ROOT / "resources" / "library"
MANIFEST = LIBRARY / "manifest.json"
SOURCES = ROOT / "templates" / "sources"
ARCHIVE = ROOT / "templates" / "archive"

CAPS = {
    "worksheet": 70,
    "communication_grid": 45,
    "communication_board": 30,
    "teacch": 30,
    "visual_schedule": 25,
    "social_story": 25,
    "visual_sequence": 22,
    "aba": 20,
    "emotions": 20,
    "printable": 16,
    "autonomy": 14,
    "game": 12,
    "story": 10,
    "activity": 10,
}


def normalize(title: str) -> str:
    text = title.lower().strip()
    text = re.sub(r"[^a-z0-9àèéìòù]+", " ", text)
    return re.sub(r"\s+", " ", text).strip()


def score(entry: dict) -> tuple:
    return (
        1 if entry.get("interactive") else 0,
        int(entry.get("pages") or 0),
        -int(entry.get("missing_symbols") or 0),
        1 if entry.get("featured") else 0,
        int(entry.get("elements") or 0),
    )


def index_sources() -> dict[str, Path]:
    found: dict[str, Path] = {}
    for path in SOURCES.rglob("*.json"):
        if path.name == "manifest.json":
            continue
        try:
            spec = json.loads(path.read_text(encoding="utf-8"))
        except Exception:
            continue
        spec_id = spec.get("id")
        if isinstance(spec_id, str):
            found[spec_id] = path
    return found


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.parse_args()

    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    entries: list[dict] = manifest.get("entries", [])
    sources = index_sources()

    # Un solo materiale per titolo: le versioni a più pagine e interattive
    # sostituiscono i doppioni brevi.
    unique: dict[str, dict] = {}
    for entry in entries:
        key = normalize(entry.get("title", ""))
        current = unique.get(key)
        if current is None or score(entry) > score(current):
            unique[key] = entry

    by_kind: dict[str, list[dict]] = {}
    for entry in unique.values():
        by_kind.setdefault(entry.get("kind", ""), []).append(entry)

    keep: set[str] = set()
    removed: list[dict] = []
    for kind, items in by_kind.items():
        items.sort(key=score, reverse=True)
        cap = CAPS.get(kind, 20)
        for position, entry in enumerate(items):
            if position < cap:
                keep.add(entry["id"])
            else:
                removed.append(entry)

    # I duplicati scartati dal dizionario `unique` vanno rimossi anch'essi.
    for entry in entries:
        if entry["id"] not in {item["id"] for item in unique.values()}:
            removed.append(entry)

    removed = [entry for entry in removed if entry["id"] not in keep]
    removed.sort(key=lambda item: item.get("id", ""))

    print(f"documenti attuali: {len(entries)}")
    print(f"da mantenere:     {len(keep)}")
    print(f"da archiviare:    {len(removed)}")
    for kind, cap in CAPS.items():
        kept = sum(1 for entry in entries if entry.get("kind") == kind and entry["id"] in keep)
        print(f"  {kind:22} {kept:3}/{cap}")

    print("Sola lettura. Per ritirare materiali usa l’Editor universale.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
