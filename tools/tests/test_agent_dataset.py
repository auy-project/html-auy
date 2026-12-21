"""Dataset fixo de medição: contrato congelado antes da execução."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATASET = ROOT / "docs" / "evidence" / "agent" / "dataset.jsonl"
REQUIRED = {
    "schema", "task_id", "family", "prompt", "correct_decisions",
    "baseline", "image_digest", "runtime", "expected_files",
}


class AgentDatasetTest(unittest.TestCase):
    def test_dataset_is_fixed_and_executable(self) -> None:
        lines = [line for line in DATASET.read_text(encoding="utf-8").splitlines() if line]
        rows = [json.loads(line) for line in lines]
        self.assertEqual(len(rows), 5)
        self.assertEqual(len({row["task_id"] for row in rows}), 5)
        for row in rows:
            self.assertEqual(row["schema"], "agent-dataset/1")
            self.assertTrue(REQUIRED <= row.keys())
            self.assertTrue(row["prompt"])
            self.assertTrue(row["expected_files"])
            self.assertIsNone(row["baseline"])
            decisions = row["correct_decisions"]
            self.assertTrue(decisions)
            for decision in decisions:
                self.assertTrue(decision["id"])
                self.assertTrue(decision["criterion"])

    def test_dataset_is_not_measurement(self) -> None:
        for line in DATASET.read_text(encoding="utf-8").splitlines():
            self.assertNotIn('"agent-measure/1"', line)


if __name__ == "__main__":
    unittest.main()
