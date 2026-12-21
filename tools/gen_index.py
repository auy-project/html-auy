#!/usr/bin/env python3
"""Gera ou verifica `index.json` a partir de todos os `MODULE.md` do repositório.

`index/1` é um índice derivado: nenhum campo é escrito à mão. `manifestsHash` é o
SHA-256 dos bytes canônicos dos manifestos (caminho relativo + conteúdo UTF-8),
em ordem determinística — o mesmo conjunto de arquivos produz o mesmo hash.

Uso:
    python3 tools/gen_index.py                 # escreve index.json
    python3 tools/gen_index.py --check         # compara bytes com o arquivo versionado
    python3 tools/gen_index.py --json          # envelope AIOA (com --check ou não)
    python3 tools/gen_index.py --root DIR      # raiz alternativa (testes)

Saída textual: uma linha por manifesto e um resumo. `--check` falha com 4 (conflito)
se o índice versionado estiver desatualizado.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path
from typing import Any

from aioa_io import (
    add_json_flag,
    emit_failure,
    emit_result,
    structured_error,
)

SCHEMA = "index/1"
DEFAULT_ROOT = Path(__file__).resolve().parent.parent
INDEX_NAME = "index.json"


def module_paths(root: Path) -> list[Path]:
    """Todo `MODULE.md` versionado, incluindo a raiz, ordenado por caminho relativo."""
    paths = [p for p in root.rglob("MODULE.md") if ".git" not in p.parts and "target" not in p.parts]
    return sorted(paths, key=lambda p: p.relative_to(root).as_posix())


def _section(text: str, heading: str) -> list[str]:
    """Linhas de uma seção `## Nome` (até a próxima seção do mesmo nível)."""
    lines: list[str] = []
    active = False
    for line in text.splitlines():
        if line.startswith("## "):
            active = line.strip() == heading
            continue
        if active:
            lines.append(line)
    return lines


def front_matter(text: str) -> dict[str, Any]:
    """Subconjunto de YAML do MODULE.md: mapas, listas `- item` e `[]`.

    Sem dependência externa: o formato dos manifestos é deliberadamente pequeno.
    A indentação da primeira linha filha decide se a chave abre mapa ou lista.
    """
    if not text.startswith("---\n"):
        return {}
    end = text.find("\n---", 4)
    if end < 0:
        end = len(text)
    body = [
        (len(line) - len(line.lstrip(" ")), line.strip())
        for line in text[4:end].splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]

    def parse(position: int, indent: int) -> tuple[Any, int]:
        if position >= len(body):
            return {}, position
        if body[position][1].startswith("- "):
            items: list[Any] = []
            while position < len(body) and body[position][0] == indent and body[position][1].startswith("- "):
                items.append(body[position][1][2:].strip().strip('"\''))
                position += 1
            return items, position
        mapping: dict[str, Any] = {}
        while position < len(body) and body[position][0] == indent and not body[position][1].startswith("- "):
            line = body[position][1]
            if ":" not in line:
                position += 1
                continue
            key, raw = (part.strip() for part in line.split(":", 1))
            position += 1
            if raw == "[]":
                mapping[key] = []
            elif raw:
                mapping[key] = raw.strip('"\'')
            elif position < len(body) and body[position][0] > indent:
                mapping[key], position = parse(position, body[position][0])
            else:
                mapping[key] = {}
        return mapping, position

    parsed, _ = parse(0, body[0][0]) if body else ({}, 0)
    return parsed if isinstance(parsed, dict) else {}


def _items(value: Any) -> list[str]:
    if isinstance(value, list):
        return [str(item) for item in value]
    if isinstance(value, str) and value:
        return [value]
    return []

def _roles(value: Any) -> dict[str, list[str]]:
    if isinstance(value, dict):
        return {str(key): _items(item) for key, item in value.items()}
    return {}


def _commands(meta: dict[str, Any]) -> dict[str, str]:
    """Comandos vêm de `commands:` no front matter; nada é inventado."""
    raw = meta.get("commands", {})
    if isinstance(raw, dict):
        return {str(k): str(v) for k, v in raw.items()}
    return {}


def parse_module(path: Path, root: Path) -> dict[str, Any]:
    """Extrai o contrato público; campos ausentes viram listas vazias (não inventados)."""
    text = path.read_text(encoding="utf-8")
    rel = path.relative_to(root).as_posix()
    meta = front_matter(text)
    public = meta.get("public", {})
    public = public if isinstance(public, dict) else {}
    data = meta.get("data", {})
    data = data if isinstance(data, dict) else {}
    return {
        "id": str(meta.get("id") or path.parent.name),
        "token": str(meta.get("token") or path.parent.name),
        "owner": str(meta.get("owner") or ""),
        "context": meta.get("context") if isinstance(meta.get("context"), dict) else {},
        "roles": _roles(meta.get("roles")),
        "public_contracts": _items(public.get("contracts")),
        "published_events": _items(public.get("events")),
        "data": {"tables": _items(data.get("tables"))},
        "commands": _commands(meta),
        "manifest": rel,
    }


def canonical_bytes(paths: list[Path], root: Path) -> bytes:
    """Bytes canônicos: `relpath\\0conteudo\\0` por manifesto, em ordem de caminho."""
    chunks: list[bytes] = []
    for path in paths:
        rel = path.relative_to(root).as_posix()
        chunks.append(rel.encode("utf-8") + b"\0" + path.read_bytes() + b"\0")
    return b"".join(chunks)


def manifests_hash(paths: list[Path], root: Path) -> str:
    return "sha256:" + hashlib.sha256(canonical_bytes(paths, root)).hexdigest()


def build_index(root: Path) -> dict[str, Any]:
    paths = module_paths(root)
    if not paths:
        raise ValueError("nenhum MODULE.md encontrado")
    return {
        "schema": SCHEMA,
        "generated": "@generated by tools/gen_index.py — do not edit",
        "manifestsHash": manifests_hash(paths, root),
        "modules": [parse_module(path, root) for path in paths],
    }


def render(index: dict[str, Any]) -> str:
    return json.dumps(index, ensure_ascii=False, indent=2, sort_keys=False) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    add_json_flag(parser)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--root", default=str(DEFAULT_ROOT))
    parser.add_argument("--out", default="")
    args = parser.parse_args(sys.argv[1:] if argv is None else argv)
    root = Path(args.root).resolve()
    out = Path(args.out) if args.out else root / INDEX_NAME
    try:
        index = build_index(root)
    except (ValueError, OSError) as exc:
        return emit_failure(
            args, "gen_index",
            structured_error("index.invalid", str(exc), "python3 tools/gen_index.py --check",
                             "verifique os MODULE.md"),
            exit_code=8, text=f"ERROR {exc}",
        )
    text = render(index)
    if args.check:
        current = out.read_text(encoding="utf-8") if out.exists() else ""
        stale = current != text
        error = None
        if stale:
            error = structured_error(
                "index.stale",
                f"{out.name} divergente dos manifestos",
                "python3 tools/gen_index.py",
                "regenere o índice com python3 tools/gen_index.py",
            )
        return emit_result(
            args, "gen_index", success=not stale, exit_code=4 if stale else 0,
            data={"schema": SCHEMA, "manifestsHash": index["manifestsHash"],
                  "modules": len(index["modules"]), "stale": stale},
            error=error,
            text=f"{out.name} em dia: {len(index['modules'])} módulo(s), {index['manifestsHash']}\n"
                 if not stale else "",
        )
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text, encoding="utf-8")
    lines = "".join(f"{m['manifest']}: {m['id']} ({m['token']})\n" for m in index["modules"])
    lines += f"index: {index['manifestsHash']}\n"
    return emit_result(
        args, "gen_index", success=True, exit_code=0,
        data={"schema": SCHEMA, "manifestsHash": index["manifestsHash"],
              "modules": len(index["modules"]), "written": str(out)},
        text=lines,
    )


if __name__ == "__main__":
    sys.exit(main())
