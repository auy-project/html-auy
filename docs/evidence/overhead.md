# Overhead de instrumentação

**Status: manual pendente.** O crate não instrumenta runtime (ver `docs/ops/telemetria.md`), então
não há baseline de overhead de telemetria para medir. Instrumento, commit e população ficam
registrados aqui quando uma porta de telemetria existir.

- Dono: `st-all-one`.
- Próximo comando: `cargo bench --bench render` e comparação A/B fora do crate, no consumidor.
- Limite: benchmark não é gate nem prova de uso real por população.
