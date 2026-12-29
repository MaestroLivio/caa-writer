"""Coerenza fra ricerca CLI, dispatch e MCP sul catalogo v2, solo lettura."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[2]
binary = Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory() as tmp:
    args = ["--resources", root / "resources", "--data-dir", tmp, "--access", "read"]

    def cli(*command):
        return json.loads(subprocess.check_output([binary / "caa-cli", *args, *command], timeout=60))

    def search(**kwargs):
        return cli("call", "library.search", json.dumps(kwargs))

    text = "preparare lo zaino"
    result = search(query=text, printable=True, limit=4)
    a, b, c, d = result["items"]
    family = a["activity"]["family_id"]
    assert family and family == b["activity"]["family_id"]
    assert {c["id"], d["id"]} == set(a["activity"]["related"])
    assert all("<svg" in item["preview_svg"] for item in result["items"])
    params = dict(family_id=family, support="checklist", printable=True)
    by_command = cli("library", "search", "--family-id", family, "--support", "checklist", "--printable")
    assert by_command["total"] == 1
    assert by_command == search(**params) == search(query=params)
    assert search(family_id=family, printable=False)["total"] == 0
    requests = [dict(jsonrpc="2.0", id=i, method="tools/call",
                     params=dict(name="library_search", arguments=q)) for i, q in enumerate(
                         [dict(query=text, printable=True, limit=4), params], 1)]
    response = subprocess.run([binary / "caa-mcp", *args],
                              input="".join(json.dumps(q) + "\n" for q in requests),
                              capture_output=True, text=True, timeout=90, check=True)
    values = [json.loads(json.loads(line)["result"]["content"][0]["text"]) for line in response.stdout.splitlines()]
    assert values == [result, by_command]
    print("OK ricerca CLI, MCP, famiglia, supporto, stampa e anteprime")
