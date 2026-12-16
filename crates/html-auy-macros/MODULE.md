---
id: html-auy-macros
token: html-auy-macros
name: HTML AUY — proc-macros
owner: st-all-one
context:
  token: html-auy-macros.html-auy-macros
summary: Superfície de compilação de html! e #[derive(Msg)]; converte TokenStream em chamadas ao contrato público sem conter regras de domínio.
roles:
  contract:
    - crates/html-auy-macros/src/lib.rs
  world:
    - crates/html-auy-macros/src
  proof:
    - crates/html-auy-macros/tests
public:
  contracts:
    - html_auy_macros::html
    - html_auy_macros::Msg
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p html-auy --test ui
  verify: repo verify module=html-auy --strict
  context: repo ctx module=html-auy --brief
read_first:
  - MODULE.md
  - ../../MODULE.md
  - src/lib.rs
  - ../html-auy-macros-core/MODULE.md
  - ../../docs/usage/03-macro-html.md
invariants:
  - id: macro.delgates_to_core
    rule: "html! e Msg delegam o TokenStream a html_auy_macros_core::expand e expand_msg_derive; nenhuma regra de parser, validação ou codegen vive nesta crate."
    test: cargo test -p html-auy --test ui
  - id: macro.no_types
    rule: "A crate não exporta tipos de produto nem depende de html-auy; evita ciclo e impede que o consumidor a use como API."
    test: repo verify module=html-auy --strict
  - id: macro.compile_error_only
    rule: "Erro de entrada vira compile_error! com span; proc_macro::Diagnostic é instável e não é usado."
    test: tests/ui/aria_label_literal.rs, tests/ui/form_in_macro.rs
  - id: macro.no_std_surface
    rule: "Nenhuma API desta crate executa I/O, lê ambiente ou escolhe locale; a expansão é determinística para os mesmos tokens."
    test: repo verify module=html-auy --strict
---

# HTML AUY — manifesto da crate de proc-macros

Esta crate é a fatia de compilação de `html-auy`. `owner: st-all-one` é **dono declarado pelo
repositório**, derivado da URL `https://github.com/st-all-one/html-auy`; não é autorrelato de
autoria nem autoridade sobre efeitos. O dono do produto e o comando de prova única estão no
[`MODULE.md`](../../MODULE.md) da raiz.

## Contrato

`html` e a derive `Msg` são as duas proc-macros públicas. Ambas convertem `proc_macro::TokenStream`
em `proc_macro2::TokenStream`, chamam o núcleo e devolvem o resultado. O consumidor depende de
`html-auy`, que reexporta as duas; dependência direta desta crate não é o caminho de uso. A tabela
de elementos é derivada pelo núcleo e gerada a partir de `../../spec/elements.toml`.

## Como mudar

- **Nova sintaxe do macro:** mude a gramática em
  [`../html-auy-macros-core/MODULE.md`](../html-auy-macros-core/MODULE.md), não aqui; acrescente
  caso em `html-auy/tests/ui/` quando a mudança altera o que compila.
- **Nova macro pública:** acrescente a função neste `src/lib.rs`, reexporte em
  `crates/html-auy/src/lib.rs`, registre em `public.contracts` e escreva ADR — a superfície muda.
- **Mensagem de erro:** quando a origem estiver no parser ou na validação, mude o diagnóstico no
  núcleo; aqui só se ajusta a passagem do `TokenStream`.
- **Verificação local:** `cargo test -p html-auy --test ui` e, para o produto completo,
  `./repo verify module=html-auy --strict`.

## Não fazer

- Não implementar parser, validação, tabela ou codegen nesta crate: o núcleo é a única fonte.
- Não depender de `html-auy` nem exportar `Markup`, `Page`, `Field` ou outro tipo de produto.
- Não usar `syn`, I/O, relógio, aleatoriedade, leitura de ambiente ou `unsafe`.
- Não transformar `compile_error!` em aviso: a proc-macro estável não emite `Diagnostic`, e aviso
  sem consequência não bloqueia.
- Não criar macro de escape hatch (`raw!`, `safe!`) nem porta que aceite HTML livre.
- Não prometer uso real por populações a partir de teste de compilação; `trybuild` prova forma.
