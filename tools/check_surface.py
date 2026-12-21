#!/usr/bin/env python3
"""Compara `MODULE.md` → public.contracts com a superfície reexportada em lib.rs."""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def parse_contracts(text: str) -> list[str]:
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if line.strip() == "public:"), None)
    if start is None:
        return []
    out: list[str] = []
    active = False
    for line in lines[start + 1:]:
        if line and not line.startswith(" "):
            break
        stripped = line.strip()
        if stripped == "contracts:":
            active = True
            continue
        if active:
            if stripped.startswith("- "):
                out.append(stripped[2:].strip().strip('"').strip("'"))
            elif stripped and not stripped.startswith("events:"):
                break
    return out


def parse_exports(text: str) -> set[str]:
    names: set[str] = set()
    for group in re.findall(r"pub\s+use\s+[^;{}]*\{([^}]*)\};", text, re.S):
        for item in group.split(","):
            name = item.strip().split("::")[-1].strip()
            if name:
                names.add(name)
    for single in re.findall(r"pub\s+use\s+([A-Za-z_][A-Za-z0-9_]*::)?([A-Za-z_][A-Za-z0-9_]*);", text):
        names.add(single[1])
    return names


def validate(root: Path) -> list[str]:
    errors: list[str] = []
    contracts = parse_contracts((root / "MODULE.md").read_text(encoding="utf-8"))
    if not contracts:
        return ["public.contracts vazio"]
    lib = (root / "crates" / "html-auy" / "src" / "lib.rs").read_text(encoding="utf-8")
    exports = parse_exports(lib)
    declared = {c.split("::", 1)[1] if c.startswith("html_auy::") else c for c in contracts}
    allowed_extra = {"escape", "prelude", "audit::check", "table", "__private", "semantic", "field", "form", "shell", "value", "view", "response", "spec", "hint", "legacy", "list", "media", "third_party", "agent", "asset_plan", "contract", "error", "policy", "link", "redirect", "registry", "special", "teapot", "untrusted"}
    for name in sorted(exports):
        if name not in declared:
            errors.append(f"export `{name}` fora de public.contracts")
    for name in sorted(declared):
        if name not in exports and name not in allowed_extra:
            errors.append(f"contrato `{name}` não existe em lib.rs")
    declared_short = {c.split("::")[-1] for c in contracts}
    if "prelude" not in declared_short or "__private" not in declared_short:
        errors.append("prelude e __private devem estar declarados em public.contracts")
    return errors


def main() -> int:
    errors = validate(ROOT)
    if "--json" in sys.argv:
        print(json.dumps({"success": not errors, "command": "check_surface",
                          "data": {"errors": errors}, "error": None if not errors else errors[0],
                          "warnings": []}, ensure_ascii=False))
    else:
        for error in errors:
            print(f"ERRO: {error}")
        if not errors:
            print("surface: ok")
    return 0 if not errors else 1


if __name__ == "__main__":
    sys.exit(main())
