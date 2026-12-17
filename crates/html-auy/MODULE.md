---
id: html-auy
token: html-auy-api
name: HTML AUY — API pública
owner: st-all-one
context:
  token: html-auy.html-auy-api
summary: Valores tipados, Markup, shell, componentes, semântica e auditoria opcional; converte dados decididos em bytes determinísticos.
roles:
  contract:
    - crates/html-auy/src/lib.rs
  use_case:
    - crates/html-auy/src
  proof:
    - crates/html-auy/tests
public:
  contracts:
    - html_auy::Markup
    - html_auy::Render
    - html_auy::html
    - html_auy::Msg
    - html_auy::Text
    - html_auy::Page
    - html_auy::View
    - html_auy::ShellData
    - html_auy::Form
    - html_auy::Field
    - html_auy::escape
    - html_auy::SemanticNode
    - html_auy::SemanticNature
    - html_auy::SemanticStatus
    - html_auy::ProjectionKind
    - html_auy::SemanticError
    - html_auy::audit::check
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p html-auy
  verify: repo verify module=html-auy --strict
  context: repo ctx module=html-auy --brief
read_first:
  - MODULE.md
  - ../../MODULE.md
  - src/lib.rs
  - src/escape.rs
  - src/semantic.rs
  - ../../spec/elements.toml
invariants:
  - id: markup.no_raw_string
    rule: "Markup não tem construtor público a partir de String, &str ou Display; Raw, PreEscaped e |safe não existem."
    test: tests/ui/markup_from_string.rs, tests/ui/markup_from_str.rs, tests/ui/markup_display.rs
  - id: escape.single_context
    rule: "crate::escape é o único lugar que decide entidades; o contexto está no tipo escolhido na construção."
    test: tests/escape_props.rs, tests/value_props.rs
  - id: sinks.sealed
    rule: "Render e AttrValue têm supertrait sealed::Sealed; implementação fora do crate não é superfície pública."
    test: src/lib.rs (`mod sealed` privado; `Render: Sealed` e `AttrValue: Sealed`), repo verify module=html-auy --strict
  - id: semantic.selado
    rule: "SemanticNode::try_new valida id, name, nature, value, lang e alternativa de mídia antes da primeira projeção; value é dado, nunca autoridade."
    test: tests/semantic.rs
  - id: semantic.exaustivo
    rule: "ProjectionKind::ALL tem oito variantes e o match em project é exaustivo; kind desconhecido falha semantic.exhaustive."
    test: tests/semantic.rs
  - id: trust.boundary
    rule: "O crate não faz I/O, não lê ambiente, não escolhe locale, não usa relógio, random ou HashMap; prompt e descritor são dados."
    test: tests/determinism.rs, repo verify module=html-auy --strict
  - id: field.error_announced
    rule: "Erro de campo é região viva role=alert no mesmo nó semântico do aria-describedby."
    test: tests/snapshots/field__field_text_error.snap
  - id: field.semantic_redacted
    rule: "O nó semântico do campo tem a mesma identidade do markup e nunca leva o valor cru; erro do campo vira status error."
    test: tests/semantic.rs
  - id: track.srclang
    rule: "Track::subtitles exige Lang; o construtor sem srclang é interno ao crate."
    test: tests/media.rs::track_subtitles_carries_srclang
  - id: preview.golden
    rule: "Os quatro HTML do preview são derivados do exemplo e comparados por bytes com sidecar de oito chaves."
    test: python3 tools/check_preview.py --check
  - id: audit.ativo_sob_feature
    rule: "audit::check roda sobre o documento final somente com a feature audit; sem ela o crate não tem dependência normal."
    test: tests/audit.rs
---

# HTML AUY — manifesto da crate pública

Esta crate é a fatia de produto de `html-auy`. `owner: st-all-one` é **dono declarado pelo
repositório**, derivado da URL `https://github.com/st-all-one/html-auy`; não afirma autoria de cada
linha nem transfere autoridade para o código. O dono do produto, o token de despacho e o comando de
prova única estão no [`MODULE.md`](../../MODULE.md) da raiz. Não existe módulo de produto
separado por crate.

## Contrato

`Markup` é HTML já renderizado, sem bypass público. `Render` e `AttrValue` são selados; os valores
em `value/` carregam o escape na construção. `html!` e `Msg` vêm de `html-auy-macros` e são
reexportados aqui; consumidor algum deve depender das crates de macro diretamente. `Page` é a única
porta do documento; `Form::open` é a única porta de `<form>`; `Field` deriva `id`, `label` e
`aria-*`; `audit::check` é o passe opcional de documento inteiro.

`SemanticNode` é a unidade de significado: `id`, `name`, `nature`, `value` e `lang` obrigatórios,
`status` e `alternative` no mesmo nó. As oito projeções são derivadas por `SemanticNode::project`;
`semantic` é a base. O contrato é explicado em
[`../../docs/design/29-semantica-e-gates.md`](../../docs/design/29-semantica-e-gates.md) e as
decisões em [`../../docs/adr/README.md`](../../docs/adr/README.md).

## Como mudar

- **Novo valor tipado:** coloque o tipo em `src/value/`, reexporte em `src/lib.rs`, escreva o escape
  em `src/escape.rs` e cubra com teste de propriedade ou snapshot.
- **Novo elemento, atributo ou invariante:** edite `../../spec/elements.toml`, rode
  `python3 ../../tools/gen_spec.py`, ajuste macro/audit se o escopo pedir e rode
  `python3 ../../tools/validate_spec.py`.
- **Novo componente de produto:** use `Field`, `Form`, `Page`, `View`, `RegionUpdate` ou primitivos
  de mídia; não escreva `aria-*`, `id` ou `data-*` à mão.
- **Novo nó semântico ou projeção:** mude `src/semantic.rs` com construtor, enum e projetor no
  mesmo diff; acrescente o `code` ao erro estruturado e registre a decisão quando a fronteira de
  uso mudar.
- **Novo gate:** escreva sinal observável, erro acionável, população beneficiada, teste de remoção
  e medição antes de entrar em `repo verify`.
- **Preview:** regenere com `python3 ../../tools/check_preview.py --write`; nunca edite os HTML ou
  sidecars à mão.

## Não fazer

- Não reintroduzir `Markup::from(String)`, `Raw`, `PreEscaped`, `|safe`, `Display` para `Markup`,
  nem abrir `Render`/`AttrValue` para implementação externa.
- Não emitir `html`, `head`, `body`, `title`, `meta`, `link`, `script`, `noscript` ou `main` dentro
  de `html!`; `Page` é a única porta.
- Não usar `<form>` em `html!`; `Form::open` é a única porta e o CSRF vive no tipo do método.
- Não usar `&str`/`String` em atributo tipado, nem criar `on*`, `<style>` inline, `srcdoc`,
  atributo arbitrário, nome dinâmico ou `accesskey`.
- Não adicionar I/O, relógio, aleatoriedade, leitura de ambiente, `unsafe`, `HashMap` ou
  dependência normal ao crate público.
- Não escrever `id`, `aria-describedby`, `aria-current`, `srclang` ou estado de erro à mão onde um
  tipo do crate já os deriva.
- Não criar modo acessível paralelo, campo `a11y.*`, projeção `a11y`, campo `security.*` nem
  projeção `security`: semântica e confiança nascem no contrato e no gerador.
- Não prometer contraste, alvo de toque, leitor de tela, conformidade ou uso real por populações
  com base em gate interno ou golden.
- Não editar `src/spec/table.rs`, `llms.txt`, `llms-full.txt` ou o HTML/sidecar do preview à mão:
  são derivados.
