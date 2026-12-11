"""Medição de agente: campos obrigatórios, julgamento externo e agregação."""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))

import agent_measure  # noqa: E402


def record(**overrides: object) -> dict[str, object]:
    raw: dict[str, object] = {
        "schema": "agent-measure/1",
        "task_id": "t-1",
        "language": "pt-BR",
        "git_sha": "abc123",
        "image_digest": "sha256:img",
        "runtime": "codex",
        "ctx_bytes": 4096,
        "output_tokens": 800,
        "files_opened": 3,
        "turns": 2,
        "correct_decisions": 2,
        "verification_latency_ms": 100,
        "status": "pass",
        "repo_verify": "sha256:verify-report",
        "notes": "",
    }
    raw.update(overrides)
    return raw


class AgentMeasureTest(unittest.TestCase):
    def test_full_record_is_valid(self) -> None:
        self.assertEqual(agent_measure.validate_record(record()), [])
        self.assertEqual(len(agent_measure.FIELDS), 15)

    def test_repo_verify_hash_and_observed_status_are_required(self) -> None:
        errors = agent_measure.validate_record(record(status="success", repo_verify=True))
        codes = {e["code"] for e in errors}
        self.assertIn("measure.status", codes)
        self.assertIn("measure.type", codes)

    def test_zero_decisions_is_invalid(self) -> None:
        errors = agent_measure.validate_record(record(correct_decisions=0))
        self.assertTrue(any(e["code"] == "measure.zero_decisions" for e in errors))

    def test_null_tokens_is_valid_but_blocks_publication(self) -> None:
        raw = record(output_tokens=None)
        self.assertEqual(agent_measure.validate_record(raw), [])
        result = agent_measure.aggregate([raw])
        self.assertEqual(result["output_tokens"]["n"], 0)
        self.assertIsNone(result["output_tokens"]["median"])
        self.assertIn("reason", result["output_tokens"])

    def test_negative_integer_is_rejected(self) -> None:
        errors = agent_measure.validate_record(record(ctx_bytes=-1))
        self.assertTrue(any(e["code"] == "measure.type" for e in errors))

    def test_wrong_schema_is_rejected(self) -> None:
        errors = agent_measure.validate_record(record(schema="agent-measure/2"))
        self.assertTrue(any(e["code"] == "measure.schema" for e in errors))

    def test_median_and_variance_use_all_valid_samples(self) -> None:
        result = agent_measure.aggregate([
            record(verification_latency_ms=100),
            record(verification_latency_ms=300),
        ])
        self.assertEqual(result["verification_latency_ms"]["median"], 200)
        self.assertEqual(result["verification_latency_ms"]["variance"], 10000.0)

    def test_cli_validate_and_aggregate(self) -> None:
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        path = Path(directory.name) / "measure.json"
        path.write_text(json.dumps(record()), encoding="utf-8")
        command = [sys.executable, str(TOOLS / "agent_measure.py")]
        valid = subprocess.run(command + ["validate", str(path), "--json"],
                               capture_output=True, text=True, check=False)
        self.assertEqual(valid.returncode, 0, valid.stderr)
        self.assertTrue(json.loads(valid.stdout)["success"])
        aggregated = subprocess.run(command + ["aggregate", str(path), "--json"],
                                    capture_output=True, text=True, check=False)
        self.assertEqual(aggregated.returncode, 0, aggregated.stderr)
        self.assertEqual(json.loads(aggregated.stdout)["data"]["records"], 1)

    def test_missing_file_is_structured_error(self) -> None:
        result = subprocess.run(
            [sys.executable, str(TOOLS / "agent_measure.py"), "validate", "/nao-existe.json", "--json"],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(result.returncode, 3)
        self.assertEqual(json.loads(result.stdout)["error"]["code"], "io.not_found")


if __name__ == "__main__":
    unittest.main()
