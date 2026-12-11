#!/usr/bin/env python3
"""Envelope AIOA compartilhado pelas ferramentas Python do módulo.

Contrato:
  * ``--json`` -> stdout contém SOMENTE o envelope
    ``{"success": bool, "command": str, "data": {}, "error": null|obj, "warnings": []}``.
  * modo textual (default) -> stdout mantém a saída histórica linha a linha.
  * erro estruturado -> ``code, message, reproduce, hint, retryable``; nunca segredos.
  * exits canônicos: 0 ok · 2 inválido · 3 não encontrado · 4 conflito · 8 schema.
    Um gate que encontra problemas de conteúdo (spec, links, evidência) usa 1,
    preservando o contrato pré-existente desses comandos.

`stderr` é sempre diagnóstico; `stdout` é sempre dado.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
from collections.abc import Iterable
from typing import Any

EXIT_OK = 0
EXIT_GATE = 1
EXIT_INVALID = 2
EXIT_NOT_FOUND = 3
EXIT_CONFLICT = 4
EXIT_SCHEMA = 8

COMMANDS = {
    "validate_spec": "validate_spec",
    "gen_spec": "gen_spec",
    "check_links": "check_links",
    "data_check": "data_check",
    "gen_index": "gen_index",
    "agent_measure": "agent_measure",
    "semantic_evidence": "semantic_evidence",
}


def structured_error(
    code: str,
    message: str,
    reproduce: str,
    hint: str,
    retryable: bool = False,
) -> dict[str, Any]:
    """Erro acionável no formato canônico AIOA."""
    return {
        "code": code,
        "message": message,
        "reproduce": reproduce,
        "hint": hint,
        "retryable": retryable,
    }


def envelope(
    command: str,
    success: bool,
    data: dict[str, Any] | None = None,
    error: dict[str, Any] | None = None,
    warnings: Iterable[dict[str, Any]] = (),
) -> dict[str, Any]:
    """Envelope imutável por construção: chaves na ordem canônica."""
    if success and error is not None:
        raise ValueError("envelope bem-sucedido não pode carregar error")
    return {
        "success": bool(success),
        "command": COMMANDS.get(command, command),
        "data": {} if data is None else data,
        "error": error,
        "warnings": list(warnings),
    }


def emit_envelope(value: dict[str, Any]) -> None:
    print(json.dumps(value, ensure_ascii=False, separators=(",", ":")))


def log(message: str) -> None:
    """Diagnóstico vai para stderr; nunca polui o dado."""
    print(message, file=sys.stderr)


def add_json_flag(parser: argparse.ArgumentParser) -> None:
    parser.add_argument(
        "--json",
        action="store_true",
        help="emite somente o envelope AIOA em stdout",
    )


def parse_cli(argv: list[str] | None, description: str):
    """Parser base com --json; cada ferramenta acrescenta seus argumentos."""
    parser = argparse.ArgumentParser(description=description)
    add_json_flag(parser)
    return parser, (sys.argv[1:] if argv is None else argv)


def emit_result(
    args: argparse.Namespace,
    command: str,
    *,
    success: bool,
    exit_code: int,
    data: dict[str, Any] | None = None,
    error: dict[str, Any] | None = None,
    warnings: Iterable[dict[str, Any]] = (),
    text: str = "",
) -> int:
    """Fecha a ferramenta: envelope em --json, texto intacto no modo default."""
    if args.json:
        emit_envelope(envelope(command, success, data, error, warnings))
    elif text:
        sys.stdout.write(text if text.endswith("\n") else text + "\n")
    return exit_code


def emit_failure(
    args: argparse.Namespace,
    command: str,
    error: dict[str, Any],
    *,
    exit_code: int,
    text: str,
    data: dict[str, Any] | None = None,
) -> int:
    """Falha com diagnóstico em stderr nos dois modos."""
    log(f"{error['code']}: {error['message']} — {error['hint']}")
    return emit_result(
        args,
        command,
        success=False,
        exit_code=exit_code,
        data=data,
        error=error,
        text=text,
    )


def read_text(path: Any, reproduce: str) -> str:
    """Lê UTF-8; arquivo ausente vira erro 3 com diagnóstico acionável."""
    try:
        return path.read_text(encoding="utf-8")
    except FileNotFoundError:
        raise AioaError(
            structured_error(
                "io.not_found",
                f"arquivo não encontrado: {path}",
                reproduce,
                "verifique o caminho e o diretório de execução",
            ),
            EXIT_NOT_FOUND,
        ) from None
    except OSError as exc:
        raise AioaError(
            structured_error(
                "io.read",
                f"falha ao ler {path}: {exc.strerror or type(exc).__name__}",
                reproduce,
                "verifique permissões e o caminho",
            ),
            EXIT_INVALID,
        ) from None


class AioaError(Exception):
    """Erro de ferramenta com código estruturado e exit canônico."""

    def __init__(self, error: dict[str, Any], exit_code: int) -> None:
        super().__init__(error["message"])
        self.error = error
        self.exit_code = exit_code


def guard(command: str, args: argparse.Namespace, reproduce: str, fn):
    """Executa `fn`, convertendo AioaError em envelope/texto sem duplicar código."""
    try:
        return fn()
    except AioaError as exc:
        return emit_failure(
            args,
            command,
            exc.error,
            exit_code=exc.exit_code,
            text=f"ERROR {exc.error['message']}",
        )


def env_flag(name: str, default: bool = False) -> bool:
    """Flag de ambiente booleana para integração em CI (0/1, true/false)."""
    raw = os.environ.get(name)
    if raw is None:
        return default
    return raw.strip().lower() in {"1", "true", "yes", "on"}
