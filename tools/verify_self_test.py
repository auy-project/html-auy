#!/usr/bin/env python3
"""Canário adversarial de `repo verify --self-test`.

Cada gate tocado precisa distinguir `bad` de `good`; um verificador que aceita o fixture
ruim não pode afirmar módulo pronto. Os fixtures são temporários e não poluem o repositório.
"""
from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOOLS = ROOT / "tools"


def run(cmd: list[str], cwd: Path | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=cwd or ROOT, capture_output=True, text=True, check=False)


def main() -> int:
    errors: list[str] = []
    with tempfile.TemporaryDirectory() as directory:
        tmp = Path(directory)
        good = tmp / "good.md"
        good.write_text(
            "---\nid: demo\ntoken: demo\nname: Demo\nowner: o\nsummary: s\nadoption: critical\n"
            "waivers: []\npublic:\n  contracts:\n    - demo::Api\n  events: []\n"
            "data:\n  tables: []\ncommands:\n  verify: x\nread_first:\n  - MODULE.md\n"
            "invariants:\n  - id: demo.rule\n    rule: \"r\"\n    test: t\n    oracle: derived\n"
            "    counterexample: \"c\"\n---\n# Demo\n\n## Como mudar\n\nx\n\n## Não fazer\n\ny\n",
            encoding="utf-8",
        )
        bad = tmp / "bad.md"
        bad.write_text(good.read_text(encoding="utf-8").replace("    counterexample: \"c\"\n", ""),
                       encoding="utf-8")
        if run([sys.executable, "tools/check_manifest.py", str(good)]).returncode != 0:
            errors.append("manifest.valid aceitou fixture good inválido")
        if run([sys.executable, "tools/check_manifest.py", str(bad)]).returncode == 0:
            errors.append("manifest.valid aceitou fixture bad sem counterexample")
        big = tmp / "big.md"
        big.write_text("linha\n" * 501, encoding="utf-8")
        if run(["bash", "tools/check-file-length.sh", str(tmp)]).returncode == 0:
            errors.append("size.file_length aceitou arquivo com 501 linhas")
        small = tmp / "small.md"
        small.write_text("linha\n" * 500, encoding="utf-8")
        big.unlink()
        if run(["bash", "tools/check-file-length.sh", str(tmp)]).returncode != 0:
            errors.append("size.file_length rejeitou arquivo com 500 linhas")
        llms_full = tmp / "llms-full.txt"
        llms_full.write_text("linha\n" * 501, encoding="utf-8")
        if run(["bash", "tools/check-file-length.sh", str(tmp)]).returncode != 0:
            errors.append("size.file_length rejeitou llms-full.txt único (ADR 0028)")
        llms_full.unlink()
        evidence = tmp / "evidence.json"
        evidence.write_text(json.dumps({
            "schema": "exclusion-evidence/1", "task_id": "demo", "layer": "interface",
            "population": "p", "assistive_tech": "at", "level": "E1", "success": False,
            "time_ms": 0, "errors": 0, "assistance_needed": 0, "steps_added": 0,
            "barrier_codes": [], "baseline": {"version": "0", "success": False},
            "facilitator": "f", "git_sha": "97078cc", "consent_ref": "c",
            "status": "not_verified", "notes": None,
        }), encoding="utf-8")
        proc = run([sys.executable, "tools/semantic_evidence.py", "validate", str(evidence), "--json"])
        if proc.returncode != 0:
            errors.append("evidence.semantic rejeitou not_verified honesto")
        else:
            payload = json.loads(proc.stdout)
            if not payload["warnings"] or payload["warnings"][0]["code"] != "evidence.not_verified":
                errors.append("evidence.semantic não declarou not_verified como pendência")
        bogus = run(["./repo", "bogus", "--json"])
        if bogus.returncode != 2:
            errors.append("dispatch.fail_loud não terminou com exit 2")
        elif not bogus.stdout.strip().startswith("{"):
            errors.append("dispatch.fail_loud não emitiu envelope JSON")
        unknown = run(["./repo", "verify", "module=nope", "--json"])
        if unknown.returncode != 2 or not unknown.stdout.strip().startswith("{"):
            errors.append("módulo desconhecido não falhou com envelope JSON")
    payload = {"success": not errors, "command": "verify_self_test",
               "data": {"errors": errors, "fixtures": 7},
               "error": None if not errors else errors[0], "warnings": []}
    print(json.dumps(payload, ensure_ascii=False))
    return 0 if not errors else 1


if __name__ == "__main__":
    sys.exit(main())
