# 28 — Base CSS: testes, release e sementes

Continuação de [`28-base-css.md`](28-base-css.md) (§1–§12 no documento principal): §13–§20 abaixo, na ordem original.

## 13. Testes e CI

Pirâmide (mesma forma do `12`):

```
gate de browser (sniff)                  ← contrato de integração, fora do repo
audit document (folha × documento)       ← coerência
golden byte-exact (insta)                ← o artefato
property / fuzz (scanner, order)         ← invariantes
trybuild + const assert                  ← a promessa de compilação
```

Matriz mínima:

| Alvo | O que cobre |
|---|---|
| `trybuild` | par de cor abaixo de AA, token inexistente, propriedade fora da spec, seletor composto, `!important`, variante de classe sem regra, `TextPair::large` com escala pequena |
| `const` assert | `TextPair` válidos e inválidos em posição de constante (falha tem de ser de compilação, não de teste) |
| unidade | `luminance`/`meets` contra referência `f64` (cinzas exaustivos + amostras RGB) |
| paridade | `oklch_vectors.json` Python ↔ Rust, 4096 vetores, igualdade exata de `u8` |
| `proptest` | determinismo da emissão; ida e volta de `Len`/`Pct`/`Fr`; ordem de token irrelevante |
| golden | 3 fixtures; macro == builder; `a11y` completo presente em toda folha |
| fuzz | scanner de `audit::file`: nunca `panic`, sempre erro com span |
| spec | `gen --check`, `validate_css_spec.py`, contagens, proibições com teste |

Gates de CI, cópia do `22`:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --locked
cargo test -p css-auy --features audit --locked
cargo test -p css-auy --features document --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
python3 tools/gen_css_spec.py --check
python3 tools/validate_css_spec.py
python3 tools/check_links.py
python3 -m unittest discover -s tools/tests
cargo +1.92 test --workspace --lib --locked
cargo deny check && cargo audit && cargo machete
cargo package -p css-auy-macros-core --locked
```

Mais Miri no `const`/emissor e o job de fuzz. Lints do workspace iguais aos do `html-auy`
(`unsafe_code = "forbid"`, `unwrap_used`, `panic`, `indexing_slicing`, `arithmetic_side_effects`,
`as_conversions`…), com **uma** exceção documentada: o módulo gerado de LUT/contraste carrega
`#[expect]` com motivo para `arithmetic_side_effects`/`indexing_slicing`/`as_conversions`, porque a
aritmética é a razão de ele existir; o resto do crate continua sob as mesmas restrições.

## 14. Marcos

| Marco | Entrega | Semanas | Critério numérico | Se falhar |
|---|---|---|---|---|
| **M0** fundação | spec v1, gerador, LUT, `const fn`, lints e CI | 1 | `gen --check` verde; contraste bate com a referência `f64` em 65 536 cinzas; um consumidor `no_std` de teste compila | reduzir a spec a 20 propriedades antes de escrever API |
| **M1** tokens + emissor | `Color`, `Len`, `TextPair`, `StyleSheet`, emissor canônico | 2 | 3 fixtures byte-exact; zero float no crate público; paleta do portal expressa 100% das cores | publicar só tokens+contraste+emissor (é o núcleo de valor) |
| **M2** a11y + audit de folha | baseline `a11y`, `StyleSheet::audit`, `audit::file` | 1–2 | `examples/portal.css` (365 linhas à mão) gera ≤ 3 achados, todos corrigíveis; cada item de §10 tem teste de byte | manter só a baseline e adiar `audit::file` |
| **M3** macro | `css!`, `palette!`, exaustividade, trybuild | 2–3 | portal reescrito com a macro, zero CSS à mão; toda mensagem normativa em `trybuild` lida por alguém que não o autor; macro == builder em bytes | macro vira backlog; o builder já entrega a garantia |
| **M4** integração | `document`, `ClassToken`, contrato com `sniff` | 1–2 | `audit::document` acha ≥ 3 defeitos reais no portal; doc de integração escrito; nenhum check duplicado com o `sniff` | integração fica fora do 0.1.0 |

Total: **7–10 semanas** de uma pessoa com agentes, como no `16`. O plano B de cada marco é a entrega
parcial que ainda vale a pena — nenhum marco bloqueia o anterior.

## 15. Riscos

| Risco | Sintoma | Mitigação |
|---|---|---|
| explosão do vocabulário | cada página pede 5 propriedades novas | orçamento: +1 propriedade por PR, com spec, doc, teste e justificativa WCAG/determinismo; sem "escape hatch" |
| promessa falsa de acessibilidade | marketing diz "contraste garantido" | §3 é normativo; o README diz o que a baseline **não** cobre; `sniff` continua obrigatório |
| vazamento de determinismo | consumidor concatena CSS legado | `audit::file` no CI do consumidor; CSP `style-src 'self'`; doc de integração |
| atrito com as restriction lints | gerado não passa no clippy | `#[expect]` documentado só no módulo gerado; teste que garante que o resto não tem exceção |
| `@layer` indisponível | browser antigo | requisito de plataforma explícito (evergreen); o crate recusa degradar, não emite fallback |
| deriva da spec CSS | propriedade muda de semântica | spec versionada, sem auto-update; mudança é PR + release |
| ergonomia da macro | classe declarada duas vezes | chave = variante do enum; exaustividade por `match`; teste de que não há string de classe na macro |

