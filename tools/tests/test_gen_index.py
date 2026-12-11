"""Índice derivado: schema, determinismo do hash e detecção de drift."""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))

import gen_index  # noqa: E402

MANIFEST = """---
id: demo
token: demo
owner: owner-1
summary: Manifesto de teste.
public:
  contracts:
    - demo::Api
  events: []
data:
  tables: []
  migrations: []
commands:
  test: demo test
---

# Demo
"""


class GenIndexTest(unittest.TestCase):
    def setUp(self) -> None:
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        (self.root / "MODULE.md").write_text(MANIFEST, encoding="utf-8")

    def test_schema_and_parsed_contract(self) -> None:
        index = gen_index.build_index(self.root)
        self.assertEqual(index["schema"], "index/1")
        self.assertEqual(index["manifestsHash"].split(":", 1)[0], "sha256")
        module = index["modules"][0]
        self.assertEqual(module["id"], "demo")
        self.assertEqual(module["owner"], "owner-1")
        self.assertEqual(module["public_contracts"], ["demo::Api"])
        self.assertEqual(module["published_events"], [])
        self.assertEqual(module["data"], {"tables": []})
        self.assertEqual(module["commands"]["test"], "demo test")

    def test_hash_is_deterministic_and_content_sensitive(self) -> None:
        first = gen_index.manifests_hash(gen_index.module_paths(self.root), self.root)
        second = gen_index.manifests_hash(gen_index.module_paths(self.root), self.root)
        self.assertEqual(first, second)
        manifest = self.root / "MODULE.md"
        manifest.write_text(MANIFEST.replace("owner-1", "owner-2"), encoding="utf-8")
        self.assertNotEqual(
            first, gen_index.manifests_hash(gen_index.module_paths(self.root), self.root)
        )

    def test_all_module_files_are_indexed(self) -> None:
        nested = self.root / "child"
        nested.mkdir()
        (nested / "MODULE.md").write_text(
            MANIFEST.replace("id: demo", "id: child").replace("token: demo", "token: child"),
            encoding="utf-8",
        )
        index = gen_index.build_index(self.root)
        self.assertEqual(sorted(m["id"] for m in index["modules"]), ["child", "demo"])

    def test_check_detects_stale_index(self) -> None:
        base = [sys.executable, str(TOOLS / "gen_index.py"), "--root", str(self.root)]
        self.assertEqual(subprocess.run(base, capture_output=True).returncode, 0)
        fresh = subprocess.run(base + ["--check", "--json"], capture_output=True, text=True)
        self.assertEqual(fresh.returncode, 0)
        self.assertTrue(json.loads(fresh.stdout)["success"])
        (self.root / "MODULE.md").write_text(
            MANIFEST.replace("demo test", "demo other"), encoding="utf-8"
        )
        stale = subprocess.run(base + ["--check", "--json"], capture_output=True, text=True)
        self.assertEqual(stale.returncode, 4)
        payload = json.loads(stale.stdout)
        self.assertEqual(payload["error"]["code"], "index.stale")
        self.assertTrue(payload["data"]["stale"])

    def test_missing_manifest_is_schema_error(self) -> None:
        (self.root / "MODULE.md").unlink()
        result = subprocess.run(
            [sys.executable, str(TOOLS / "gen_index.py"), "--root", str(self.root), "--json"],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(result.returncode, 8)
        self.assertEqual(json.loads(result.stdout)["error"]["code"], "index.invalid")


if __name__ == "__main__":
    unittest.main()
