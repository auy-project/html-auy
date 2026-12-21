#!/usr/bin/env python3
"""Valida a ADR de liberação exigida quando `repo verify --release` tem pendências.

`--strict` continua bloqueando `not_verified`; a liberação com pendência é decisão humana
registrada em `docs/adr/*liberacao-<versao>*.md`, com dono, validade e riscos residuais.

Uso:
    python3 tools/check_release_decision.py [--root DIR] [--json]
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from typing import Any

from aioa_io import EXIT_GATE, add_json_flag, emit_result, structured_error

ROOT = Path(__file__).resolve().parent.parent


def workspace_version(root: Path) -> str | None:
    text = (root / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(
        r'(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"', text
    )
    if match is None:
        match = re.search(r'(?ms)^\[package\].*?^version\s*=\s*"([^"]+)"', text)
    return match.group(1) if match else None


def field(text: str, name: str) -> str:
    match = re.search(rf'(?mi)^\s*(?:-\s*)?{name}\s*:\s*(.+?)\s*$', text)
    return match.group(1).strip() if match else ""


def validate(root: Path) -> tuple[list[dict[str, Any]], dict[str, Any]]:
    errors: list[dict[str, Any]] = []
    version = workspace_version(root)

    def issue(code: str, message: str, hint: str) -> None:
        errors.append(structured_error(
            code,
            message,
            "python3 tools/check_release_decision.py --json",
            hint,
        ))

    if not version:
        issue("release.version", "versão do workspace não encontrada em Cargo.toml",
              "declare [workspace.package] version")
        return errors, {}

    candidates = sorted((root / "docs" / "adr").glob(f"*liberacao-{version}*.md"))
    if not candidates:
        issue("release.decision_missing",
              f"nenhuma ADR de liberação para {version}",
              f"crie docs/adr/NNNN-liberacao-{version}-*.md com Status: aceito, Dono, Validade e Riscos residuais")
        return errors, {"version": version, "decision": None}

    if len(candidates) > 1:
        issue("release.decision_multiple",
              f"mais de uma ADR de liberação para {version}: {', '.join(p.name for p in candidates)}",
              "mantenha uma única ADR de liberação por versão")
        return errors, {"version": version, "decisions": [p.name for p in candidates]}

    path = candidates[0]
    text = path.read_text(encoding="utf-8")
    status = field(text, "Status")
    declared_version = field(text, "Versão")
    owner = field(text, "Dono")
    validity = field(text, "Validade")

    if status.lower() != "aceito":
        issue("release.decision_status",
              f"{path.name}: Status={status!r}; esperado 'aceito'",
              "assine a decisão de liberação antes do release")
    if declared_version != version:
        issue("release.decision_version",
              f"{path.name}: Versão={declared_version!r}; workspace={version!r}",
              "declare a versão do workspace na ADR de liberação")
    if not owner:
        issue("release.decision_owner", f"{path.name}: Dono ausente",
              "nomeie o dono que assume o risco residual")
    if not validity:
        issue("release.decision_validity", f"{path.name}: Validade ausente",
              "declare a data ou condição de reavaliação")
    if not re.search(r"(?mi)^##\s+Riscos residuais\s*$", text):
        issue("release.decision_risk", f"{path.name}: seção '## Riscos residuais' ausente",
              "liste o que não foi provado e o custo assumido")

    return errors, {
        "version": version,
        "decision": str(path.relative_to(root)),
        "status": status,
        "owner": owner,
        "validity": validity,
        "errors": errors,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    add_json_flag(parser)
    parser.add_argument("--root", default=str(ROOT))
    args = parser.parse_args(sys.argv[1:] if argv is None else argv)

    errors, data = validate(Path(args.root).resolve())
    if errors:
        text = "".join(f"ERROR {error['message']}\n" for error in errors)
        return emit_result(
            args,
            "check_release_decision",
            success=False,
            exit_code=EXIT_GATE,
            data=data,
            error=errors[0],
            text=text,
        )
    text = f"release decision: ok ({data['decision']}, versão {data['version']})\n"
    return emit_result(
        args,
        "check_release_decision",
        success=True,
        exit_code=0,
        data=data,
        text=text,
    )


if __name__ == "__main__":
    raise SystemExit(main())
