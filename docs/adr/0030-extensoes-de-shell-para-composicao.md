# ADR 0030 — Extensões explícitas de shell para composição tipada

- Status: aceito
- Data: 2026-12-21
- Dono: st-all-one

## Gatilho

O `template-auy` precisa compor documento com regiões que antes eram coladas pelo consumidor e
precisa emitir assets no fim do `<body>` e controlar a posse do `<h1>`. Sem API de shell, o
consumidor teria de concatenar bytes fora de `Page` ou perder o único emissor canônico.

## Pedido

Implementação completa de composição de página no `template-auy` sem permitir concatenação
silenciosa de HTML cru no consumidor (`_fire-test` e demais consumidores).

## População afetada

Consumidores de `html-auy` que usam `Page`/`ShellData`/`View`; o custo de não mudar é continuar
dependente de concatenação manual para assets no corpo e `h1` da view.

## Oráculo

Testes `crates/html-auy/tests/page.rs` e `crates/template-auy/tests/page.rs`; a prova de
composição é a saída de `Page` canônica.

## Contraexemplo

`Page` emite dois `h1`, ignora `body_assets`, ou o skip link aponta para um `main` diferente do
id configurado; `TemplatePage` aceita região `h1` ou asset fora do plano estrito.

## Alternativa real

1. Deixar o consumidor concatenar `<script>` ou `Markup` no documento: rejeitada; contorna escape e
   ordem canônica.
2. Permitir `body` arbitrário em `ShellData` como `Markup`: rejeitada; amplia superfície sem
   contrato de posição.
3. Expor no `html-auy` apenas posse do `h1`, `main_id` e assets de fim de corpo, validados por
   `Page`: escolhida; preserva `Page` como único emissor.

## Escolha

- `View::with_own_heading`/`owns_heading` suprimem o `h1` do shell; o consumidor permanece
  responsável pelo `h1` único, e `TemplatePage` só usa a supressão quando a AST conta exatamente um.
- `ShellData::main_id` move o destino do skip link e o `<main id>` juntos.
- `ShellData::body_assets`/`replace_body_assets` emitem assets depois de modais e antes de
  `</body>`; `ShellData::assets` continua no `<head>`.
- `Regions` expõe leitura (`get_header`, `get_before_main`, `get_after_main`, `get_footer`) e
  `ShellData::get_regions` para composição sem colisão; conflito de região falha em
  `TemplatePage`.

## Consequência

O shell ganha cinco extensões pequenas e testadas; `Page` continua sendo o único emissor de bytes do
documento e `html!` não constrói elementos de shell.

## Riscos residuais

A auditoria de acessibilidade do documento final e a verificação de que o consumidor não duplica
`h1` em markup dinâmico continuam dependendo do uso correto de `TemplatePage` e do gate do
consumidor.

## Não provado

Nenhuma verificação de leitor de tela foi executada nesta mudança; o teste garante apenas ordem de
bytes e metadados.

## Gatilho de reavaliação

Reabrir se outro consumidor precisar de região de shell além das quatro já declaradas ou se o
contrato de `Page` mudar.
