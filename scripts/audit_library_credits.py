"""Inventario in sola lettura: python3 scripts/audit_library_credits.py > inventario.csv"""

import csv
import hashlib
import json
from pathlib import Path
import sys
import zipfile


ROOT = Path(__file__).resolve().parents[1] / "resources"


def inventory(root):
    manifest = json.loads((root / "library/manifest.json").read_text(encoding="utf-8"))
    for item in manifest["entries"]:
        document = (root / item["path"]).resolve()
        document.relative_to((root / "library").resolve())
        with zipfile.ZipFile(document) as archive:
            credits = json.loads(archive.read("licenses.json")) if "licenses.json" in archive.namelist() else []
            if not isinstance(credits, list):
                raise ValueError(f"{item['id']}: formato licenze non riconosciuto")
            for entry in archive.infolist():
                if entry.is_dir() or not entry.filename.startswith("assets/"):
                    continue
                name = entry.filename.split("/")[-1]
                symbol = name
                for suffix in (".png.b64", ".svg", ".png"):
                    if name.endswith(suffix):
                        symbol = name[:-len(suffix)]
                        break
                matches = [c for c in credits if c.get("symbol_id") == symbol]
                credit = matches[0] if len(matches) == 1 else {}
                # Il prefisso e la presenza di metadati non provano la provenienza.
                yield [item["id"], item["path"], entry.filename,
                       hashlib.sha256(archive.read(entry)).hexdigest(), len(matches),
                       *(credit.get(field) for field in (
                           "pack_name", "author", "rights_holder", "source_url",
                           "license", "license_url", "constraints", "modifications")),
                       "da chiarire"]


if __name__ == "__main__":
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["materiale", "documento", "asset", "sha256", "corrispondenze",
                     "fonte", "autore", "titolare", "url", "licenza", "url_licenza",
                     "vincoli", "modifiche", "stato"])
    writer.writerows(inventory(ROOT))
