#!/usr/bin/env python3
"""Valida registros `exclusion-evidence/1` sem inventar amostragem.

Regra central: não há gate de leitor de tela automatizado. `status: not_verified`
é admitido e reportado como pendência explícita; `pass`/`fail` exigem campos completos
e referências opacas, nunca PII. Nenhum campo é preenchido pelo validador.

Uso:
    python3 tools/semantic_evidence.py validate docs/evidence/semantic/*.json [--json]
    python3 tools/semantic_evidence.py --help
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

from aioa_io import add_json_flag, emit_result, structured_error

SCHEMA = "exclusion-evidence/1"
FIELDS = (
    "schema", "task_id", "layer", "population", "assistive_tech", "level", "success",
    "time_ms", "errors", "assistance_needed", "steps_added", "barrier_codes", "baseline",
    "facilitator", "git_sha", "consent_ref", "status", "notes",
)
STATUSES = {"pass", "fail", "not_verified"}
LEVELS = {"E0", "E1", "E2", "E3", "E4"}


def validate(raw: Any, source: str = "") -> tuple[list[dict[str, Any]], dict[str, Any]]:
    """Devolve (erros, resumo). `not_verified` nunca é erro: é uma porta honesta."""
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
              "use pass, fail ou not_verified (sem amostragem real)")
    for key in ("task_id", "layer", "population", "assistive_tech", "facilitator",
                "consent_ref", "git_sha"):
        value = raw.get(key)
        if not isinstance(value, str) or not value:
            issue("evidence.type", f"{key} deve ser string não vazia",
                  "identifique a tarefa, camada, população e referências opacas")
    if raw.get("level") not in LEVELS:
        issue("evidence.level", f"level={raw.get('level')!r} fora de {sorted(LEVELS)}",
              "declare o nível E0–E4 observado")
    for key in ("time_ms", "errors", "assistance_needed", "steps_added"):
        value = raw.get(key)
        if not isinstance(value, int) or isinstance(value, bool) or value < 0:
            issue("evidence.type", f"{key}={value!r} deve ser inteiro >= 0",
                  "meça o valor ou use 0 quando nada foi observado")
    if not isinstance(raw.get("success"), bool):
        issue("evidence.type", "success deve ser booleano", "registre o resultado observado")
    codes = raw.get("barrier_codes")
    if not isinstance(codes, list) or any(not isinstance(c, str) or not c for c in codes):
        issue("evidence.type", "barrier_codes deve ser lista de strings não vazias",
              "nomeie as barreiras ou use []")
    baseline = raw.get("baseline")
    if not isinstance(baseline, dict) or not isinstance(baseline.get("version"), str) \
            or not isinstance(baseline.get("success"), bool):
        issue("evidence.type", "baseline deve ser {version, success}",
              "informe a versão de linha de base e o sucesso observado")
    if status in {"pass", "fail"} and raw.get("level") == "E0":
        issue("evidence.level", "pass/fail exige nível E1–E4 com amostragem nomeada",
              "não marque pass/fail sem participante/facilitador reais")
    return errors, {
        "schema": SCHEMA,
        "status": status,
        "task_id": raw.get("task_id"),
        "layer": raw.get("layer"),
        "level": raw.get("level"),
        "population": raw.get("population"),
        "assistive_tech": raw.get("assistive_tech"),
        "gate": "not_verified" if status == "not_verified" else "observed",
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    add_json_flag(parser)
    parser.add_argument("command", choices=("validate",))
    parser.add_argument("files", nargs="*")
    args = parser.parse_args(sys.argv[1:] if argv is None else argv)
    if not args.files:
        candidates = sorted(Path("docs/evidence/semantic").glob("*.json"))
        if not candidates:
            candidates = sorted(Path("docs/evidence").glob("*.json"))
        args.files = [str(p) for p in candidates]
    errors: list[dict[str, Any]] = []
    summaries: list[dict[str, Any]] = []
    not_verified = 0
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
            if summary["status"] == "not_verified":
                not_verified += 1
            else:
                observed += 1
    warnings = [
        structured_error(
            "evidence.not_verified",
            f"{summary.get('task_id')}: amostragem humana pendente; gate not_verified",
            f"python3 tools/semantic_evidence.py validate {summary.get('task_id') or 'ARQUIVO.json'}",
            "amostragem com pessoas e tecnologia assistiva continua obrigatória",
        )
        for summary in summaries if summary["status"] == "not_verified"
    ]
    text = "".join(f"ERROR {e['message']}\n" for e in errors)
    text += "".join(f"NOT_VERIFIED {w['message']}\n" for w in warnings)
    text += f"{len(errors)} erro(s), {not_verified} not_verified, {observed} observado(s)\n"
    return emit_result(
        args, "semantic_evidence", success=not errors, exit_code=2 if errors else 0,
        data={"valid": len(summaries), "not_verified": not_verified, "observed": observed,
              "evidence": summaries, "errors": errors},
        error=errors[0] if errors else None, warnings=warnings, text=text,
    )


if __name__ == "__main__":
    sys.exit(main())
