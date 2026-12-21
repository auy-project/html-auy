# ADR 0023 — Exceções locais de lint e ausência de telemetria runtime

- Status: aceito
- Data: 2026-12-21

## Gatilho

O bloco canônico AUY exige lints estritos e telemetria global; `html-auy` é uma biblioteca
`no_std + alloc` sem I/O e seus testes usam `expect`/`unwrap` como mecanismo de localização de
falha. Sem decisão registrada, a diferença entre `clippy.toml` local e o template parecia descuido.

## Pedido

Manter o rigor de lint sem transformar o corpus de testes em ruído e declarar, em vez de omitir,
por que não há telemetria de runtime.

## População afetada

Mantenedores (clippy/CI) e consumidores do crate público (árvore de dependências). Pessoas que
usam tecnologia assistiva não são afetadas por esta decisão.

## Oráculo

`expert`: referência opaca `st-all-one` (owner do repositório); verificação derivada por
`cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` e pelos gates
`obs.instrument.*` do `repo`.

## Contraexemplo

Relaxar `unwrap_used` em código de biblioteca, ou adicionar `tracing` como dependência normal,
sem ADR e sem gate; ou esconder `obs.instrument.*` do relatório em vez de listá-lo em `not_run`.

## Alternativa real

Adotar o template de `clippy.toml` sem exceções: rejeitado porque o corpus de testes usa
`expect`/`unwrap` intencionalmente e a migração completa seria uma mudança separada, não um efeito
colateral desta correção. Adicionar `tracing` normal: rejeitado pela regra dura 13 de `AGENTS.md`
e pela árvore `no_std`.

## Escolha

- Código de biblioteca permanece com `unwrap_used`, `expect_used`, `panic`, indexação e aritmética
  não verificada negados; `clippy.toml` mantém apenas as exceções de teste já existentes.
- `excessive-nesting-threshold = 5` permanece com justificativa de parser/codegen manual.
- O crate não emite runtime de telemetria; `obs.instrument.coverage` verifica a ausência e os
  demais gates `obs.instrument.*` ficam em `not_run` com dono e motivo.
- Reavaliação em 2027-06-30.

## Consequência

O template `clippy.toml` continua sendo a referência; as divergências ficam registradas aqui,
com validade. CI roda o gate de lint nos dois conjuntos de features e o script de instrumentação
impede telemetria acidental.

## Não provado

Não prova que os testes usam `expect` apenas onde necessário, nem efetividade de observabilidade
do consumidor. A cobertura de instrumentação por função permanece `not_measured`.

## Gatilho de reavaliação

2027-06-30, ou quando `telemetry-auy` oferecer porta `no_std` estável para o crate.
