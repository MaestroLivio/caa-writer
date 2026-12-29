"""Confronta gli SVG incorporati con il pacchetto locale senza modificare i documenti."""
import argparse
from collections import Counter, defaultdict
import csv
import hashlib
import json
from pathlib import Path
import sys

from audit_library_credits import ROOT, inventory


def compare(pack):
    manifest = json.loads((pack / "manifest.json").read_text(encoding="utf-8"))
    if manifest["pack"]["id"] != "arasaac":
        raise ValueError("Pacchetto diverso da ARASAAC")
    index = defaultdict(set)
    by_name = {}
    seen = set()
    for symbol in manifest["symbols"]:
        number = int(symbol["arasaac_id"])
        by_name[symbol["id"] + ".svg"] = number
        if number in seen:
            continue
        seen.add(number)
        data = (pack / "svg" / f"picto_{number}.svg").read_bytes()
        index[hashlib.sha256(data).hexdigest()].add(number)
    rows = Counter((row[3], Path(row[2]).name) for row in inventory(ROOT)
                   if Path(row[2]).name.startswith("arasaac."))
    for (digest, name), count in sorted(rows.items()):
        candidates = sorted(index.get(digest, ()))
        expected = by_name.get(name)
        if not candidates:
            result = "senza corrispondenza"
        elif len(candidates) > 1:
            result = "più ID identici"
        elif expected is None:
            result = "solo contenuto"
        elif expected != candidates[0]:
            result = "ID discordante"
        else:
            result = "ID e contenuto"
        yield [digest, name, count, expected, "|".join(map(str, candidates)), result, "da verificare"]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pack", type=Path)
    args = parser.parse_args()
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["sha256", "nome", "occorrenze", "id_locale", "id_svg_identico", "esito", "diritti"])
    writer.writerows(compare(args.pack))
