# ADR 0020 — Legado inline explícito, com política e aviso

- Status: aceito
- Data: 2026-12-16

## Contexto

Muitos ambientes reais ainda entregam `<style>`, `<script>` e `style="…"` inline. A regra estrita
atual (`html!` recusa `script`/`style`; `style=` não existe) está correta como padrão, mas empurra o
consumidor para manipulação de string fora do crate, sem tipo, sem hash CSP e sem registro do que
precisa melhorar.

## Decisão

`html_auy::legacy` é uma camada opt-in, separada do vocabulário do `html!`:

- `InlineScript`, `InlineStyle` e `StyleAttribute` exigem uma `LegacyPolicy` com dono, motivo e
  remediação; política vazia é erro estruturado.
- A autorização é `LegacyMode::Hash(CspHash)` ou `LegacyMode::Nonce`; o hash é validado na forma
  (`sha256-`/`sha384-` + base64), não calculado aqui.
- Cada render produz um `LegacyWarning` num `LegacyReport`; o relatório expõe as fontes CSP.
- O conteúdo continua sendo dado: `</script`/`</style` são recusados e `StyleAttribute` escapa o
  valor de atributo.
- O `html!` não aceita inline executável; a exceção é nomeada no adaptador de shell, não aberta no
  vocabulário.

## Consequências

O consumidor legado passa a ter um caminho tipado, auditável e com CSP derivada, sem reabrir HTML
arbitrário. O custo é uma política obrigatória por uso e um relatório que precisa ser tratado pelo
composition root. `script`/`style` inline continuam fora do template estrito.

## Alternativas

- Permitir `style=`/`script` no `html!` (rejeitado: reabre o bypass de escape e perde o padrão seguro).
- Manter a proibição total (rejeitado: não atende ao ambiente legado e empurra a solução insegura
  para fora do crate).
- Sanitizar CSS/JS em runtime (rejeitado: sanitizador não é autoridade de efeito e muda o conteúdo).

## Gatilho

Mudança de contrato, superfície, gate ou fronteira registrada nesta decisão.

## Pedido

Eliminar a divergência descrita em Contexto sem reabrir o contrato público.

## População afetada

Consumidores da API pública, mantenedores do módulo e gates de CI; populações de usuários são alcançadas apenas pelos artefatos gerados.

## Oráculo

`derived`: os testes e gates do repositório que acompanham a decisão.

## Contraexemplo

A situação de Contexto sem esta decisão: o comportamento antigo deve falhar no teste ou gate citado na decisão.

## Alternativa real

Manter o comportamento anterior e registrar a divergência no design (rejeitada por deixar duas verdades).

## Escolha

A decisão registrada nas seções Decisão/Escolha/Formato deste arquivo.

## Consequência

As consequências descritas neste arquivo; `./repo verify module=html-auy --strict` fiscaliza o contrato.

## Não provado

Uso real por população, contraste, foco, layout e navegador real não são provados por este ADR nem por testes unitários.

## Gatilho de reavaliação

2027-06-30 ou quando um teste/gate que sustenta a decisão mudar.
