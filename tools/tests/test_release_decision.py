"""ADR de liberação: not_verified só passa com decisão aceita para a versão."""
from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SCRIPT = ROOT / "tools" / "check_release_decision.py"


class ReleaseDecisionTest(unittest.TestCase):
    def run_tool(self, root: Path) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, str(SCRIPT), "--root", str(root), "--json"],
            capture_output=True,
            text=True,
            check=False,
        )

    def make_root(self, decision: str | None) -> tempfile.TemporaryDirectory[str]:
        directory = tempfile.TemporaryDirectory()
        root = Path(directory.name)
        (root / "Cargo.toml").write_text(
            '[workspace.package]\nversion = "0.2.3"\n', encoding="utf-8"
        )
        adr = root / "docs" / "adr"
        adr.mkdir(parents=True)
        if decision is not None:
            (adr / "0001-liberacao-0.2.3-teste.md").write_text(decision, encoding="utf-8")
        return directory

    def test_missing_decision_fails(self) -> None:
        with self.make_root(None) as directory:
            proc = self.run_tool(Path(directory))
        self.assertEqual(proc.returncode, 1)
        payload = json.loads(proc.stdout)
        self.assertEqual(payload["error"]["code"], "release.decision_missing")

    def test_accepted_decision_passes(self) -> None:
        decision = (
            "# ADR\n- Status: aceito\n- Versão: 0.2.3\n- Dono: owner\n"
            "- Validade: 2026-12-31\n\n## Riscos residuais\n\n- sem amostragem\n"
        )
        with self.make_root(decision) as directory:
            proc = self.run_tool(Path(directory))
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        payload = json.loads(proc.stdout)
        self.assertTrue(payload["success"])
        self.assertEqual(payload["data"]["version"], "0.2.3")

    def test_proposed_decision_and_missing_risk_fail(self) -> None:
        decision = (
            "# ADR\n- Status: proposto\n- Versão: 0.2.3\n- Dono: owner\n"
            "- Validade: 2026-12-31\n"
        )
        with self.make_root(decision) as directory:
            proc = self.run_tool(Path(directory))
        self.assertEqual(proc.returncode, 1)
        payload = json.loads(proc.stdout)
        codes = {item["code"] for item in payload["data"]["errors"]}
        self.assertIn("release.decision_status", codes)
        self.assertIn("release.decision_risk", codes)


if __name__ == "__main__":
    unittest.main()
