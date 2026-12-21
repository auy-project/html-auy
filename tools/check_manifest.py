#!/usr/bin/env python3
"""Valida o manifesto canônico `MODULE.md` (front matter, invariantes e corpo)."""
from __future__ import annotations

import json
import sys
from pathlib import Path


def parse_front_matter(text: str) -> list[str]:
    if not text.startswith("---\n"):
        return []
    end = text.find("\n---", 4)
    if end < 0:
        return []
    return text[4:end].splitlines()


def parse_invariants(text: str) -> list[dict[str, str]]:
    lines = parse_front_matter(text)
    start = next((i for i, line in enumerate(lines) if line.strip() == "invariants:"), None)
    if start is None:
        return []
    out: list[dict[str, str]] = []
    current: dict[str, str] | None = None
    for line in lines[start + 1:]:
        if line and not line.startswith(" "):
            break
        stripped = line.strip()
        if stripped.startswith("- "):
            if current is not None:
                out.append(current)
            current = {}
            stripped = stripped[2:]
        if current is None or ":" not in stripped:
            continue
        key, raw = (part.strip() for part in stripped.split(":", 1))
        current[key] = raw.strip().strip('"').strip("'")
    if current is not None:
        out.append(current)
    return out


def validate(path: Path) -> list[str]:
    errors: list[str] = []
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        return [f"{path}: {exc}"]
    lines = parse_front_matter(text)
    keys: dict[str, str] = {}
    for line in lines:
        if line and not line.startswith(" ") and ":" in line:
            key, raw = line.split(":", 1)
            keys[key.strip()] = raw.strip()
    for required in ("id", "token", "name", "owner", "summary", "adoption"):
        if not keys.get(required):
            errors.append(f"front matter ausente: {required}")
    if keys.get("adoption") not in {"core", "system", "critical"}:
        errors.append("adoption inválida; use core|system|critical")
    if keys.get("waivers", "[]") not in ("[]", ""):
        errors.append("waivers deve ser [] ou lista estruturada válida")
    for section in ("public:", "data:", "commands:", "read_first:", "invariants:"):
        if not any(line.strip() == section for line in lines):
            errors.append(f"seção ausente no front matter: {section}")
    invariants = parse_invariants(text)
    if not invariants:
        errors.append("invariants vazio")
    seen: set[str] = set()
    for inv in invariants:
        ident = inv.get("id", "")
        if not ident:
            errors.append("invariante sem id")
        elif ident in seen:
            errors.append(f"invariante duplicada: {ident}")
        seen.add(ident)
        for field in ("rule", "test", "oracle", "counterexample"):
            if not inv.get(field):
                errors.append(f"invariante {ident or '?'} sem {field}")
        if inv.get("oracle") not in {None, "", "derived", "expert", "requester"}:
            errors.append(f"invariante {ident} com oracle inválido")
    for heading in ("## Como mudar", "## Não fazer"):
        if heading not in text:
            errors.append(f"seção obrigatória ausente: {heading}")
    return errors


def main(argv: list[str]) -> int:
    path = Path(argv[1] if len(argv) > 1 else "MODULE.md")
    errors = validate(path)
    if "--json" in argv:
        print(json.dumps({"success": not errors, "command": "check_manifest",
                          "data": {"path": str(path), "errors": errors},
                          "error": None if not errors else errors[0], "warnings": []},
                         ensure_ascii=False))
    else:
        for error in errors:
            print(f"ERRO: {error}")
        if not errors:
            print(f"manifest: ok ({path})")
    return 0 if not errors else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
