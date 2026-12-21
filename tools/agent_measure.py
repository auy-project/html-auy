#!/usr/bin/env python3
"""Valida e agrega medições `agent-measure/1` (AIOA §21).

Um registro só é publicável se o julgamento é externo ao agente:
`correct_decisions > 0`, `output_tokens` não nulo para publicação em tokens,
`repo_verify` executado e `status` declarado. A mediana e a variância são
calculadas sobre amostras válidas; nenhum número é inferido quando falta.

Uso:
    python3 tools/agent_measure.py validate ARQUIVO.json [...]
    python3 tools/agent_measure.py aggregate ARQUIVO.json [...] [--json]
    python3 tools/agent_measure.py --help
"""
from __future__ import annotations

import argparse
import json
import statistics
import sys
from pathlib import Path
from aioa_io import EXIT_NOT_FOUND
from typing import Any

from aioa_io import (
    EXIT_INVALID,
    add_json_flag,
    emit_failure,
    emit_result,
    structured_error,
)

SCHEMA = "agent-measure/1"
FIELDS = (
    "schema", "task_id", "language", "git_sha", "image_digest", "runtime",
    "ctx_bytes", "output_tokens", "files_opened", "turns", "correct_decisions",
    "verification_latency_ms", "status", "repo_verify", "notes",
)
INT_FIELDS = ("ctx_bytes", "files_opened", "turns", "correct_decisions", "verification_latency_ms")
STATUSES = {"pass", "fail"}


def load(path: str) -> tuple[dict[str, Any] | None, dict[str, Any] | None]:
    """Lê um registro; erros estruturados, nunca exceção crua."""
    try:
        raw = json.loads(Path(path).read_text(encoding="utf-8"))
    except FileNotFoundError:
        return None, structured_error(
            "io.not_found", f"arquivo não encontrado: {path}",
            f"python3 tools/agent_measure.py validate {path}", "verifique o caminho",
        )
    except json.JSONDecodeError as exc:
        return None, structured_error(
            "measure.invalid_json", f"JSON inválido em {path}: {exc.msg}",
            f"python3 tools/agent_measure.py validate {path}", "corrija o JSON",
        )
    if not isinstance(raw, dict):
        return None, structured_error(
            "measure.schema", "registro deve ser um objeto JSON",
            f"python3 tools/agent_measure.py validate {path}", f"use o schema {SCHEMA}",
        )
    return raw, None


def validate_record(raw: dict[str, Any], source: str = "") -> list[dict[str, Any]]:
    """Devolve erros acionáveis; `correct_decisions=0` é inválido para mediana."""
    errors: list[dict[str, Any]] = []

    def issue(code: str, message: str, hint: str) -> None:
        errors.append(structured_error(
            code, f"{source}: {message}" if source else message,
            f"python3 tools/agent_measure.py validate {source or 'ARQUIVO.json'}", hint,
        ))

    if raw.get("schema") != SCHEMA:
        issue("measure.schema", f"schema={raw.get('schema')!r}; esperado {SCHEMA!r}",
              f"declare schema: {SCHEMA}")
    missing = [key for key in FIELDS if key not in raw]
    if missing:
        issue("measure.fields", f"campos ausentes: {', '.join(missing)}",
              "todos os campos do contrato devem estar presentes; use null quando não medido")
    for key in INT_FIELDS:
        value = raw.get(key)
        if value is not None and (not isinstance(value, int) or isinstance(value, bool) or value < 0):
            issue("measure.type", f"{key}={value!r} deve ser inteiro >= 0 ou null",
                  "meça o valor ou use null; não invente número")
    if raw.get("correct_decisions") == 0:
        issue("measure.zero_decisions", "correct_decisions=0 é inválido para razão e agregação",
              "registre decisões julgadas externamente ou marque o registro como inválido")
    tokens = raw.get("output_tokens")
    if tokens is not None and (not isinstance(tokens, int) or isinstance(tokens, bool) or tokens < 0):
        issue("measure.type", f"output_tokens={tokens!r} deve ser inteiro >= 0 ou null",
              "null impede publicação em tokens, mas é válido como medição parcial")
    if raw.get("status") not in STATUSES:
        issue("measure.status", f"status={raw.get('status')!r} fora de {sorted(STATUSES)}",
              "use pass ou fail: estado observado por repo verify, não autorrelato")
    verify = raw.get("repo_verify")
    if not isinstance(verify, str) or not verify:
        issue("measure.type", "repo_verify deve ser o hash do relatório (string não vazia)",
              "registre o hash do relatório externo; não presuma execução")
    if not all(isinstance(raw.get(key), str) and raw.get(key)
               for key in ("task_id", "language", "git_sha", "image_digest", "runtime")):
        issue("measure.identity", "task_id, language, git_sha, image_digest e runtime são obrigatórios",
              "identifique a tarefa, o commit, a imagem e o runtime reproduzíveis")
    return errors


