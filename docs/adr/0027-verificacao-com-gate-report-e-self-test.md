# ADR 0027 — `repo verify` real, `gate-report/1` e self-test adversarial

- Status: aceito
- Data: 2026-12-21

## Gatilho

O `repo verify` definia gates de fmt/clippy/test/doc sem chamá-los, emitia `skip` fora do
conjunto fechado, não tinha `claim`/`not_proven`/`not_run` no schema e aceitava pendência em
`--strict`. O sinal de pronto podia ficar verde sem compilar, testar ou documentar.

## Pedido

Fazer `repo verify` executar os gates reais em ordem fixa, acumular falhas, emitir
`gate-report/1` e provar com fixtures `bad`/`good` que cada gate distingue o caso quebrado.

## População afetada

Mantenedores, CI, release e qualquer agente que use `./repo verify module=html-auy --strict`
como único sinal de pronto.

## Oráculo

`derived`: `tools/verify_self_test.py`, `tools/check_manifest.py`, `tools/check_lint_sync.py`,
`tools/check_surface.py`, `tools/check_manifest_identity.py` e o próprio `repo`.

## Contraexemplo

`repo verify --strict` sai 0 com `evidence.semantic` em `not_verified`, `fmt` quebrado ou
`lint.clippy` não executado; ou o fixture `bad` de uma invariante passa.

## Alternativa real

Manter o relatório pequeno com `skip` e confiar no CI separado: rejeitado porque `verify` é o único
sinal de pronto e o relatório precisa ser dado auditável, não booleano.

## Escolha

Gates em ordem canônica, `status` fechado em `pass|fail|not_verified|waived`, `not_run` fora do
veredito com `required_at`/`reason`, `summary` por estado e `--strict` bloqueando
`fail`/`not_verified`/`waived`. `--self-test` roda fixtures temporários `bad`/`good` sem contaminar
o repositório. Gate sem ferramenta local vai para `not_run`; nunca para `pass`.

## Consequência

O relatório é válido no schema `gate-report/1`; falhas são acumuladas; CI e release repetem o
mesmo caminho. O custo é maior tempo de `verify`, amortizado por cargo cache e gates focados.

## Não provado

Não prova que os testes cubram todas as populações nem substitui revisão humana; `not_run` de
ferramentas ausentes continua dívida declarada com dono e `required_at`.

## Gatilho de reavaliação

Quando o catálogo MAIA ou `project-guidelines/docs/02` mudar os estados, o schema ou a ordem dos
gates.
