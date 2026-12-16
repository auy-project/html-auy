# ADR 0017 — Reestrutura de API sem `allow` amplo

- Status: aceito
- Data: 2026-12-11

## Contexto

`cargo clippy --workspace --all-targets --all-features -- -D warnings` acusava 29 erros: funções com
sete argumentos, `#[expect]` injustificado, `format!` redundante, indexação/aritmética em `const fn`,
`Option` tratado com `match` e documentação sem `# Errors`. Silenciar com `#[allow(...)]` amplo
tornaria o gate ficção e violaria a regra 10.

## Decisão

1. `SemanticNode::try_new` passa a receber `SemanticNodeInput::new(id, name, nature, value, lang)`
   com `.status(...)`/`.alternative(...)`; a validação continua única em `try_new`.
2. `Timestamp::try_new` passa a receber `TimestampParts::new(date, hour, minute, second, offset)`.
3. `CustomControls::accessible()` devolve `CustomControls::ACCESSIBLE`, um único valor com nomes
   textuais e operação por teclado; não há construtor com `false`.
4. `Mime::new` compara o prefixo validado com `get(..len)` (sem indexação), `lower_ascii` deixa de
   ser `const` porque `slice::get` não é const nesta toolchain, e a aritmética usa `saturating_add`.
5. Todas as funções que devolvem `Result` documentam `# Errors`; `const fn` sugeridos pelo lint
   passam a ser `const`; expectation injustificada em `Video` é removida. Onde um `#[expect]` é
   necessário em auxiliar de teste, ele fica no item exato e com `reason`.

## Consequências

- Migração: chamadores de `SemanticNode::try_new`, `Timestamp::try_new` e
  `CustomControls::accessible(true, true)` devem usar os novos tipos/atalho; os testes do crate
  foram migrados no mesmo diff.
- Nenhum `#[allow(...)]` foi introduzido para esconder erro de lint.
- Verificação: `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`,
  `cargo test --workspace --locked`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| `#[allow(clippy::too_many_arguments, clippy::indexing_slicing, …)]` no crate | mata o gate sem corrigir a causa |
| Manter as assinaturas e só documentar os lints | falha com `-D warnings`; não é correção |
| Construtores com `bool` posicional | `fn_params_excessive_bools` é `deny`, e `false` já é estado inválido |
| `unwrap`/`expect` em código de biblioteca | proibido pela regra 10 |
