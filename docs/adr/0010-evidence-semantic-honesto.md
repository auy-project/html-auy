# ADR 0010 — `evidence.semantic` honesto

- Status: aceito
- Data: 2026-12-11

## Contexto

Um gate pode provar que `SemanticNode` existe, que `nature` e `status` estão no enum fechado e que
toda projeção deriva da mesma base. Ele não prova que uma pessoa usando NVDA, VoiceOver, TalkBack,
saída Braille, teclado alternativo ou ampliador consegue ler, operar e recuperar o fluxo. Escrever
o contrário transformaria forma em selo e apagaria a diferença entre medição automatizada e
amostragem com pessoas. Ao mesmo tempo, um achado de uso real que fica só em relatório é perdido
antes do próximo diff.

## Decisão

1. `evidence.semantic` é gate condicional de superfície de produto. Quando há mudança de fronteira
   de uso — meio de operação, idioma, ordem de foco, estado de erro ou recuperação, contrato
   semântico — o diff precisa ligar um registro de evidência com `task`, `participants`,
   `assistive_tech`, `divergence`, `decision`, `diff_path` e `status`.
2. `status` é `pending` ou `observed`. `pending` significa pendência honesta, não verde: o gate
   pode ficar `manual/skip` com aviso quando não há amostragem real. `observed` exige artefato
   citado no diff; nenhuma afirmação de participação é inventada para fechar o gate.
3. `python3 tools/semantic_evidence.py validate` checa o registro e emite erro estruturado com
   `code`, `reproduce` e `hint`. O achado volta ao `SemanticNode`, a `operations`, ao gerador e ao
   golden; relatório separado não é tratado como pronto.
4. Não existe afirmação de uso real por populações neste repositório. Tecnologia assistiva
   continua necessária, e a amostragem com pessoas diversas e interseccionais permanece fora do
   que um gate pode provar.
5. `semantic.contract` e `semantic.exhaustive` fiscalizam a forma; `evidence.semantic` fiscaliza
   apenas o retorno do achado ao contrato. Nenhum dos três substitui teste manual, e nenhum vira
   checklist de acessibilidade anexado ao fim do trabalho.

## Consequências

- O relatório de verificação pode dizer explicitamente o que foi medido e o que continua pendente
  de pessoa; `manual/skip` é preferível a verde falsificado.
- Custo: mudanças de fronteira agora exigem evidência ligada ao diff. A evidência não é taxa fixa:
  o gate entra quando há superfície de produto e sai quando a superfície desaparece ou o teste de
  remoção mostra que nada muda.
- Verificação: `python3 tools/semantic_evidence.py validate` com registro pendente, observado e
  inválido; `repo verify module=html-auy --strict` com o gate condicional; ADR ligada ao diff
  quando a fronteira muda.
- Nenhuma afirmação de conformidade WCAG, eMAG ou uso por todas as populações decorre deste gate.
  Contraste é arbitrado por medição; uso real é verificado por pessoas.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Marcar gate verde ao gerar `SemanticNode` | prova forma, não uso; transformaria silêncio em conformidade |
| Inventar participantes e tecnologia assistiva para fechar o registro | falsificação de evidência e perda de confiança no instrumento |
| Manter amostragem em relatório separado do diff | o achado não altera contrato nem gerador e se perde na próxima mudança |
| Tornar `evidence.semantic` obrigatório para todo commit | cerimônia sem gatilho; o teste de remoção não mostraria custo evitado |
| Checklist de `aria-*` como substituto | quantifica atributos, não operação percebida ou executada por outro meio |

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
