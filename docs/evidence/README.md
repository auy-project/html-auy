# Evidência

**Status: medido parcialmente.** Evidência nunca é contrato; o contrato está em `MODULE.md` e nas
ADRs.

- [`agent/README.md`](agent/README.md) — dataset fixo de medição; `agent-measure/1` permanece sem
  medições versionadas porque não há `output_tokens` do provedor.
- [`agent/dataset.jsonl`](agent/dataset.jsonl) — tarefas congeladas.
- [`semantic/field-error-announcement.json`](semantic/field-error-announcement.json) — registro
  `exclusion-evidence/1` em `not_verified` (amostragem com leitor de tela pendente; nível E1).
- [`overhead.md`](overhead.md) — medicação de overhead pendente (`not_run`, dono `st-all-one`).

**Nada aqui é inventado:** status `not_verified`/`pending` é o estado honesto até existir
instrumento, commit e população nomeada. `repo verify` trata `not_verified` como bloqueio em
`--strict`.
