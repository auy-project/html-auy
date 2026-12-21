#!/usr/bin/env python3
"""Compara `[workspace.lints]` e os `[lints] workspace = true` com o bloco canônico AUY."""
from __future__ import annotations

import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

CANONICAL = {
    "rust": {
        "unsafe_code": "forbid", "missing_docs": "warn", "unused_qualifications": "deny",
        "unused_lifetimes": "deny", "elided_lifetimes_in_paths": "deny",
        "single_use_lifetimes": "deny", "trivial_casts": "deny",
        "trivial_numeric_casts": "deny", "unreachable_pub": "warn",
        "unsafe_op_in_unsafe_fn": "deny", "let_underscore_drop": "deny",
        "macro_use_extern_crate": "deny", "meta_variable_misuse": "deny",
        "non_ascii_idents": "deny", "noop_method_call": "deny",
        "unused_import_braces": "deny", "variant_size_differences": "warn",
    },
    "rustdoc": {"broken_intra_doc_links": "deny", "unused_footnote_definition": "deny"},
    "cargo": {"unused_dependencies": "deny", "redundant_homepage": "deny"},
    "clippy": {
        "unwrap_used": "deny", "expect_used": "deny", "panic": "deny",
        "unreachable": "deny", "indexing_slicing": "deny",
        "arithmetic_side_effects": "deny", "as_conversions": "deny",
        "disallowed_types": "deny", "disallowed_methods": "deny",
        "disallowed_macros": "deny", "disallowed_fields": "deny",
        "print_stdout": "deny", "print_stderr": "deny", "todo": "deny",
        "unimplemented": "deny", "dbg_macro": "deny", "mem_forget": "deny",
        "allow_attributes_without_reason": "deny", "wildcard_imports": "deny",
        "multiple_unsafe_ops_per_block": "deny", "undocumented_unsafe_blocks": "deny",
        "exit": "deny", "disallowed_names": "deny", "absolute_paths": "warn",
        "excessive_nesting": "warn", "assert_is_empty": "allow",
        "missing_safety_doc": "warn",
    },
}


def main() -> int:
    errors: list[str] = []
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    lints = manifest.get("workspace", {}).get("lints", {})
    for group, expected in CANONICAL.items():
        actual = lints.get(group, {})
        for key, level in expected.items():
            value = actual.get(key)
            if isinstance(value, dict):
                value = value.get("level")
            if value != level:
                errors.append(f"[workspace.lints.{group}] {key}={value!r}, esperado {level!r}")
    for crate in ("html-auy", "html-auy-macros", "html-auy-macros-core"):
        data = tomllib.loads((ROOT / "crates" / crate / "Cargo.toml").read_text(encoding="utf-8"))
        if data.get("lints") != {"workspace": True}:
            errors.append(f"crates/{crate}/Cargo.toml sem [lints] workspace = true")
    if "--json" in sys.argv:
        print(json.dumps({"success": not errors, "command": "check_lint_sync",
                          "data": {"errors": errors}, "error": None if not errors else errors[0],
                          "warnings": []}, ensure_ascii=False))
    else:
        for error in errors:
            print(f"ERRO: {error}")
        if not errors:
            print("lint-sync: ok")
    return 0 if not errors else 1


if __name__ == "__main__":
    sys.exit(main())
