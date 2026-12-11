#!/usr/bin/env python3
"""Verifica que todo link relativo entre documentos existe.

O projeto é documentação primeiro: um link quebrado é um defeito de produto.
Checa `.md` de `docs/`, `spec/`, `examples/`, da raiz e de `MODULE.md`, ignorando URLs externas, âncoras puras
e code fences (para não confundir exemplo com link real).
"""
from __future__ import annotations

import re
import sys
from pathlib import Path
import argparse

from aioa_io import add_json_flag, emit_result, structured_error

ROOT = Path(__file__).resolve().parent.parent
SCAN = [ROOT / "docs", ROOT / "spec", ROOT / "examples"]
ROOT_FILES = ["README.md", "CONTRIBUTING.md", "MODULE.md", "AGENTS.md", "SKILL.md", "llms.txt"]

LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")
FENCE = re.compile(r"^(```|~~~)")


def files() -> list[Path]:
    out = [ROOT / f for f in ROOT_FILES if (ROOT / f).exists()]
    for base in SCAN:
        if base.exists():
            out.extend(sorted(base.rglob("*.md")))
    return out


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    add_json_flag(parser)
    args = parser.parse_args(sys.argv[1:] if argv is None else argv)
    bad: list[str] = []
    checked = 0
    for f in files():
        in_fence = False
        for no, line in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
            if FENCE.match(line.strip()):
                in_fence = not in_fence
                continue
            if in_fence:
                continue
            for target in LINK.findall(line):
                if target.startswith(("http://", "https://", "mailto:", "#")):
                    continue
                path = target.split("#", 1)[0]
                if not path:
                    continue
                checked += 1
                resolved = (f.parent / path).resolve()
                if not resolved.exists():
                    bad.append(f"{f.relative_to(ROOT)}:{no} -> {target}")
    text = "".join(f"BROKEN {b}\n" for b in bad)
    text += f"\n{checked} link(s) relativos verificados, {len(bad)} quebrado(s)\n"
    error = None
    if bad:
        error = structured_error(
            "index.links_broken",
            f"{len(bad)} link(s) relativos quebrados",
            "python3 tools/check_links.py",
            f"corrija o alvo: {bad[0]}",
        )
    return emit_result(
        args,
        "check_links",
        success=not bad,
        exit_code=1 if bad else 0,
        data={"checked": checked, "broken": len(bad), "details": bad},
        error=error,
        text=text,
    )


if __name__ == "__main__":
    sys.exit(main())
