#!/usr/bin/env python3
"""Gera `docs/ref/boundary-contracts.jsonl` a partir das invariantes do `MODULE.md`."""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "ref" / "boundary-contracts.jsonl"


def invariants(text: str) -> list[dict[str, str]]:
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if line.strip() == "invariants:"), None)
    if start is None:
        return []
    out: list[dict[str, str]] = []
    current: dict[str, str] | None = None
    for line in lines[start + 1:]:
        if line == "---" or (line and not line.startswith(" ")):
            break
        stripped = line.strip()
        if stripped.startswith("- "):
            if current:
                out.append(current)
            current = {}
            stripped = stripped[2:]
        if current is None or ":" not in stripped:
            continue
        key, raw = (part.strip() for part in stripped.split(":", 1))
        current[key] = raw.strip().strip('"').strip("'")
    if current:
        out.append(current)
    return out


def build() -> str:
    text = (ROOT / "MODULE.md").read_text(encoding="utf-8")
    entries: list[str] = []
    for inv in invariants(text):
        ident = inv.get("id", "")
        claim = inv.get("rule", "")
        if len(claim) > 280:
            claim = claim[:277].rstrip() + "..."
        test = inv.get("test", "repo verify module=html-auy --strict")
        kind = "compile_fail" if ("tests/ui/" in test or "not_compile" in test) else "runtime"
        entry = {
            "schema": "boundary-contract/1",
            "unit": "invariant",
            "id": ident,
            "claim": claim,
            "oracle": inv.get("oracle", "derived"),
            "oracle_ref": None,
            "adoption": "critical",
            "form": {
                "input": "dados tipados declarados no contrato do consumidor",
                "output": "Markup canônico ou Result<_, Error> de contrato",
                "deps": [],
            },
            "limits": {"ensures": [claim]},
            "evidence": {
                "witness": test,
                "counterexample": inv.get("counterexample", f"violar {ident} deve falhar"),
                "counterexample_kind": kind,
            },
            "relations": [],
            "ceiling": "oráculo derivado do contrato e dos testes; não mede uso real por população nem desempenho.",
            "adr": None,
            "revalidate_at": "2027-06-30",
        }
        entries.append(json.dumps(entry, ensure_ascii=False, sort_keys=False))
    return "\n".join(entries) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args(argv)
    expected = build()
    current = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
    if args.check:
        ok = current == expected
        print("boundaries: ok" if ok else "boundaries: stale (rode python3 tools/gen_boundaries.py)")
        return 0 if ok else 4
    OUT.write_text(expected, encoding="utf-8")
    print(f"escrito {OUT} ({len(expected.splitlines())} contratos)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
