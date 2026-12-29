"""Invocato da cargo test --lib design_three_clients -- --ignored su tre copie."""
import json
from pathlib import Path
import subprocess
import sys
from check_design import snapshot


def check(root, binaries):
    path = "library/boards/boards.agenda-tempo.caadoc"
    spec = dict(path=path, page="home", ids=["c1", "c2"], style={"background": "#ffdd88"})
    gui = json.loads((root / "draft.json").read_text())
    original = (root / "cli/resources" / path).read_bytes()
    before = snapshot(root / "cli/resources" / path)
    expected = json.loads(before["document.json"])
    home = next(page for page in expected["universal"]["pages"] if page["id"] == "home")
    assert next(item for item in home["elements"] if item["id"] == "c3")["locked"]
    for item in home["elements"]:
        if item["id"] in spec["ids"]:
            item["style"].update(spec["style"])

    def normalize(doc):
        doc.pop("saved_at", None)
        doc["universal"].pop("updated_at", None)
        return doc

    def verify(resources):
        actual = snapshot(resources / path)
        assert before.keys() == actual.keys()
        assert normalize(json.loads(actual["document.json"])) == normalize(expected), resources
        for key in actual.keys() - {"manifest.json", "document.json"}:
            assert actual[key] == before[key], key
        manifest = [json.loads(data["manifest.json"]) for data in (before, actual)]
        for metadata in manifest:
            metadata.pop("saved_at", None)
        assert manifest[0] == manifest[1], manifest[0].keys()

    # Confronta la GUI con la copia ancora intatta per il catalogo.
    catalog = (root / "cli/resources/library/manifest.json").read_bytes()
    preview = (root / "gui/resources/library/previews/boards.agenda-tempo.svg").read_bytes()
    for client in ("cli", "mcp"):
        resources = root / client / "resources"
        args = ["--dev-library", "--resources", resources, "--data-dir", root / client / "data",
                "--access", "admin"]

        def call(name, params, error=None):
            if client == "cli":
                result = subprocess.run([binaries / "caa-cli", *args, "call", "dev.library." + name,
                                         json.dumps(params)], capture_output=True, text=True, timeout=60)
                assert bool(result.returncode) == bool(error), result.stderr
                text = result.stderr if error else result.stdout
            else:
                request = dict(jsonrpc="2.0", id=1, method="tools/call",
                               params=dict(name="dev_library_" + name, arguments=params))
                response = subprocess.run([binaries / "caa-mcp", *args], input=json.dumps(request) + "\n",
                                          capture_output=True, text=True, check=True, timeout=60)
                result = json.loads(response.stdout)["result"]
                assert bool(result.get("isError")) == bool(error), str(result)[:160]
                text = result["content"][0]["text"]
            if error:
                assert error in text, text[:200]
                return
            return json.loads(text)

        for item, error in zip(["missing", "c3"], gui["errors"]):
            call("design_preview", dict(spec, ids=["c1", item]), error)
        draft = call("design_preview", spec)
        for key, value in gui["draft"].items():
            assert draft[key] == value, key
        assert len(draft["changes"]) == 2 and draft["before_svg"] != draft["svg"]
        approved = dict(spec, revision=draft["revision"], confirm=True)
        assert call("design_apply", approved)["saved"]
        call("design_apply", approved, "Documento o proposta cambiati")
        verify(resources)
        assert (resources / "library/previews/boards.agenda-tempo.svg").read_bytes() == preview
        assert (resources / "library/manifest.json").read_bytes() == catalog
        history = call("history", {})
        assert len(history["entries"]) == 1
        call("rollback", dict(revision=history["revision"], target=history["revision"], confirm=True))
        assert (resources / path).read_bytes() == original
    verify(root / "gui/resources")
    assert (root / "gui/resources/library/manifest.json").read_bytes() == catalog


if __name__ == "__main__":
    check(*map(Path, sys.argv[1:]))
