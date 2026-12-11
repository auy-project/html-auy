"""Evidência semântica: pending é honesto; observed exige artefato real."""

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
        "schema": "evidence.semantic/1",
        "task": "campo com erro anunciado",
        "participants": [],
        "assistive_tech": [],
        "divergence": [],
        "decision": "manual/skip",
        "diff_path": "",
        "status": "pending",
    }
    raw.update(overrides)
    return raw


class SemanticEvidenceTest(unittest.TestCase):
    def test_pending_is_valid_and_reported_as_skip(self) -> None:
        errors, summary = semantic_evidence.validate(evidence())
        self.assertEqual(errors, [])
        self.assertEqual(summary["gate"], "manual/skip")
        self.assertEqual(summary["participants"], 0)

    def test_pending_cannot_claim_observation(self) -> None:
        errors, _ = semantic_evidence.validate(evidence(decision="aprovado por NVDA"))
        self.assertTrue(any(e["code"] == "evidence.decision" for e in errors))

    def test_observed_requires_existing_artifact(self) -> None:
        errors, _ = semantic_evidence.validate(evidence(status="observed", diff_path="/no/such/file"))
        self.assertTrue(any(e["code"] == "evidence.artifact" for e in errors))
        with tempfile.TemporaryDirectory() as directory:
            artifact = Path(directory) / "sample.json"
            artifact.write_text("{}", encoding="utf-8")
            errors, summary = semantic_evidence.validate(evidence(
                status="observed", diff_path=str(artifact), decision="aceito"
            ))
            self.assertEqual(errors, [])
            self.assertEqual(summary["gate"], "observed")

    def test_no_participants_are_invented(self) -> None:
        errors, summary = semantic_evidence.validate(evidence())
        self.assertEqual(errors, [])
        self.assertEqual(summary["participants"], 0)
        self.assertEqual(summary["assistive_tech"], 0)

    def test_cli_reports_pending_as_warning_not_error(self) -> None:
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
        self.assertEqual(payload["data"]["pending"], 1)
        self.assertEqual(payload["warnings"][0]["code"], "evidence.pending")
        self.assertEqual(len(result.stdout.strip().splitlines()), 1)


if __name__ == "__main__":
    unittest.main()
