# ADR 0021 — Listas dinâmicas com `List`

- Status: aceito
- Data: 2026-12-16

## Contexto

`html!` valida o modelo de conteúdo em compilação, mas não tem `@for`. Uma lista cujo número de
itens só existe em execução não pode ser escrita no macro sem abrir um sink de strings ou
interpolar markup solto dentro de `ul`/`ol` — o macro recusa a interpolação como texto solto.
O importador de legado precisa justamente disso: converter N nós `<li>` em uma lista tipada.

## Decisão

`html_auy::List` é um builder de lista fechado:

- `List::unordered()` e `List::ordered()` escolhem a tag; o crate é dono de `<ul>`, `<ol>` e
  `<li>`.
- `id`, `class` e `title` são valores tipados; classe vazia não emite atributo.
- `item(impl Into<Markup>)` recebe o **conteúdo** de um `<li>` já renderizado.
- `List` é selado e implementa `Render`; a saída é `Markup`, nunca `String`.

## Consequências

O importador e qualquer view dinâmica ganham listas sem reabrir o sink de escape. O custo é um
tipo público novo e a regra de que atributos por item não são representados; quem precisa deles
compõe o item com `html!` antes de entrar na lista. O conteúdo do item é `Markup` confiável, então
o chamador continua responsável por não aninhar um `<li>` inteiro dentro de outro.

## Alternativas

- Usar `view!` e `@for` (rejeitado no núcleo: inverteria a dependência `html-auy → template-auy`).
- Interpolar a lista inteira em `html!` (rejeitado: o macro trata a interpolação como texto solto).
- Abrir um construtor de elementos genérico (rejeitado: segundo vocabulário e perda da validação).
- Não suportar listas no importador (rejeitado: descartaria estrutura comum sem necessidade).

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
