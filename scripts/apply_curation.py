#!/usr/bin/env python3
"""Analisi storica in sola lettura. Per le modifiche usare l’Editor universale.
Vedi docs/PIANO_LIBRERIA_EDITOR.md e agent-skill/references/workflows.md.
"""

from __future__ import annotations

import argparse
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LIBRARY = ROOT / "resources" / "library"
MANIFEST = LIBRARY / "manifest.json"
ARCHIVE = ROOT / "templates" / "archive"

# Specifiche ripristinate dopo la curatela: il sistema comunicativo è uno dei
# 30 richiesti dal controllo di completezza ed è un materiale utile.
RESTORED = {"boards.comunicazione-sociale-adulta"}


def archived_ids() -> set[str]:
    ids: set[str] = set()
    for path in ARCHIVE.rglob("*.json"):
        if path.name == "manifest.json":
            continue
        try:
            spec = json.loads(path.read_text(encoding="utf-8"))
        except Exception:
            continue
        spec_id = spec.get("id")
        if isinstance(spec_id, str):
            ids.add(spec_id)
    return ids - RESTORED


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.parse_args()

    raw = subprocess.run(
        ["git", "show", "HEAD:resources/library/manifest.json"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    manifest = json.loads(raw)
    removed = archived_ids()
    entries = manifest.get("entries", [])
    kept = [entry for entry in entries if entry["id"] not in removed]
    dropped = [entry for entry in entries if entry["id"] in removed]

    print(f"manifest: {len(entries)} voci")
    print(f"da mantenere: {len(kept)}")
    print(f"da rimuovere: {len(dropped)}")

    print("Sola lettura. Per ritirare materiali usa l’Editor universale.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
