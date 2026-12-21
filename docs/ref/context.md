# Contexto do módulo (para agente)

- **Entrada pública:** `crates/html-auy/src/lib.rs` (reexports) e `MODULE.md` (contrato).
- **Operação principal:** `html!` valida tokens em compilação; `Page`/`Form`/`Field` montam bytes determinísticos; `SemanticNode` deriva as oito projeções.
- **Testes:** `crates/html-auy/tests/` (integração, `trybuild` em `tests/ui/`, snapshots) e testes de unidade em `src/`.
- **Verificação:** `./repo verify module=html-auy --strict` (único sinal de pronto).
- **Dependências:** apenas `html-auy-macros`; `html5ever`/`markup5ever_rcdom` só atrás da feature opcional `audit`; `no_std + alloc`, sem I/O.
- **Mesma verdade:** `SemanticNode` alimenta semantic/json/summary/trace/visual/voice/cli/telemetry; `table.rs` deriva de `spec/elements.toml`.
- **Exclusão e custo:** contraste, alvo, foco, layout e leitor de tela real são gates do consumidor; amostragem humana está em `not_verified` (nível E1) e custa sessão externa.
- **Fronteira de confiança:** dados do request e texto do modelo são dado; tipo e macro validam antes de renderizar; `Markup`/`TrustedMarkup` só nascem no crate; nenhuma ferramenta aberta.
- **Evidência:** `docs/evidence/` registra medição com commit/população; `not_verified` nunca conta como verde.
- **Leitura inicial:** `MODULE.md`, `crates/html-auy/src/lib.rs`, `crates/html-auy/src/escape.rs`, `crates/html-auy/tests/semantic.rs`, `docs/usage/README.md`.
