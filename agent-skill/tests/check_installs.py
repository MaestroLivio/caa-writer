"""Installazione offline, isolamento tra profili e ripristino via CLI e MCP."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(sys.argv[1]).resolve()
RES = ROOT / "resources"


def flags(data):
    return ["--resources", RES, "--data-dir", data, "--access", "admin", "--no-bridge"]


def cli(data, name, **params):
    reply = subprocess.run([BIN / "caa-cli", *flags(data), "call", name, json.dumps(params)],
                           capture_output=True, text=True, timeout=90)
    assert not reply.returncode, reply.stderr or reply.stdout[:250]
    return json.loads(reply.stdout)


def restore(data, revision, fail=False):
    request = dict(jsonrpc="2.0", id=1, method="tools/call",
                   params=dict(name="library_packages_rollback", arguments=dict(revision=revision, confirm=True)))
    reply = subprocess.run([BIN / "caa-mcp", *flags(data)], input=json.dumps(request)+"\n",
                           capture_output=True, text=True, timeout=90)
    assert not reply.returncode, reply.stderr
    result = json.loads(reply.stdout)["result"]
    assert bool(result.get("isError")) == fail, str(result)[:200]
    if fail:
        assert "cambiata" in str(result)


def revision(data):
    return (cli(data, "library.packages.status").get("rollback") or {}).get("revision")


with tempfile.TemporaryDirectory() as tmp:
    a, b = [Path(tmp) / profile for profile in ("a", "b")]
    private = a / "library/imported/private.caadoc"
    private.parent.mkdir(parents=True)
    subprocess.run([BIN / "caa-cli", *flags(a), "page", "add",
                    RES / "library/boards/boards.agenda-tempo.caadoc", "--out", private],
                   check=True, capture_output=True, timeout=90)
    before = private.read_bytes()
    params = dict(id="stampabili", source="inclusa", confirm=True)
    for profile in (a, b):
        result = cli(profile, "library.update_package", **params)
        assert result["updated"] and result["copied"] > 0
    ra, rb = revision(a), revision(b)
    assert ra and rb and ra != rb
    assert not cli(a, "library.update_package", **params)["updated"]
    assert revision(a) == ra
    def first_item(profile):
        return cli(profile, "library.search", category="stampabili", limit=1)["items"][0]

    installed = first_item(a)
    assert installed["path"].startswith("library/.release-")
    assert (a / installed["path"]).is_file() and (a / installed["preview"]).is_file()
    restore(a, rb, fail=True)
    assert revision(a) == ra
    restore(a, ra)
    assert not revision(a) and revision(b) == rb
    bundled = first_item(a)
    assert bundled["id"] == installed["id"] and (RES / bundled["path"]).is_file()
    assert before and private.read_bytes() == before
    print("OK · due profili, copia personalizzata, installazione ripetuta e ripristino MCP")
