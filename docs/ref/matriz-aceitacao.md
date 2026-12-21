# Matriz de aceitação

**Status: contrato.** Cada verbo/ferramenta pública: formato, `--json`, erro/exit, estado e teste.

| Verbo/ferramenta | Formato | `--json` | Erro canônico / exit | Estado observado | Teste |
|---|---|---|---|---|---|
| `./repo ctx module=html-auy` | pacote de caminhos; `--brief` termina com verify | sim | `ctx.budget`/`unmatched.operation`, exit 2 | bytes ≤ 12.288 | `verify --self-test` |
| `./repo test module=html-auy` | resultado de testes | sim | `test.failed`, exit 1 | pass/fail | `repo` e CI |
| `./repo verify module=html-auy` | `gate-report/1` em `data` | sim | `verify.failed`, exit 1 em `--strict` | `pass/fail/not_verified/waived` | `verify --self-test` |
| `./repo gen --check` | tabela, preview e índice | sim | `gen.stale`, exit 4 | check | `repo` e CI |
| `./repo index --check` | índice + links | sim | `index.stale`, exit 4 | check | `repo` e CI |
| `python3 tools/validate_spec.py` | spec válida | sim | `spec.*`, exit 2 | check | `tools/tests` |
| `python3 tools/gen_spec.py --check` | tabelas | sim | `gen.stale`, exit 4 | check | `tools/tests` |
| `python3 tools/check_links.py` | links relativos | sim | `index.links_broken`, exit 1 | check | `tools/tests` |
| `python3 tools/semantic_evidence.py validate` | `exclusion-evidence/1` | sim | `evidence.*`, exit 2 | `not_verified` honesto | `tools/tests` |
| `python3 tools/agent_measure.py validate` | `agent-measure/1` | sim | `measure.*`, exit 3 se ausente | `not_verified` se ausente | `tools/tests` |
| `html!` / `#[derive(Msg)]` | compilação | n/a | `compile_error!` com span | pass/fail | `cargo test --test ui` |
| `Page` / `Form` / `Field` | bytes HTML determinísticos | n/a | erro de tipo ou `Result` | golden | `cargo test --workspace` |
| `SemanticNode::project` | oito projeções | n/a | `SemanticError` com `code` | pass/fail | `tests/semantic.rs` |
