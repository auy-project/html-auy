# ADR 0022 — Manifesto único e Contratos de Fronteira

- Status: aceito (supersede parcialmente o ADR 0008 quanto aos manifestos de crate)
- Data: 2026-12-21

## Gatilho

O repositório tinha quatro `MODULE.md` divergentes (raiz e três crates), invariantes sem
`oracle`/`counterexample` e nenhum Contrato de Fronteira `boundary-contract/1`. A superfície
pública real não cabia no contrato declarado e o `surface.exports` apenas fazia quatro `grep`s.

## Pedido

Uma única fonte de contrato para o módulo, com invariantes julgáveis e contratos de fronteira
derivados capazes de dizer o que cada prova cobre e o que ela não cobre.

## População afetada

Mantenedores do módulo, consumidores da API pública e agentes que recebem `ctx`. As populações
de usuários finais só são alcançadas por evidência de exclusão, não por este ADR.

## Oráculo

`derived`: `tools/check_manifest.py`, `tools/check_surface.py`, `tools/gen_boundaries.py --check`
e `./repo verify module=html-auy --strict`.

## Contraexemplo

Manter `crates/*/MODULE.md` com contratos diferentes da raiz e uma invariante sem `oracle` ou
`counterexample`; ou declarar `public.contracts` sem o símbolo reexportado em `lib.rs`.

## Alternativa real

Manter quatro manifestos e sincronizá-los manualmente: rejeitado porque cria duas verdades e o
gate de superfície continuaria aprovando um contrato incompleto.

## Escolha

Um único `MODULE.md` na raiz, com `adoption: critical`, `waivers: []`, `public.contracts`
completo, invariantes com `oracle: derived` e `counterexample`, e
`docs/ref/boundary-contracts.jsonl` gerado por `tools/gen_boundaries.py`.

## Consequência

`gen_index.py` passa a indexar um único módulo; `surface.exports` compara a superfície real;
`boundary.contracts` fiscaliza o derivado; links para manifestos de crate deixam de existir.

## Não provado

O contrato de fronteira derivado não mede uso por população, contraste, foco ou layout; essas
afirmações continuam dependendo de evidência `exclusion-evidence/1` e gates do consumidor.

## Gatilho de reavaliação

2027-06-30 ou quando houver mais de um crate de superfície com contrato público independente.
