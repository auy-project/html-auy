"""Evidência exclusion-evidence/1: not_verified é honesto; pass/fail exigem amostra."""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))

import semantic_evidence  # noqa: E402


def evidence(**overrides: object) -> dict[str, object]:
    raw: dict[str, object] = {
        "schema": "exclusion-evidence/1",
        "task_id": "field-error-announcement",
        "layer": "interface",
        "population": "pessoas que usam leitor de tela",
        "assistive_tech": "leitor de tela",
        "level": "E1",
        "success": False,
        "time_ms": 0,
        "errors": 0,
        "assistance_needed": 0,
        "steps_added": 0,
        "barrier_codes": ["nao-medido"],
        "baseline": {"version": "0.2.0", "success": False},
        "facilitator": "pendente",
        "git_sha": "97078cc",
        "consent_ref": "pendente",
        "status": "not_verified",
        "notes": "sem amostragem real",
    }
    raw.update(overrides)
    return raw


class SemanticEvidenceTest(unittest.TestCase):
    def test_not_verified_is_valid_and_reported_as_not_verified(self) -> None:
        errors, summary = semantic_evidence.validate(evidence())
        self.assertEqual(errors, [])
        self.assertEqual(summary["gate"], "not_verified")
        self.assertEqual(summary["status"], "not_verified")

    def test_pass_with_e0_is_rejected(self) -> None:
        errors, _ = semantic_evidence.validate(evidence(status="pass", level="E0"))
        self.assertTrue(any(e["code"] == "evidence.level" for e in errors))

    def test_schema_and_fields_are_enforced(self) -> None:
        errors, _ = semantic_evidence.validate(evidence(schema="evidence.semantic/1"))
        self.assertTrue(any(e["code"] == "evidence.schema" for e in errors))
        missing = evidence()
        del missing["facilitator"]
        errors, _ = semantic_evidence.validate(missing)
        self.assertTrue(any(e["code"] == "evidence.fields" for e in errors))

    def test_observed_level_requires_real_identity(self) -> None:
        errors, _ = semantic_evidence.validate(evidence(status="fail", level="E2", success=True))
        self.assertEqual(errors, [])

    def test_cli_reports_not_verified_as_warning_not_error(self) -> None:
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        path = Path(directory.name) / "pending.json"
        path.write_text(json.dumps(evidence()), encoding="utf-8")
        result = subprocess.run(
            [sys.executable, str(TOOLS / "semantic_evidence.py"), "validate", str(path), "--json"],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        payload = json.loads(result.stdout)
        self.assertTrue(payload["success"])
        self.assertIsNone(payload["error"])
        self.assertEqual(payload["data"]["not_verified"], 1)
        self.assertEqual(payload["warnings"][0]["code"], "evidence.not_verified")
        self.assertEqual(len(result.stdout.strip().splitlines()), 1)


if __name__ == "__main__":
    unittest.main()
