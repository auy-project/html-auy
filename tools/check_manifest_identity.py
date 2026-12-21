#!/usr/bin/env python3
"""Valida identidade crates.io e metadados docs.rs via `cargo metadata`."""
from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REQUIRED = ("name", "version", "description", "license", "repository", "rust_version",
            "keywords", "categories")


def main() -> int:
    proc = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"],
        cwd=ROOT, capture_output=True, text=True, check=False,
    )
    errors: list[str] = []
    if proc.returncode != 0:
        errors.append("cargo metadata falhou: " + proc.stderr.strip()[:300])
    else:
        meta = json.loads(proc.stdout)
        for package in meta.get("packages", []):
            name = package.get("name", "?")
            for field in REQUIRED:
                if not package.get(field):
                    errors.append(f"{name}: campo ausente {field}")
            if package.get("documentation"):
                errors.append(f"{name}: documentation deve ser omitido (docs.rs é o destino)")
            publish = package.get("publish")
            if publish is not None and "crates-io" not in publish:
                errors.append(f"{name}: publish deve incluir crates-io")
            docs_rs = package.get("metadata", {}).get("docs", {}).get("rs", {})
            if docs_rs.get("all-features") is not True and docs_rs.get("all_features") is not True:
                errors.append(f"{name}: docs.rs sem all-features=true")
            args = docs_rs.get("rustdoc-args") or docs_rs.get("rustdoc_args") or []
            if "docsrs" not in " ".join(args):
                errors.append(f"{name}: docs.rs sem rustdoc-args --cfg docsrs")
    if "--json" in sys.argv:
        print(json.dumps({"success": not errors, "command": "check_manifest_identity",
                          "data": {"errors": errors}, "error": None if not errors else errors[0],
                          "warnings": []}, ensure_ascii=False))
    else:
        for error in errors:
            print(f"ERRO: {error}")
        if not errors:
            print("manifest-identity: ok")
    return 0 if not errors else 1


if __name__ == "__main__":
    sys.exit(main())
