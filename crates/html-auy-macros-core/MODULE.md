---
id: html-auy-macros-core
token: html-auy-macros-core
name: HTML AUY — núcleo do macro
owner: st-all-one
context:
  token: html-auy-macros-core.html-auy-macros-core
summary: Parser, AST, validação, diagnóstico e codegen de html! e Msg; biblioteca comum, testável e fuzzável sem proc-macro.
roles:
  use_case:
    - crates/html-auy-macros-core/src
  proof:
    - crates/html-auy-macros-core/tests
public:
  contracts:
    - html_auy_macros_core::expand
    - html_auy_macros_core::expand_msg_derive
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p html-auy-macros-core --lib
  verify: repo verify module=html-auy --strict
  context: repo ctx module=html-auy --brief
read_first:
  - MODULE.md
  - ../../MODULE.md
  - src/lib.rs
  - src/parser.rs
  - src/validate.rs
  - ../../spec/elements.toml
invariants:
  - id: core.expand_never_panics
    rule: "expand e expand_msg_derive devolvem compile_error! para tokens inválidos; profundidade excessiva vira erro, não stack overflow."
    test: src/tests.rs::expand_never_panics_on_hostile_tokens, src/tests.rs::deep_nesting_is_an_error_not_a_stack_overflow
  - id: core.one_parser_two_passes
    rule: "parser → AST → validate → codegen; a validação acontece antes da geração para o erro apontar ao token original."
    test: src/tests.rs::valid_forms_parse, src/tests.rs::invalid_forms_report_their_code
  - id: core.table_generated
    rule: "src/table.rs é gerado por tools/gen_spec.py a partir de spec/elements.toml; as duas cópias são idênticas e não são editadas à mão."
    test: python3 tools/gen_spec.py --check, cargo test -p html-auy --test spec_parity
  - id: core.no_syn
    rule: "O núcleo usa proc-macro2 e quote, nunca syn: a entrada é HTML em tokens Rust, não árvore Rust arbitrária."
    test: repo verify module=html-auy --strict
  - id: core.diagnostic_with_span
    rule: "Cada diagnóstico carrega posição e dica acionável; nenhuma falha depende de stderr livre."
    test: src/tests.rs::errors_carry_position_and_hint
  - id: core.fuzz_separate
    rule: "O alvo de fuzz vive em fuzz/ com workspace próprio; libfuzzer-sys e a exceção NCSA não entram no workspace publicado."
    test: cargo fuzz run parser -- -max_total_time=30
---

# HTML AUY — manifesto do núcleo do macro

Esta crate é a fatia de implementação de `html-auy`. `owner: st-all-one` é **dono declarado pelo
repositório**, derivado da URL `https://github.com/st-all-one/html-auy`; não afirma autoria
individual nem autoridade de efeito. O dono do produto e o único sinal de pronto estão no
[`MODULE.md`](../../MODULE.md) da raiz.

## Contrato

`expand(TokenStream)` e `expand_msg_derive(TokenStream)` são as duas funções públicas. O fluxo é
`parser → AST → validate → codegen`: a tabela gerada e a spec normativa decidem o vocabulário, e o
codegen emite chamadas a `::html_auy::__private`. Nenhuma regra aparece duas vezes. A crate é
biblioteca comum para que o fuzz alimente `expand` sem carregar `proc_macro`.

## Como mudar

- **Novo elemento, atributo ou regra de conteúdo:** edite `../../spec/elements.toml`, rode
  `python3 ../../tools/gen_spec.py` e acrescente caso positivo e negativo em `src/tests.rs` e em
  `html-auy/tests/ui/`.
- **Nova regra de diagnóstico:** mude `src/diagnostic.rs` no mesmo diff que a validação; mantenha
  posição e dica, nunca texto livre sem próximo passo.
- **Mudança de codegen:** verifique em `html-auy/tests/golden.rs` que os bytes continuam canônicos
  e iguais aos primitivos.
- **Fuzz:** o alvo `parser` fica em `../../fuzz/fuzz_targets/parser.rs`; se a exceção de licença
  mudar, registre decisão nova — a atual cobre só `libfuzzer-sys` 0.4.13.
- **Verificação:** `cargo test -p html-auy-macros-core --lib`,
  `python3 ../../tools/gen_spec.py --check` e `./repo verify module=html-auy --strict`.

## Não fazer

- Não usar `syn`, `proc_macro`, I/O, relógio, aleatoriedade, leitura de ambiente ou `unsafe`.
- Não editar `src/table.rs` à mão nem criar segunda fonte do vocabulário.
- Não permitir pânico em `expand`: input hostil vira `compile_error!`, e a exceção NCSA do fuzz
  cobre apenas o harness que procura esse pânico.
- Não reconstruir regra no codegen que já foi decidida na validação; o erro precisa apontar ao
  token de origem.
- Não acrescentar API pública nova sem reexport em `html-auy` e ADR ligada ao diff.
- Não prometer uso real por populações a partir de fuzz ou `trybuild`: eles provam ausência de
  pânico e forma de compilação, não uso com tecnologia assistiva.
