# ADR 0024 — Evidência de exclusão em `exclusion-evidence/1`

- Status: aceito
- Data: 2026-12-21

## Gatilho

O único registro de evidência usava o schema antigo `evidence.semantic/1` com `status: pending` e
o gate convertia pendência em `skip`, aceito por `--strict`. Faltavam camada, população, nível E,
baseline, facilitador, consentimento opaco e estados tri-values.

## Pedido

Registrar a ausência de amostragem real sem inventar aprovação e sem transformar pendência em
verde.

## População afetada

Pessoas que navegam com leitor de tela e formulários com erro; mantenedores que leem o relatório
de `verify`. A evidência é um registro de ausência, não uma afirmação sobre essas pessoas.

## Oráculo

`requester`: referência opaca ao pedido de produto (`st-all-one`); verificação derivada por
`tools/semantic_evidence.py validate` e pelo gate `evidence.semantic`.

## Contraexemplo

Registro sem amostragem real com `status: pass`, ou `repo verify --strict` saindo 0 com
`evidence.semantic` em `skip`/`not_verified`.

## Alternativa real

Manter `pending` como aviso: rejeitado porque `--strict` não distinguia pendência de aprovação e
o relatório não expunha o teto da afirmação.

## Escolha

Migrar `docs/evidence/semantic/field-error-announcement.json` para `exclusion-evidence/1` com
`status: not_verified`, `level: E1`, `population` e `assistive_tech` nomeados, `baseline`,
`facilitator` e `consent_ref` opacos. O validador aceita `not_verified` com aviso; `pass`/`fail`
exigem nível E1–E4 e nunca E0. `verify --strict` falha em `not_verified`.

## Consequência

O relatório usa `not_verified` (não `skip`), sem waiver contado como verde. A amostragem real
continua pendente e custa uma sessão externa com facilitador independente.

## Não provado

Não há observação real de leitor de tela; nenhum nível E2–E4 foi medido. O registro não promete
conformidade WCAG nem uso bem-sucedido.

## Gatilho de reavaliação

Quando houver amostragem real com consentimento fora do repositório e `git_sha` do commit testado.
