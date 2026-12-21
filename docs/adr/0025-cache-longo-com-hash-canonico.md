# ADR 0025 — Cache longo apenas com hash canônico do router

- Status: aceito
- Data: 2026-12-21

## Gatilho

`AssetPlan::resolve` marcava `immutable` quando qualquer segmento do path tinha 6–64 dígitos hex,
enquanto `docs/17` exige `?v=<prefixo de 12 hex do sha256 do conteúdo>` gerado pelo router
(`AssetVersion`). Um nome de arquivo podia parecer hash sem ser identidade de conteúdo.

## Pedido

Impedir cache imutável de conteúdo mutável: sem `AssetVersion` canônico, o prazo fica limitado a
86400 s e a URL precisa carregar o `?v=` exato.

## População afetada

Consumidores que publicam assets com cache de borda/CDN; mantenedores do contrato de asset.

## Oráculo

`derived`: testes de `asset_plan`/`shell` e gate `size.file_length` + `cargo test`; a regra está em
`docs/17` e no ADR 0014.

## Contraexemplo

Servir `app.a1b2c3.css` (hex no nome, sem `AssetVersion`) com `immutable` por um ano; ou CSS
trocado na mesma URL continuar válido no cache.

## Alternativa real

Aceitar qualquer hex no path por heurística: rejeitado porque confunde nome de arquivo com hash de
conteúdo e quebra a garantia de invalidação.

## Escolha

`AssetPlan`/`CachePlan` só autorizam `immutable`/um ano para assets com `AssetVersion` canônico;
`resolve` recusa política imutável sem versão; URL divergente do `?v=` canônico é 404. Sem
`AssetVersion`, o teto é 86400 s e a URL é revalidável.

## Consequência

O path com hex arbitrário deixa de ser atalho para cache imutável; consumidores precisam usar
`Asset::versioned_url()`/`AssetVersion`. Testes de `asset_plan` cobrem o contraexemplo.

## Não provado

Não prova que CDNs externas respeitam o cabeçalho nem que o conteúdo servido é o mesmo em todos
os PoPs; isso é gate do consumidor.

## Gatilho de reavaliação

Quando o contrato global de hash de asset mudar em `project-guidelines/docs/17`.
