# ADR 0005 — Selar os sinks de escape

- Status: aceito
- Data: 2026-12-11

## Contexto

O escape por contexto já era o único lugar que decidia entidades: `escape::text`,
`escape::attr` e `escape::json_script`. Mas `Render` e `AttrValue` eram traits públicos
implementáveis por qualquer consumidor. Como `Render::render_to` escreve diretamente num `String`
comum, uma implementação externa poderia produzir HTML cru e passar por `Markup::from_render`;
isso reintroduziria, pela porta de extensão, o bypass que os tipos proibiam.

## Decisão

1. `Render` e `AttrValue` têm supertrait `sealed::Sealed`, em módulo privado. O consumidor pode
   usar os traits, mas não pode implementá-los fora do crate. A tentativa falha em compilação com
   diagnóstico apontando o supertrait privado.
2. `Markup` continua sem construtor público a partir de `String`, `&str` ou `Display`. Não existem
   `Raw`, `PreEscaped`, `|safe` nem constructo equivalente. Os produtores são o macro `html!` e
   `Markup::from_render` sobre valores do crate.
3. Todo texto de fora entra por tipo que carrega o contexto (`Text`, `AttrVal`, `Href`, `Src`,
   `SrcSet`, `Alt`, `JsonLd`, `Timestamp` e os demais em `value/`). `crate::escape` é o único
   módulo que mapeia caracteres para entidades; os valores escolhem a função na construção.
4. `style=` permanece como escape hatch auditado; `on*`, `<style>` inline, `srcdoc`, atributo
   arbitrário, nome dinâmico e `accesskey` não entram no vocabulário. `data-*` é contrato do
   consumidor com `spec/data.toml` e `tools/data_check.py`, não porta de HTML cru.

## Consequências

- A garantia de escape deixa de depender de disciplina: sink cru não é apenas desaconselhado, é
  inexpressível fora do crate.
- A API de extensão perde uma liberdade. Componentes do consumidor compõem primitivos e `Markup`;
   quem precisa de um elemento novo entra com decisão e spec, não com `impl Render`.
- Verificação: `tests/ui/markup_from_string.rs`, `tests/ui/markup_from_str.rs`,
  `tests/ui/markup_display.rs`, `tests/escape_props.rs` e `tools/data_check.py`. Um `trybuild`
  de implementação externa de `Render` deve falhar; se passar, o selo não existe.
- `audit` (feature opcional) continua sendo passe sobre o documento final; ele não substitui o
  selo dos sinks e não é janela para confiar em HTML arbitrário.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Manter `Render` aberto e confiar em revisão de `impl` | a garantia viraria convenção e o bypass estaria a um `impl` de distância |
| `Raw` com nome explícito e documento de alerta | normaliza o escape hatch; a tese D2 o recusa desde o início |
| Escapar na inserção, no `Markup` | o contexto já foi perdido nesse ponto; um mesmo valor precisa de escapes diferentes em texto e atributo |
| `unsafe` para marcar bytes confiáveis | o crate proíbe `unsafe` e a marcação não impediria conteúdo hostil |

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
