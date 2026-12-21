# Documentação

A documentação está separada por finalidade. A raiz de `docs/` contém apenas este índice.

| Pasta | Finalidade |
|---|---|
| [`design/`](design/README.md) | princípios, arquitetura, vocabulário, segurança, acessibilidade, testes e histórico de design |
| [`adr/`](adr/README.md) | decisões técnicas em ADRs numerados e imutáveis |
| [`ref/`](ref/README.md) | referência derivada: API, divergências e matriz de aceitação |
| [`usage/`](usage/README.md) | wiki operacional: como implementar uma aplicação com o crate |
| [`ops/`](ops/README.md) | runbook, telemetria e publicação |
| [`evidence/`](evidence/README.md) | medição com instrumento, commit e população; nunca contrato |
| [`../MODULE.md`](../MODULE.md) | manifesto do produto: dono, token, contrato, comandos e invariantes |
| [`../repo`](../repo) | superfície única de contexto, teste, verificação, geração e índice |

## Por onde começar

- **Entender o projeto:** [`design/00-principios.md`](design/00-principios.md) e
  [`design/01-arquitetura.md`](design/01-arquitetura.md).
- **Implementar uma aplicação:** [`usage/README.md`](usage/README.md) e
  [`usage/17-guia-de-implementacao.md`](usage/17-guia-de-implementacao.md).
- **Entender o contrato:** [`design/29-semantica-e-gates.md`](design/29-semantica-e-gates.md) e as
  ADRs de [0003](adr/0003-manifesto-raiz-e-superficie-repo.md) a
  [0023](adr/0023-excecoes-de-lint-e-clippy.md).
- **Operar e publicar:** [`ops/README.md`](ops/README.md) e [`ref/matriz-aceitacao.md`](ref/matriz-aceitacao.md).
- **Consultar uma decisão:** [`adr/README.md`](adr/README.md) e o registro histórico em
  [`design/13-decisoes.md`](design/13-decisoes.md).

## Limites

`design/` explica o **porquê** e o contrato; `usage/` explica o **como**; `adr/` registra a decisão
que mudou o contrato; `ref/` é derivado; `ops/` é procedimento; `evidence/` é medição. Uma decisão
nova não reescreve o passado: ela é um ADR novo que pode superar um anterior.
