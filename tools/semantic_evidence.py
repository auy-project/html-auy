#!/usr/bin/env python3
"""Valida arquivos de evidência `evidence.semantic` sem inventar amostragem.

Regra central: não há gate de leitor de tela automatizado. `status: pending`
é admitido e reportado como `manual/skip`; `status: observed` exige artefato
existente citado em `diff_path`. Nenhum campo é preenchido pelo validador.

Uso:
    python3 tools/semantic_evidence.py validate evidence/*.json [--json]
    python3 tools/semantic_evidence.py --help
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

from aioa_io import add_json_flag, emit_result, structured_error

SCHEMA = "evidence.semantic/1"
FIELDS = ("schema", "task", "participants", "assistive_tech", "divergence",
          "decision", "diff_path", "status")
STATUSES = {"pending", "observed"}


def validate(raw: Any, source: str = "") -> tuple[list[dict[str, Any]], dict[str, Any]]:
    """Devolve (erros, resumo). `pending` nunca é erro: é uma porta honesta."""
    errors: list[dict[str, Any]] = []
    prefix = f"{source}: " if source else ""

    def issue(code: str, message: str, hint: str) -> None:
        errors.append(structured_error(
            code, prefix + message,
            f"python3 tools/semantic_evidence.py validate {source or 'ARQUIVO.json'}", hint,
        ))

    if not isinstance(raw, dict):
        issue("evidence.schema", "evidência deve ser objeto JSON", f"use o schema {SCHEMA}")
        return errors, {}
    if raw.get("schema") != SCHEMA:
        issue("evidence.schema", f"schema={raw.get('schema')!r}; esperado {SCHEMA!r}",
              f"declare schema: {SCHEMA}")
    missing = [key for key in FIELDS if key not in raw]
    if missing:
        issue("evidence.fields", f"campos ausentes: {', '.join(missing)}",
              "declare todos os campos; não deixe o validador inventar amostragem")
    status = raw.get("status")
    if status not in STATUSES:
        issue("evidence.status", f"status={status!r} fora de {sorted(STATUSES)}",
              "use pending (sem amostragem real) ou observed (com artefato citado)")
    participants = raw.get("participants")
    if participants is not None and not isinstance(participants, list):
        issue("evidence.type", "participants deve ser lista",
              "use [] quando não há amostragem; nunca invente participantes")
    tech = raw.get("assistive_tech")
    if tech is not None and not isinstance(tech, list):
        issue("evidence.type", "assistive_tech deve ser lista",
              "use [] quando não houve teste com tecnologia assistiva")
    diff_path = raw.get("diff_path")
    if status == "observed":
        if not isinstance(diff_path, str) or not diff_path:
            issue("evidence.artifact", "status observed exige diff_path não vazio",
                  "cite o artefato observado; não marque observed sem evidência")
        elif not Path(diff_path).is_file():
            issue("evidence.artifact", f"artefato citado não existe: {diff_path}",
                  "verifique o caminho do artefato ou volte a pending")
    if status == "pending" and raw.get("decision") not in (None, "", "manual/skip"):
        issue("evidence.decision", "pending não pode declarar decisão observada",
              "use decision: manual/skip ou omita a decisão até haver artefato")
    return errors, {
        "schema": SCHEMA,
        "status": status,
        "task": raw.get("task"),
        "participants": len(participants) if isinstance(participants, list) else None,
        "assistive_tech": len(tech) if isinstance(tech, list) else None,
        "diff_path": diff_path if isinstance(diff_path, str) else None,
        "gate": "manual/skip" if status == "pending" else "observed",
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    add_json_flag(parser)
    parser.add_argument("command", choices=("validate",))
    parser.add_argument("files", nargs="*")
    args = parser.parse_args(sys.argv[1:] if argv is None else argv)
    if not args.files:
        args.files = [str(p) for p in sorted(Path("evidence/semantic").glob("*.json"))]
    errors: list[dict[str, Any]] = []
    summaries: list[dict[str, Any]] = []
    pending = 0
    observed = 0
    for path in args.files:
        try:
            raw = json.loads(Path(path).read_text(encoding="utf-8"))
        except FileNotFoundError:
            errors.append(structured_error(
                "io.not_found", f"arquivo não encontrado: {path}",
                f"python3 tools/semantic_evidence.py validate {path}", "verifique o caminho",
            ))
            continue
        except json.JSONDecodeError as exc:
            errors.append(structured_error(
                "evidence.invalid_json", f"JSON inválido em {path}: {exc.msg}",
                f"python3 tools/semantic_evidence.py validate {path}", "corrija o JSON",
            ))
            continue
        found, summary = validate(raw, path)
        errors.extend(found)
        if not found:
            summaries.append(summary)
            if summary["status"] == "pending":
                pending += 1
            else:
                observed += 1
    warnings = [
        structured_error(
            "evidence.pending",
            f"{summary.get('task')}: sem amostragem humana; gate manual/skip",
            f"python3 tools/semantic_evidence.py validate {summary.get('diff_path') or 'ARQUIVO.json'}",
            "amostragem com pessoas e tecnologia assistiva continua obrigatória",
        )
        for summary in summaries if summary["status"] == "pending"
    ]
    text = "".join(f"ERROR {e['message']}\n" for e in errors)
    text += "".join(f"PENDING {w['message']}\n" for w in warnings)
    text += f"{len(errors)} erro(s), {pending} pending, {observed} observed\n"
    return emit_result(
        args, "semantic_evidence", success=not errors, exit_code=2 if errors else 0,
        data={"valid": len(summaries), "pending": pending, "observed": observed,
              "evidence": summaries, "errors": errors},
        error=errors[0] if errors else None, warnings=warnings, text=text,
    )


if __name__ == "__main__":
    sys.exit(main())
