# ADR 0033 — Liberação 0.3.0 com evidência pendente

- Status: aceito
- Data: 2026-12-22
- Versão: 0.3.0
- Dono: st-all-one
- Validade: 2026-12-31 ou até o próximo release, o que vier primeiro

## Gatilho

A versão `0.3.0` publica as mudanças da ADR 0032 (`UploadMethod`, `MediaSource`, `Accept::ALL`,
políticas de origem e spec `2.2.0`) e é consumida pelo `template-auy 0.3.0`. Os gates
`evidence.semantic` (amostragem com leitor de tela não realizada) e `agent.measure` (sem medições
versionadas com `output_tokens` do provedor) continuam em `not_verified`; o modo `--strict --release`
permanece bloqueado por `fail > 0` e exige esta ADR.

## Pedido

Manter a política honesta de evidência durante a publicação da `0.3.0`, sem promover nenhum
registro a `pass` e sem alterar o bloqueio de `--strict` isolado.

## População afetada

Consumidores de `html-auy 0.3.0` e do `template-auy 0.3.0`, mantenedores do CI/release e pessoas
que usam leitor de tela em formulários com erro. Nenhuma pessoa foi recrutada para amostragem nesta
liberação.

## Oráculo

`requester/st-all-one`. O comando de prova é `python3 tools/check_release_decision.py --json` e
`./repo verify module=html-auy --strict --release`; `--strict` sozinho continua retornando não zero
quando há `not_verified`.

## Contraexemplo

O release passa com `fail > 0`, ou com `not_verified` sem ADR de liberação aceita para a versão do
workspace, ou com `evidence.semantic`/`agent.measure` promovidos a `pass` sem amostragem/medição
real.

## Alternativa real

1. Bloquear a `0.3.0` até recrutar pessoa com leitor de tela e registrar medições com
   `output_tokens`: correta, mas impede o `template-auy 0.3.0`, que depende de `UploadMethod` e
   `MediaSource` para documentar o fluxo de upload.
2. Marcar os dois registros como `pass`: rejeitada; fabrica evidência de acessibilidade e de custo.
3. Rodar o workflow sem `--strict --release`: rejeitada; esconde falhas junto com pendências.

A escolha mantém `--strict` intacto e aceita apenas as pendências declaradas nesta ADR.

## Escolha

- `./repo verify module=html-auy --strict --release` aceita `not_verified` somente quando
  `tools/check_release_decision.py` valida esta ADR com `Status: aceito`, `Versão`, `Dono`,
  `Validade` e `## Riscos residuais`.
- CI e release usam `--strict --release`; o relatório continua expondo os gates em `not_verified`.
- A evidência permanece no estado honesto em [`../evidence/README.md`](../evidence/README.md).

## Consequência

A versão `0.3.0` pode ser publicada com as duas pendências visíveis; o `template-auy 0.3.0` pode
consumir `UploadMethod` e `MediaSource` sem concatenar HTML no consumidor. O dono assume o risco
residual; qualquer afirmação de conformidade WCAG, uso por leitor de tela ou razão de tokens por
decisão correta continua proibida até existir medição real.

## Riscos residuais

- Sem amostragem real com leitor de tela; o anúncio de erro de campo e o upload de arquivo não
  foram validados com pessoas.
- Sem `output_tokens` do provedor; não há razão publicável de tokens por decisão correta.
- A decisão vale só para `0.3.0` até `2026-12-31` ou o próximo release.

## Não provado

Não há observação real de leitor de tela, participante nomeado, consentimento ou medição de agente
com julgamento externo. O release não certifica acessibilidade universal, segurança de conteúdo
arbitrário nem desempenho sob carga.

## Gatilho de reavaliação

Antes de `0.3.1`, em `2026-12-31`, ao obter amostragem real ou ao mudar o catálogo MAIA de gates.