## 16. Estabilidade e release

- Versão inicial `0.1.0`; três crates publicados em ordem de dependência; licença dual
  `MIT OR Apache-2.0`.
- **Contrato**: ordem de camadas, conjunto de propriedades, forma canônica dos bytes e semântica de
  `TextPair` são contrato. Mudança de forma canônica é **minor** com nota de changelog (muda `ETag`);
  remoção de propriedade ou de tipo é **major**; adição de propriedade é **minor**.
- MSRV 1.92, edition 2024, pin 1.99 — os mesmos quatro lugares do `22` §2.
- Sem `build.rs`, sem `unsafe`, sem dependência no caminho normal.

## 17. Integração: três gates, sem sobreposição

| Gate | Ferramenta | O que fecha | Não fecha |
|---|---|---|---|
| construção | `css!` + tipos | vocabulário, valor, par de cor, camada | layout, pintura |
| montagem | `audit::document` | folha × documento, semântica de lista/tabela, alvo declarado | o que o browser compõe |
| pintura | `sniff` | contraste composto, oclusão, foco, reflow, animação | declaração inválida |

Regra de ouro, idêntica ao `23` §4: **nenhum gate substitui o outro**. O crate novo entra no lugar do
`app.css` à mão; o `sniff` continua exatamente onde está.

Integração opcional, unidirecional:

```toml
css-auy = { version = "0.1", features = ["document"] }   # traz html-auy com audit
```

```rust
// Com a feature ligada, qualquer enum que já implemente o trait do html-auy serve
// sem adaptador: a forma é a mesma (`fn as_str(self) -> &'static str`).
impl<T: html_auy::ClassToken> css_auy::ClassToken for T { /* blanket impl */ }
```

Sem a feature, o crate tem o próprio trait de mesma forma; nenhum dos dois repositórios depende do
outro por padrão.

## 18. Orçamento de código

| Peça | LOC |
|---|---|
| `css-auy` (tipos, tokens, emissor, baseline, `StyleSheet::audit`) | ~1 500 |
| `css-auy-macros-core` (tabela gerada + parser + codegen) | ~1 800 |
| `css-auy-macros` (`css!`, `palette!`, conversão de cor) | ~700 |
| `audit::file` + `audit::document` | ~900 |
| `tools/` (gerador, validador, corpus) | ~700 (Python) |
| testes (golden, trybuild, property, paridade) | ~900 |

Total ~5 800 LOC Rust + ~700 Python — **menor** que o `html-auy`, porque o modelo de valores do CSS é
menor que o modelo de elementos do HTML.

## 19. Perguntas abertas (com default proposto)

| Pergunta | Default proposto |
|---|---|
| A macro aceita literal de CSS (`"1.5rem"`)? | não — só expressão tipada; literal reabre o parser de valores |
| `@media` no MVP? | sim, conjunto fechado: `prefers-*`, `forced-colors`, `print` e largura por `Breakpoint` em `em` |
| `@supports`? | não no MVP; sem uso sem degradação progressiva, e degradação não é o modelo |
| `@container`, `:has`, nesting? | não no MVP; `:has` torna a cascata incalculável até para o auditor |
| `position`/`z-index` como escape hatch? | não; se um dia, vira API com tokens de camada e `audit` de stacking, nunca string livre |
| Folha como `const` ou builder? | ambos; a macro emite `&'static str` via `concat!`, o builder usa `alloc` |
| Binário `cssfmt`? | não; mesma decisão do `16` sobre `cq fmt` — a saída é canônica por construção |
| Onde mora o sha256 para `Integrity`? | no consumidor; o crate não ganha dependência de hash |

## 20. Sementes para o novo repositório

Ao nascer, o repositório herda deste documento:

1. `README.md` com a tese, os três pilares e **a tabela de não-objetivos** de §2.
2. `docs/design/00-principios.md` = §1–§3; `01-arquitetura.md` = §4; `02-limites.md` = §5.2;
   `03-api.md` = §7–§9; `04-determinismo.md` = §12; `05-acessibilidade.md` = §10–§11;
   `06-testes.md` = §13; `07-roadmap.md` = §14.
3. `SKILL.md` e `llms.txt` em inglês, com o exemplo do §7 e a fronteira do §3 — as duas coisas que um
   agente precisa saber antes de escrever a primeira regra.
4. `AGENTS.md` com o mesmo esqueleto do `html-auy`: regras duras, fonte de verdade (`spec/css.toml`),
   validação obrigatória.
