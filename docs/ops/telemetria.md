# Telemetria e observabilidade

**Status: contrato.** `html-auy` é uma biblioteca `no_std + alloc` de transformação de dados: não
possui relógio, I/O, rede nem subscriber de telemetria.

## Política

- O crate **não** emite spans, métricas ou logs de runtime. `SemanticNode::telemetry` é uma
  projeção de dados do nó semântico, não instrumentação de execução.
- Instrumentação ambiente pertence ao consumidor ou a um módulo `telemetry-auy` externo; adicionar
  `tracing` como dependência normal violaria a regra dura 13 de `AGENTS.md` (crate público sem
  dependência normal).
- O gate `obs.instrument.coverage` permanece `not_run` com dono `st-all-one`, motivo declarado no
  `MODULE.md` e reavaliação em 2027-06-30. `not_run` não é verde.
- Se uma porta de telemetria for adotada, ela deve ser feature explícita, opcional, compatível com
  `no_std`, sem capturar argumentos de requisição, com redação testada e ADR ligada ao diff.

## Prova

`./repo verify module=html-auy --strict` imprime o `not_run` de `obs.instrument.*`; `RUSTDOCFLAGS`,
lints e testes provam a ausência de I/O e de relógio no núcleo.
