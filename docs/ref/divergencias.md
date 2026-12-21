# Divergências de contrato

**Status: contrato.** Toda borda em que a intuição mais óbvia não vale, com risco, mitigação e o
teste que trava.

| Borda | Contrato | Risco se ignorado | Teste que trava |
|---|---|---|---|
| Texto literal em `html!` | Não existe; use `Msg`, `Text::new` ou `(markup)` | injeção ou i18n frágil | `tests/ui/literal_*.rs` |
| `<form>` no macro | Não compila; use `Form::open` com CSRF | CSRF ausente | `tests/ui/form_in_macro.rs`, `tests/ui/form_without_csrf.rs` |
| `Markup` a partir de `String` | Não existe construtor público | bypass de escape | `tests/ui/markup_from_string.rs` |
| `style=` | Escape hatch auditado, sem sanitização CSS | XSS/CSP quebrado | `tests/ui` e `tests/escape_props.rs` |
| Documento completo | Só `Page` emite `html/head/body/main/title` | duplicates e headings inválidos | `tests/ui/*document*` e `tests/page.rs` |
| Ordem de atributos/classes | Canônica, independente de mapa/locale | `ETag` instável | `tests/golden.rs`, `tests/determinism.rs` |
| Evidência humana | `not_verified` até haver amostra real | afirmar uso sem prova | `docs/evidence/`, `tools/semantic_evidence.py` |
| Cache de asset | Hash canônico `AssetVersion`; sem hash, revalidação | cache imutável de conteúdo mutável | `tests/asset_plan.rs` |
| Erro de campo | `role=alert` no nó do `aria-describedby` | leitor de tela não anuncia | `tests/field.rs` |
| Fronteira de cofre | `Markup` confiável só nasce do crate | XSS no consumidor | `tests/third_party.rs` |
