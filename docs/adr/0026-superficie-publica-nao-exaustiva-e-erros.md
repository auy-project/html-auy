# ADR 0026 — Superfície pública não exaustiva e modelo de erro uniforme

- Status: aceito
- Data: 2026-12-21

## Gatilho

Enums e erros públicos podiam crescer sem `#[non_exhaustive]`, e erros de ferramentas/domínio
tinham formatos diferentes (`code`/`reproduce`/`hint`/`retryable` em alguns tipos, texto ou apenas
`Display` em outros), contra `docs/06` §4.1 e `docs/11` §2.

## Pedido

Preservar compatibilidade futura e permitir que o consumidor trate erro por código e recuperação
sem depender de texto livre.

## População afetada

Consumidores da API pública que casam enums/erros e mantenedores de ferramentas e testes.

## Oráculo

`derived`: `cargo clippy`, `cargo test --workspace --all-features --locked`, `tests/ui` e
`./repo verify`.

## Contraexemplo

Adicionar uma variante a um enum público não exaustivo sem quebra (ou quebrar consumidores por
falta de `#[non_exhaustive]`); ou receber erro de biblioteca sem `code()`/`retryable()` estáveis.

## Alternativa real

Manter enums exaustivos e erros heterogêneos: rejeitado porque toda evolução vira breaking change
em `0.x` e o consumidor volta a distinguir erro por `to_string()`.

## Escolha

Enums/structs públicos que podem crescer recebem `#[non_exhaustive]`; erros públicos seguem o
contrato comum com `code()`, `retryable()` e mensagem sem PII; ferramentas usam o envelope
`{code, message, reproduce, hint, retryable}`. Tipos já selados/fechados permanecem fechados
quando a exaustividade é a garantia.

## Consequência

Novas variantes deixam de ser quebra obrigatória; consumidores precisam de `_` em matches de
enums não exaustivos. Erros de domínio e ferramenta passam a ser testados por `code()` e
`retryable()`, não por texto.

## Não provado

Não roda `cargo semver-checks` contra baseline sem versão publicada; a primeira publicação é o
baseline. Não prova ergonomia de cada mensagem para pessoas.

## Gatilho de reavaliação

Quando houver baseline publicado no crates.io ou uma quebra de API exigir novo ADR.