def aggregate(records: list[dict[str, Any]]) -> dict[str, Any]:
    """Mediana/variância apenas sobre medições com decisões julgadas."""
    def values(key: str) -> list[int]:
        return [r[key] for r in records if isinstance(r.get(key), int) and not isinstance(r[key], bool)]

    latency = values("verification_latency_ms")
    tokens = values("output_tokens")
    def summary(sample: list[int]) -> dict[str, Any]:
        if not sample:
            return {"n": 0, "median": None, "variance": None}
        return {
            "n": len(sample),
            "median": statistics.median(sample),
            "variance": statistics.pvariance(sample) if len(sample) > 1 else 0.0,
        }
    return {
        "schema": SCHEMA,
        "records": len(records),
        "verification_latency_ms": summary(latency),
        "output_tokens": summary(tokens) if len(tokens) == len(records) else {
            "n": len(tokens), "median": None, "variance": None,
            "reason": "output_tokens=null impede publicação em tokens",
        },
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    add_json_flag(parser)
    parser.add_argument("command", choices=("validate", "aggregate"))
    parser.add_argument("files", nargs="*")
    args = parser.parse_args(sys.argv[1:] if argv is None else argv)
    if not args.files:
        default = sorted(Path("docs/evidence/agent").glob("*.json")) + sorted(Path("docs/evidence").glob("agent-measure*.json"))
        args.files = [str(path) for path in default]
        if not args.files:
            return emit_failure(
                args, "agent_measure",
                structured_error(
                    "measure.absent", "nenhuma medição de agente versionada",
                    "python3 tools/agent_measure.py validate ARQUIVO.json",
                    "forneça arquivos ou versione medições em docs/evidence/agent/",
                ),
                exit_code=3,
                text="ERROR nenhuma medição de agente versionada; forneça ARQUIVO.json",
            )
    records: list[dict[str, Any]] = []
    errors: list[dict[str, Any]] = []
    for path in args.files:
        raw, error = load(path)
        if error:
            errors.append(error)
            continue
        found = validate_record(raw, path)
        errors.extend(found)
        if not found:
            records.append(raw)

    text = ""
    if errors:
        text = "".join(f"ERROR {e['message']}\n" for e in errors)
    if args.command == "validate":
        text += f"{len(errors)} erro(s), {len(records)} registro(s) válido(s)\n"
        code = EXIT_NOT_FOUND if all(e["code"] == "io.not_found" for e in errors) else EXIT_INVALID
        return emit_result(
            args, "agent_measure", success=not errors, exit_code=code if errors else 0,
            data={"valid": len(records), "errors": errors},
            error=errors[0] if errors else None, text=text,
        )
    if errors:
        return emit_failure(
            args, "agent_measure", errors[0], exit_code=EXIT_INVALID, text=text,
        )
    result = aggregate(records)
    text += (f"{result['records']} registro(s), "
             f"mediana={result['verification_latency_ms']['median']} ms, "
             f"variância={result['verification_latency_ms']['variance']}\n")
    return emit_result(
        args, "agent_measure", success=True, exit_code=0, data=result, text=text,
    )


if __name__ == "__main__":
    sys.exit(main())
