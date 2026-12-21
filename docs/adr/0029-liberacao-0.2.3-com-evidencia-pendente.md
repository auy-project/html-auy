# ADR 0029 — Liberação 0.2.3 com evidência pendente

- Status: aceito
- Data: 2026-12-21
- Versão: 0.2.3
- Dono: st-all-one
- Validade: 2026-12-31 ou até o próximo release, o que vier primeiro

## Gatilho

O pipeline de release da tag `v0.2.3` executou `./repo verify module=html-auy --strict` e foi
bloqueado por dois gates honestos em `not_verified`: `evidence.semantic` (amostragem com leitor de
tela ainda não realizada) e `agent.measure` (sem medições versionadas com `output_tokens` do
provedor). O relatório existe em [`../ops/release-0.2.3.md`](../ops/release-0.2.3.md).

## Pedido

Autorização do dono em 2026-12-21: “faça o necessário para o ci/cd correr bem e chegar ao release”.
A decisão não promove nenhum registro a `pass` e não altera o bloqueio de `--strict`.

## População afetada

Consumidores de `html-auy 0.2.3`, mantenedores do CI/release e pessoas que usam leitor de tela em
formulários com erro. Nenhuma pessoa foi recrutada para amostragem nesta liberação; por isso o
nível E permanece E1 e a afirmação de uso real continua fora de escopo.

## Oráculo

`requester/st-all-one`. O comando de prova é `python3 tools/check_release_decision.py --json` e
`./repo verify module=html-auy --strict --release`; `--strict` sozinho continua retornando não zero
quando há `not_verified`.

## Contraexemplo

O release passa com `fail > 0`, ou com `not_verified` sem ADR de liberação aceita para a versão do
workspace, ou com `evidence.semantic`/`agent.measure` promovidos a `pass` sem amostragem/medição
real. `repo verify module=html-auy --strict` sem `--release` continua falhando.

## Alternativa real

1. Manter o release bloqueado até recrutar pessoa com leitor de tela e registrar medições com
   `output_tokens`: correta, mas custa uma sessão externa e não atende ao pedido de publicar a
   `0.2.3`.
2. Marcar os dois registros como `pass`: rejeitada; fabrica evidência de acessibilidade e de custo
   de agente.
3. Rodar o workflow sem `--strict`: rejeitada; esconde falhas junto com pendências.

A escolha mantém `--strict` intacto, adiciona o modo de release que exige uma ADR aceita e faz o
CI/release falharem em qualquer `fail`.

## Escolha

- `repo verify module=html-auy --strict --release` aceita `not_verified` somente quando
  `tools/check_release_decision.py` valida uma ADR `*liberacao-<versão>*.md` com `Status: aceito`,
  `Versão`, `Dono`, `Validade` e `## Riscos residuais`.
- CI e release usam `--strict --release`; o relatório continua expondo os gates em `not_verified` e
  os avisos, sem convertê-los em `pass`.
- A evidência permanece no estado honesto em [`../evidence/README.md`](../evidence/README.md).

## Consequência

A versão `0.2.3` pode ser publicada com as duas pendências visíveis. O dono assume o risco
residual; qualquer afirmação de conformidade WCAG, uso por leitor de tela ou razão de tokens por
decisão correta continua proibida até existir medição real.

## Riscos residuais

- Sem amostragem real com leitor de tela; o anúncio de erro de campo não foi validado com pessoas.
- Sem `output_tokens` do provedor; não há razão publicável de tokens por decisão correta.
- A decisão vale só para `0.2.3` até `2026-12-31` ou o próximo release.

## Não provado

Não há observação real de leitor de tela, participante nomeado, consentimento ou medição de agente
com julgamento externo. O release não certifica acessibilidade universal, segurança de conteúdo
arbitrário nem desempenho sob carga.

## Gatilho de reavaliação

Antes de `0.2.4`, em `2026-12-31`, ao obter amostragem real ou ao mudar o catálogo MAIA de gates.
