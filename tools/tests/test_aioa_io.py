"""Contrato do envelope AIOA e dos exits canônicos."""

from __future__ import annotations

import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))

import aioa_io  # noqa: E402

EXIT_CODES = {"invalid": 2, "not_found": 3, "conflict": 4, "schema": 8}


class EnvelopeTest(unittest.TestCase):
    def test_canonical_exit_codes(self) -> None:
        self.assertEqual(
            (aioa_io.EXIT_INVALID, aioa_io.EXIT_NOT_FOUND,
             aioa_io.EXIT_CONFLICT, aioa_io.EXIT_SCHEMA),
            (2, 3, 4, 8),
        )

    def test_envelope_key_order_and_defaults(self) -> None:
        value = aioa_io.envelope("gen_index", True)
        self.assertEqual(
            list(value), ["success", "command", "data", "error", "warnings"]
        )
        self.assertEqual(value["command"], "gen_index")
        self.assertEqual(value["data"], {})
        self.assertIsNone(value["error"])
        self.assertEqual(value["warnings"], [])

    def test_success_cannot_carry_error(self) -> None:
        with self.assertRaises(ValueError):
            aioa_io.envelope("gen_index", True, error={"code": "x"})

    def test_structured_error_shape(self) -> None:
        error = aioa_io.structured_error("a.b", "msg", "cmd", "hint")
        self.assertEqual(
            list(error), ["code", "message", "reproduce", "hint", "retryable"]
        )
        self.assertFalse(error["retryable"])

    def test_json_mode_on_every_refactored_tool(self) -> None:
        spec = TOOLS.parent / "spec" / "elements.toml"
        commands = [
            [sys.executable, str(TOOLS / "validate_spec.py"), str(spec), "--json"],
            [sys.executable, str(TOOLS / "gen_spec.py"), "--check", "--json"],
            [sys.executable, str(TOOLS / "check_links.py"), "--json"],
            [sys.executable, str(TOOLS / "data_check.py"),
             "--spec", str(spec.parent / "data.toml"),
             "--markup", str(TOOLS / "fixtures" / "consumer"),
             "--js", str(TOOLS / "fixtures" / "consumer"), "--json"],
            [sys.executable, str(TOOLS / "gen_index.py"), "--check", "--json"],
        ]
        for command in commands:
            with self.subTest(tool=Path(command[1]).name):
                result = subprocess.run(command, capture_output=True, text=True, check=False)
                self.assertEqual(result.returncode, 0, result.stderr)
                payload = json.loads(result.stdout)
                self.assertIs(payload["success"], True)
                self.assertEqual(list(payload), ["success", "command", "data", "error", "warnings"])

    def test_text_output_unchanged(self) -> None:
        result = subprocess.run(
            [sys.executable, str(TOOLS / "validate_spec.py"),
             str(TOOLS.parent / "spec" / "elements.toml")],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("0 erro(s), 0 aviso(s)", result.stdout)
        self.assertNotIn('"success"', result.stdout)


if __name__ == "__main__":
    unittest.main()
