"""Proposte v3 tramite CLI e MCP. Usa esclusivamente profili e librerie temporanei."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(sys.argv[1]).resolve()
FIRST = "boards.agenda-tempo"
SECOND = "boards.alimentazione"


def package(op, **fields):
    return dict(op="package", package_id="aac", command=dict(op=op, **fields))


def fingerprint(folder):
    return {str(p.relative_to(folder)): hashlib.sha256(p.read_bytes()).digest()
            for p in folder.rglob("*") if p.is_file() and p.name != ".editor-generation"}


def scenario(which):
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        resources = base / "resources"
        for folder in ("dictionaries", "symbol-packs/core", "library"):
            shutil.copytree(ROOT / "resources" / folder, resources / folder)
        library = resources / "library"
        before = fingerprint(library)
        data = base / "data"
        personal = data / "library/imported"
        personal.mkdir(parents=True)
        args = ["--dev-library", "--resources", resources, "--data-dir", data, "--access", "admin"]
        subprocess.run([BIN / "caa-cli", *args, "page", "add",
                        library / "boards" / (FIRST + ".caadoc"), "--out", personal / "private.caadoc"],
                       capture_output=True, check=True, timeout=60)
        private = fingerprint(personal)
        assert private

        def call(name, params=None, fail=False, mcp=False):
            params = params or {}
            if mcp:
                req = dict(jsonrpc="2.0", id=1, method="tools/call",
                           params=dict(name="dev_library_" + name, arguments=params))
                response = subprocess.run([BIN / "caa-mcp", *args], input=json.dumps(req) + "\n",
                                          capture_output=True, text=True, check=True, timeout=150)
                result = json.loads(response.stdout)["result"]
                assert bool(result.get("isError")) == fail, str(result)[:180]
                value = result["content"][0]["text"]
            else:
                result = subprocess.run([BIN / "caa-cli", *args, "call", "dev.library." + name,
                                         json.dumps(params)], capture_output=True, text=True, timeout=150)
                assert bool(result.returncode) == fail, result.stderr or result.stdout[:200]
                value = result.stderr if fail else result.stdout
            return value if fail else json.loads(value)

        def search(dev=True, **filters):
            flags = args if dev else [*args[1:], "--no-bridge"]
            return json.loads(subprocess.check_output([BIN / "caa-cli", *flags, "call",
                                                       "library.search", json.dumps(filters)], timeout=60))

        def apply(change, check=False):
            proposal = call("propose", dict(change=change))
            if check:
                assert proposal == call("propose", dict(change=change), mcp=True)
            params = dict(change=change, revision=proposal["revision"], confirm=True)
            if check:
                call("commit", dict(params, confirm=False), fail=True)
            result = call("commit", params, mcp=True)
            assert result["saved"]
            if check:
                call("commit", params, fail=True)
            return result

        inspect = call("propose", dict(change=package("inspect", document_id=FIRST)))
        order = inspect["order"]
        if which == "rights":
            command = package("audit_rights")
            report = call("propose", dict(change=command))
            assert not report["saved"] and not report["distributable"]
            assert report["rights"]["catalog"] == 0
            assert report["rights"]["counts"]["pending"] == len(report["rights"]["items"])
            row = next(r for r in report["rights"]["items"] if r["document_id"]==FIRST)
            record = {k:row[k] for k in ("asset","sha256","document_id")}
            record["note"]="Origine da controllare"
            def review(**kwargs):
                return package("review_asset",record=dict(record,**kwargs))
            call("propose",dict(change=review()),fail=True)
            call("propose",dict(change=review(evidence=None,sha256="0"*64)),fail=True)
            call("propose",dict(change=review(evidence={})),fail=True)
            call("commit",dict(change=command,revision=report["revision"],confirm=True),fail=True)
            assert fingerprint(library)==before
            result = apply(review(evidence=None),True)
            assert not result["distributable"]
            audit = call("propose",dict(change=command),mcp=True)["rights"]
            assert audit["counts"]["blocked"]==1
            fake = dict(author="Autore test",holder="Ente test",source="https://example.org/1",
                        license="Solo test",license_url="https://example.org/test",
                        modifications="Caso di test",constraints="Nessuna diffusione")
            result = apply(review(evidence=fake),True)
            assert result["previous_review"]["note"]==record["note"] and not result["distributable"]
            audit = call("propose",dict(change=command))["rights"]
            assert audit["counts"]["documented"]==1 and not audit["counts"].get("blocked")
            assert {k:v for k,v in fingerprint(library).items() if k != ".editor-packages.json"}==before
        elif which == "family":
            result = call("propose", dict(change=package("audit")))
            audit = result["audit"]
            assert audit["documents"] == 350 and audit["packages"] == 9
            assert not (audit["duplicates"] or audit["orphans"] or audit["unresolved"])
            assert len({d["id"] for d in audit["index"]}) == 350
            assert not result["distributable"] and result["blockers"]
            assert fingerprint(library) == before
            for key, support in ((FIRST, "guidato"), (SECOND, "autonomo")):
                variant = dict(family_id="routine", support=support, local_exception="Non cambiare la voce")
                result = apply(package("link_variant", document_id=key, variant=variant), key == FIRST)
            assert len(result["package"]["variants"]) == 2
            assert search(family_id="aac:routine")["total"] == 2
            assert search(family_id="aac:routine", support="guidato")["items"][0]["id"] == FIRST
            assert search(dev=False, family_id="aac:routine")["total"] == 0
            cover = dict(document_id=FIRST, page_id=inspect["pages"][0])
            assert "<svg" in apply(package("set_cover_page", cover=cover))["cover_svg"]
            error = call("propose", dict(change=dict(op="retire", path=f"library/boards/{FIRST}.caadoc")), fail=True)
            assert "Copertina" in error, error
            for bad in (package("set_cover_page"), package("set_cover_page", cover=dict(cover, page_id="missing")),
                        package("set_alias", alias=FIRST, document_id=FIRST),
                        package("set_dependency", dependency="aac", min_version="1"),
                        package("link_variant", document_id=FIRST, variant=dict(variant, related=["missing"])),
                        package("set_attribution", attribution=dict(author="A", source="", license="L", constraints="C")),
                        package("reorder_path", order=[SECOND, SECOND])):
                call("propose", dict(change=bad), fail=True)
        elif which == "order":
            visible = {p["id"]: p for p in call("packages")}
            assert order == [d["id"] for d in visible["aac"]["documents"]]
            external = visible["agende"]["documents"][0]["id"]
            route = dict(label="A scuola", documents=[FIRST, external])
            path_result = apply(package("set_path", path_id="scuola", path=route))
            assert path_result["package"]["paths"]["scuola"] == route
            hits = search(query=route["label"], limit=2)["items"]
            assert {d["id"] for d in hits} == {FIRST,external}
            assert all(route["label"] in d["activity"]["paths"] for d in hits)
            assert {p["id"]: p["documents"] for p in call("packages")} == {
                key: value["documents"] for key, value in visible.items()}
            reordered = list(reversed(order))
            result = apply(package("reorder_path", order=reordered))
            assert result["order"] == reordered
            apply(package("set_membership", document_id=FIRST, destination="agende"))
            packages = {p["id"]: p for p in call("packages")}
            assert packages["agende"]["documents"][-1]["id"] == FIRST
            assert [d["id"] for d in packages["aac"]["documents"]] == [i for i in reordered if i != FIRST]
            assert sum(p["count"] for p in packages.values()) == 350
            call("propose", dict(change=package("reorder_path", order=order)), fail=True)
        else:
            apply(package("set_package_info", name="Prova locale", description="Test"))
            path = f"library/boards/{SECOND}.caadoc"
            apply(dict(op="retire", path=path))
            assert SECOND not in call("propose", dict(change=package("inspect")))["order"]
            apply(dict(op="restore", path=path))
            assert call("propose", dict(change=package("inspect")))["order"] == order
        history = call("history")
        call("rollback", dict(revision=history["revision"], target=history["entries"][-1]["id"], confirm=True))
        assert fingerprint(library) == before
        assert fingerprint(personal) == private
        print("OK", which, flush=True)


for case in sys.argv[2:] or ("family", "order", "retire", "rights"):
    scenario(case)
