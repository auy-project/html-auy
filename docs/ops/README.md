# Operação

**Status: contrato.** Runbook e política operacional do repositório.

- [`runbook.md`](runbook.md) — preparação, publicação e incidentes de release.
- [`telemetria.md`](telemetria.md) — instrumentação e o limite explícito de `no_std`.
- [`release-0.2.3.md`](release-0.2.3.md) — checklist da versão 0.2.3.
- [`release-0.2.0.md`](release-0.2.0.md) — checklist histórico da versão 0.2.0.

O crate não faz I/O, não lê ambiente e não publica telemetria em runtime; qualquer instrumentação
futura precisa respeitar a regra 13 de `AGENTS.md` e a decisão registrada em ADR.
