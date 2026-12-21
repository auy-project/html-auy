# 28 — Base CSS: plano de um repositório futuro

> **Status: proposta.** Nada neste documento está implementado, e nenhum contrato do `html-auy` muda
> por causa dele. Ele é o *contrato de projeto* de um repositório irmão — e a semente do `README.md` e
> de `docs/design/` desse repositório quando ele nascer.
>
> **Proveniência.** A tese vem de [`06`](06-shell-e-tema.md) §4.1 (contrato do CSS emitido: camadas,
> `@property`, proibições), a fronteira vem de [`23`](23-acessibilidade-e-css.md) §2 (o que é decidível
> em bloco, em página e só com estilo computado), e o rigor de compilação vem de [`22`](22-rigor.md).
> A regra de acessibilidade que **não** se copia é a de §2.2 daquele documento: continua sendo gate de
> browser, sempre.
>
> **Adoção.** Aceitar este plano não muda o crate; se algum dia o consumidor for depender do repositório
> novo, ou se um recurso de integração entrar no `html-auy`, isso vira ADR em [`../adr/`](../adr/README.md).

## 1. Tese e nome

Repositório: **`css-auy`** — três crates, mesma forma do `html-auy`:

```
css-auy-macros-core   spec, parser de declaração, codegen; sem `proc_macro`
        ▲
css-auy-macros        `css!`, `palette!`; superfície mínima
        ▲
css-auy               tokens, folha, emissor canônico, `audit` opcional
```

A tese, em uma frase: **o CSS é um artefato, não um texto**. A folha é construída por tipos que só
conseguem expressar declarações válidas, a saída é canônica byte a byte, e o que não é decidível
estaticamente **não é prometido** — é medido pelo browser.

Três pilares, cada um com um mecanismo, não com uma intenção:

| Pilar | Mecanismo | Garantia |
|---|---|---|
| falha em compilação | vocabulário fechado + valores tipados + `const` assert | declaração inválida, token inexistente e par de cor ilegível não compilam |
| determinismo | ordem explícita, zero `HashMap`, zero `float` no crate público, emissor canônico | mesma entrada → mesmos bytes; `ETag` estável |
| acessibilidade | camada `a11y` emitida pelo crate + pares de cor verificados + `audit` de folha × documento | o que é estrutural está garantido; o que é pintado continua no `sniff` |

O projeto **não depende** do `html-auy` (nem o contrário). A integração é opcional, por feature, e
unidirecional: `css-auy` pode conhecer `html-auy`; `html-auy` nunca conhece `css-auy`.

## 2. Não-objetivos (vinculantes)

1. **Não é framework.** Nenhum componente estilizado, nenhuma classe de aparência, nenhum reset de
   gosto. O crate entrega invariantes; o consumidor entrega design.
2. **Não gera utilitários** (`p-4`, `text-lg`) e não faz árvore de classes a partir de propriedades.
3. **Não parseia CSS arbitrário** no caminho normal. A macro parseia *tokens Rust*, como o `html!`.
4. **Não calcula layout**, não abre browser, não mede contraste composto, não detecta oclusão.
5. **Não faz escopo por hash.** O vocabulário de classes é fechado e do consumidor; colisão com CSS
   de terceiros é resolvida por prefixo literal, não por hash.
6. **Não tem runtime.** Sem `style` inline, sem injeção em `<head>`, sem JS. A saída é um arquivo.
7. **Não aceita `!important`.** Não é disciplina de lint: não existe API que o produza, porque a
   ordem de camadas o torna desnecessário (§10).

## 3. A fronteira de decidibilidade

A mesma tabela de três camadas do `23` §2, agora com o destino de cada uma:

| Camada | Pergunta | Exemplos | Onde fecha |
|---|---|---|---|
| construção | "esta declaração existe, e é a única forma de dizê-la?" | propriedade, unidade, token, camada, seletor, par de cor | compilação |
| montagem | "esta folha, com este documento, é coerente?" | regra morta, classe sem regra, `<ul>` sem lista, `<table>` em `grid`, focável sem indicador | `audit` offline |
| pintura | "como o navegador pintou?" | contraste composto, oclusão, alvo, reflow, foco obscurecido | `sniff`, gate do consumidor |

Regra dura, herdada do `23` §2: **nada da terceira linha vira tipo**. A única exceção é o contraste
de um **par declarado** (§9): ali o par é um valor, não dois, e a conta é exata.

## 4. Arquitetura do repositório

```mermaid
graph LR
  S[spec/css.toml] -->|gen_css_spec.py| A[css-auy-macros-core]
  S -->|gen_css_spec.py| C[css-auy]
  A --> B[css-auy-macros]
  B --> C
  C -.->|feature audit| P[cssparser]
  C -.->|feature document| H[html-auy + audit]
```

| Pacote | Responsabilidade | Dependências |
|---|---|---|
| `css-auy-macros-core` | tabela de propriedades/valores gerada, `const fn` de contraste, emissor canônico de declaração | `proc-macro2`, `quote` |
| `css-auy-macros` | `css!` e `palette!`; conversão OKLCH→sRGB em tempo de expansão | `css-auy-macros-core` |
| `css-auy` | `StyleSheet`, `Layer`, tokens, `Color`, `TextPair`, `audit` | `core`/`alloc`; `audit` → `cssparser`; `document` → `html-auy` |

Árvore:

```
css-auy/
  Cargo.toml            # [workspace] 3 membros, lints de 22 §3
  rust-toolchain.toml   # pin 1.99 (igual ao html-auy); MSRV 1.92
  spec/css.toml         # fonte normativa: propriedades, valores, camadas, proibições
  tools/
    gen_css_spec.py     # gera tabelas + LUTs + baseline a11y; --check
    validate_css_spec.py# contagens, escopos e rastreabilidade de doc
    check_links.py      # cópia de tools/check_links.py
    oklch_vectors.json  # corpus de paridade Python ↔ Rust
  crates/…              # os três
  examples/portal/      # o portal do html-auy, agora sem CSS à mão
  fuzz/                 # scanner de folha (feature audit)
```

## 5. `spec/css.toml`: o vocabulário

O vocabulário é **deliberadamente menor** que CSS. Propriedade fora da tabela não existe; valor fora
do tipo não existe. Adicionar é um PR que mexe em quatro lugares (spec, gerador, doc, teste), como no
`elements.toml`.

```toml
[meta]
version = "1"
layers = ["tokens", "reset", "base", "components", "state", "utilities", "a11y", "print"]

# Unidade padrão: rem em centésimos (125 = 1.25rem). `px` só existe em `print`.
[length]
units = ["rem", "em", "ch", "pct", "fr", "dvh"]

[property.padding-block]
scope = ["reset", "base", "components", "state", "utilities"]
values = { kind = "length", units = ["rem", "em"], min = 0, max = 1600 }

[property."background-color"]
scope = ["base", "components", "state", "utilities"]
values = { kind = "color", pair = "opaque" }   # só token da paleta, sem alfa

[property."flex-direction"]
scope = ["components", "utilities"]
values = { kind = "enum", items = ["row", "column"] }

[property."transition-duration"]
scope = ["state"]
values = { kind = "enum", items = ["fast", "base", "slow"] }  # de tokens, nunca ms livre
```

### 5.1 O que entra no MVP (~60 nomes publicados)

| Grupo | Propriedades | Nota |
|---|---|---|
| caixa | `display` (`block`/`inline`/`inline-block`/`grid`/`flex`/`none`), `block-size`, `inline-size`, `min-*`, `max-*`, `margin-block`, `margin-inline`, `padding-block`, `padding-inline` | lógicas apenas |
| grade/flex | `gap`, `row-gap`, `column-gap`, `grid-template-columns` (só tokens `Repeat`/`Fr`), `grid-template-rows`, `grid-auto-flow`, `grid-column`, `grid-row`, `flex-direction` (`row`/`column`), `flex-wrap`, `flex-grow`, `flex-shrink`, `flex-basis`, `align-items`, `align-self`, `justify-items`, `justify-self`, `justify-content`, `align-content` | `*-reverse` não existe |
| texto | `color` (via `TextPair`), `font-family`, `font-size`, `font-weight`, `line-height`, `letter-spacing`, `text-align`, `text-decoration-line`, `text-decoration-thickness`, `text-transform`, `overflow-wrap`, `hyphens`, `white-space` | `line-height` tem piso 1.5 para corpo |
| pintura | `background-color`, `border-*-width`, `border-*-style`, `border-*-color`, `border-*-*-radius`, `box-shadow` (escala de elevação), `outline-*`, `opacity` (passos fechados), `accent-color` | cor sempre por token |
| interação | `cursor`, `scroll-margin-block-start`, `scroll-padding-block-start`, `touch-action`, `user-select` (`text`/`auto` apenas), `appearance` (`none` só com substituto acessível) | `user-select: none` não existe (a11y) |
| movimento | `transition-property` (conjunto fechado), `transition-duration` (passos), `transition-timing-function`, `animation` (keyframes nomeados na spec) | nunca `all` |

As dimensões que não são livres são **enums gerados da spec**, não números que o consumidor escolhe:
`Space`, `TypeScale`, `Radius`, `Elevation`, `Breakpoint`, `LineHeight`. Uma escala nova é uma linha
no `css.toml` e uma release minor — o mesmo tratamento que um elemento novo recebe no `elements.toml`.

### 5.2 Proibido por ausência de API

Não é lint: é a tabela que não tem a linha.

`!important`, `float`, `clear`, `position` (logo `z-index`, `inset`, `top/left`), `order`,
`flex-direction: *-reverse`, `list-style`, `content`, `display: contents`, `visibility` (use
`display`), `height`/`width` físicos, `margin-left`/`padding-top` e irmãos físicos, `text-overflow`
sem o par `overflow:hidden` + `nowrap` (existe como API composta `Ellipsis::new`), `direction`,
qualquer propriedade com valor em `px` fora de `@media print`, `@import`, seletor de `#id`, seletor
descendente, seletor de atributo fora de `reset`/`base`.

Cada linha dessa tabela aparece em `docs/design/02-limites.md` com a razão (WCAG, determinismo ou CSP)
e um teste que prova que o nome não está no código gerado.

## 6. Gerador

`tools/gen_css_spec.py`, no molde do `gen_spec.py` (D27): sem `build.rs`, tabela versionada, duas
cópias idênticas, `--check` no CI.

Emite:

1. `property.rs` — enum de propriedade, tipo de valor aceito, escopo de camada;
2. `lut.rs` — `LIN: [u32; 256]` de linearização sRGB em 1e6, arredondamento *half away from zero*;
3. `thresholds.rs` — os 256 pontos de corte para a busca binária do `const fn` (contorna
   `indexing_slicing` sem `unsafe`);
4. `a11y_baseline.rs` — a camada base como valor tipado (§10);
5. `tests/generated.rs` — os vetores do `oklch_vectors.json` como teste de paridade.

`validate_css_spec.py` cobra o que o `validate_spec.py` cobra: contagem por grupo, toda propriedade
citada na doc existe na spec, toda proibição de §5.2 tem teste, e todo `scope` é uma camada declarada.

## 7. API pública

O contrato é o **builder**; a macro é conveniência sobre ele.

```rust
use crate::Class; // enum do consumidor: o mesmo que o `html!` usa no atributo `class`
use css_auy::{Decl, Element, Layer, Radius, Selector, Space, State, StyleSheet, TextPair, TypeScale};

// A paleta é um enum: nome e cor resolvida no mesmo lugar, sem string em lugar nenhum.
// `palette!` gera `enum Var { … }`, `Var::color() -> Color` (const) e `Var::ALL` (exaustivo).
palette! {
    pub enum Var {
        Ink          = oklch(0.24 0.02 250),
        Surface      = oklch(0.98 0.01 250),
        SurfaceRaised = oklch(0.99 0.01 250),
        Brand        = oklch(0.55 0.14 250),
    }
}

// O par ilegível não compila: proporção WCAG calculada em `const fn`.
const BODY: TextPair = TextPair::new(Var::Ink, Var::Surface);      // AA + AAA
// const BAD: TextPair = TextPair::new(Var::Surface, Var::Ink);     // erro: 1.06:1

let sheet = StyleSheet::new()
    .palette(Var::ALL)                       // um `@property` por variante, sem repetir nome
    .rule(
        Layer::Base,
        Selector::element(Element::Body),
        [Decl::text(BODY), Decl::font_size(TypeScale::Body)],
    )
    .rule(
        Layer::Components,
        Selector::class(Class::Card),
        [Decl::background(Var::Surface), Decl::padding(Space::Md), Decl::radius(Radius::Sm)],
    )
    .rule(
        Layer::State,
        Selector::class(Class::Card).state(State::Hover),
        [Decl::background(Var::SurfaceRaised)],
    );

let css: &str = sheet.as_str();  // canônico, §12
let etag = sha256(css);          // do consumidor; o crate não tem dependência de hash
```

Regras de tipo que fazem o trabalho:

- `StyleSheet` **não tem** construtor de `String` nem `From<&str>` — gêmeo de `Markup`.
- `Layer` é enum; `Selector` só nasce de `class` (components/state/utilities) ou de `element`
  (reset/base). Não existe seletor composto, descendente ou de id.
- `Len` é inteiro em centésimos de rem; `Pct`/`Fr`/`Ch` são inteiros. Nenhum `f32` atravessa a API.
- **Cor não é valor de regra.** A regra referencia `Var`; o `var(--nome)` e o `@property` são emitidos
  pelo crate. `Color` só existe dentro da paleta e no diagnóstico — não há string de token na API.
- `Color` carrega `[u8; 3]` + luminância relativa já calculada em `const fn`; `Color::srgb` é `const`
  e `const`-verificável. Convertê-la de OKLCH é trabalho das portas de entrada (§9).
- `TextPair::new(fg, bg)` exige **AAA** (7:1) em `const`; `TextPair::aa` desce para 4.5:1 de forma
  explícita e auditável; `TextPair::large(fg, bg, scale)` usa 3:1 e só aceita `TypeScale` cuja
  pré-condição de corpo grande está documentada.
- `Var`, `Class`, `Space`, `TypeScale`, `Radius`, `Elevation` são enums: um typo é erro de resolução
  de path, não um valor que o navegador ignora em silêncio.

## 8. `css!` e `palette!`

```rust
css! {
    palette Var {
        ink            = oklch(0.24 0.02 250),
        surface        = oklch(0.98 0.01 250),
        surface_raised = oklch(0.99 0.01 250),
    }
    base {
        body { text: (ink, surface); font-size: body; }
        html { color-scheme: light; }
    }
    components {
        Card => { background: surface; padding: md; radius: sm; }
        Card:hover => { background: surface_raised; }
    }
}
```

- O bloco `palette Var` **gera** `enum Var` (PascalCase da variante, kebab-case no nome da variável:
  `surface_raised` → `--surface-raised`). O builder do §7 usa o mesmo enum — macro e builder não têm
  vocabulários paralelos.
- Chaves de `components` são **variantes do enum de classes do consumidor** (`ClassToken` do
  `html-auy` ou um `enum` próprio). A macro expande para `match Class { … }`: a variante base é o
  padrão do braço, os estados são regras irmãs dentro do mesmo braço. Variante sem braço é erro de
  compilação; regra para variante inexistente é erro de resolução de path. Não há segunda string de
  classe para errar.
- Identificador nu resolve contra os enums gerados e da paleta pelo **nome único**; nome inexistente
  ou ambíguo é erro de compilação, nunca um valor ignorado.
- `palette!` roda a conversão OKLCH→sRGB **no crate de macro**, com aritmética `f64` de tempo de
  expansão, e emite `Color::srgb(...)` com literais inteiros. O crate público nunca converte cor.
- A macro não aceita literal de CSS (`"1.5rem"`, `#fff`): valores são expressões tipadas. Isso elimina
  a necessidade de parsear valores CSS — o mesmo corte que o `html!` faz com HTML.
- Saída da macro é **byte-idêntica** à do builder equivalente; há um teste que compara os dois.

## 9. Contraste em `const fn`

Definição WCAG 2.2, aritmética inteira, sem float:

```rust
const fn luminance(rgb: [u8; 3]) -> u64 {
    let (r, g, b) = (lin(rgb[0]), lin(rgb[1]), lin(rgb[2])); // 0..=1_000_000
    (2_126 * r + 7_152 * g + 722 * b) / 10_000
}

const fn meets(fg: [u8; 3], bg: [u8; 3], tenths: u64) -> bool {
    let (x, y) = (luminance(fg) + 50_000, luminance(bg) + 50_000); // 0.05 em 1e6
    let (hi, lo) = if x >= y { (x, y) } else { (y, x) };
    10 * hi >= tenths * lo                                       // 4.5:1 ⇔ 10·hi ≥ 45·lo
}

pub const AA: u64 = 45;
pub const AAA: u64 = 70;
```

Decisões que tornam isso exato e reproduzível:

- **Ponto fixo 1e6.** A LUT tem 256 entradas inteiras; o erro máximo por canal é 0.5e-6, e a menor
  diferença de razão resolvível é ~2e-5 — três ordens de grandeza abaixo do limiar mais próximo.
- **Limiar de linearização.** `0.03928` (WCAG) e `0.04045` (sRGB) dão **o mesmo resultado para todos
  os 256 valores de 8 bits**: a única faixa em que divergem, `(0.03928, 0.04045]`, não contém nenhum
  múltiplo de `1/255`. O gerador documenta isso e prova com teste exaustivo.
- **Comparação inteira, não divisão.** `10·hi ≥ 45·lo` evita arredondar a razão.
- **Arredondamento declarado.** OKLCH→sRGB é *half away from zero* por canal, clampado em `0..=255`,
  implementado **duas vezes** (Python no gerador, Rust na macro) e provado idêntico pelo corpus
  `oklch_vectors.json` (4096 vetores, cobrindo os cantos do gamut).
- **Alfa.** O canal alfa é atributo da entrada da paleta (`oklch(… / 0.8)`) e só é aceito em posição
  de primeiro plano; o fundo do par é opaco por tipo, porque composição sobre ancestral não é estática.
- **`large` pressupõe root ≥ 16 px.** 1.5rem (24 px) e 1.17rem com peso 700 (≈18.66 px) só significam
  "texto grande" nesse root; a doc declara a pré-condição, o tipo exige a escala mínima e um teste
  falha se a escala descer abaixo dela. Fora isso, `TextPair::new` é incondicional.
- **APCA fica fora.** Usa expoente fracionário e não cabe em `const fn`; além disso não é o critério
  legal. Fica como campo de diagnóstico no `sniff`, não no crate.
- **Teste de referência.** O `const fn` é comparado, em teste de unidade, com uma implementação `f64`
  direta sobre o corpus inteiro de cinzas (65 536 pares) e amostras de cor — tolerância zero no
  resultado booleano, 1e-6 no valor.

## 10. Camada `a11y` emitida pelo crate

Esta é a parte "base CSS" do pedido: pequena, fixa, sem gosto, e **não sobrescrevível pelo tema**,
porque é a última camada de tela.

| Conteúdo | Regra | Por quê |
|---|---|---|
| `:focus-visible` | `outline: <ring> solid <token>; outline-offset: <token>` | 2.4.7 / 2.4.11 |
| `@media (forced-colors: active)` | `Canvas`, `CanvasText`, `LinkText`, `ButtonText`, `Highlight`, `HighlightText`, `GrayText`; `forced-color-adjust: none` só onde o token é semântico | alto contraste do SO |
| `@media (prefers-contrast: more)` | espessura de borda e de `outline` sobem um passo | 1.4.6 sem tema novo |
| `@media (prefers-reduced-motion: reduce)` | `scroll-behavior: auto`, `animation-duration: 0s`, `transition-duration: 0s` | 2.3.3 |
| `@media (prefers-reduced-transparency: reduce)` | superfícies translúcidas viram opacas | conforto visual |
| `@media (prefers-reduced-data: reduce)` | desliga a única animação de entrada do padrão | custo de rede |
| `@media print` | `a[href]::after { content: " (" attr(href) ")" }`, `@page` com margem em `mm` | link não é clicável no papel |
| reset comum | `[hidden] { display: none }`, `:root { color-scheme: … }`, `line-height` mínimo 1.5 e nenhuma altura fixa em container de texto | 1.4.12 |

Dois pontos que justificam a arquitetura:

1. **Não precisa de `!important`.** Ordem de camadas vence especificidade; a camada `a11y` é a última
   de tela, então uma regra universal (`*`, especificidade 0) nela vence qualquer regra de camada
   anterior. `!important` só seria necessário se o consumidor escrevesse CSS *fora de camada* — e é
   exatamente por isso que `audit` recusa declaração sem camada (§11).
2. **A camada é valor tipado, não string.** Ela entra na folha pelo mesmo emissor, com os mesmos
   testes de byte; um `a11y` vazio não compila porque `StyleSheet::new()` já a contém e
   `StyleSheet::without_a11y()` não existe.

O que a camada **não** promete: contraste real, alvo mínimo, foco não obscurecido, reflow, ordem de
tabulação. Isso é `sniff`; a tabela do §3 continua valendo.

## 11. `audit` (feature, três níveis)

Igual ao `html-auy`: o crate normal não tem dependência nenhuma; `audit` puxa `cssparser` e `document`
puxa `html-auy` com `audit`.

### 11.1 `StyleSheet::audit()` — estrutural, sempre disponível

Sem dependência; opera sobre o valor tipado. Pega o que o tipo não pega sozinho:

| id | Regra |
|---|---|
| `token_unused` | token declarado e não referenciado |
| `token_untyped` | token sem `@property` (sintaxe indisponível para o tipo) |
| `layer_rule_mismatch` | propriedade usada fora do escopo da camada (ex.: `padding` em `tokens`) |
| `component_without_text_pair` | classe que declara `color` sem `TextPair` |
| `state_without_base` | regra em `state` sem a regra base da mesma classe |
| `custom_property_outside_tokens` | regra que declara `--*` fora da camada `tokens` (quebraria o `@property`) |

### 11.2 `audit::file(&str)` — CSS de terceiros

Scanner de folha com `cssparser` (subconjunto declarado: regras, at-rules, blocos de declaração;
qualquer construção não suportada é erro de parse com span). Aplica a lista de §5.2 e a do
`06` §4.1.7 sobre **texto que o crate não emitiu** — folha legada, vendor, `<style>` esquecido:

`no_important`, `no_import`, `no_unlayered`, `no_reverse_order`, `no_list_style_none`,
`no_table_display_override`, `no_outline_removal_without_focus_visible`, `no_transition_all`,
`no_fixed_px_outside_print`, `no_content_visibility_without_intrinsic_size`.

Este nível é o que impede a promessa de determinismo de virar ficção quando o consumidor concatena
um arquivo antigo.

### 11.3 `audit::document(&StyleSheet, &str)` — folha × documento

Só existe porque as duas pontas são tipadas. Regras, todas "por declaração", nunca "por pintura":

| id | Regra |
|---|---|
| `class_without_rule` | classe usada no documento e ausente na folha |
| `rule_without_class` | regra na folha sem uso no documento (CSS morto) |
| `table_layout_broken` | `<table>` com classe cujo `display` é `grid`/`flex` |
| `list_semantics_lost` | `<ul>`/`<ol>` com classe que zera marcador |
| `focusable_without_indicator` | focável cuja classe não declara indicador em `:focus-visible` e cujo ancestral também não |
| `text_pair_conflict` | `TextPair` cujo fundo difere do par declarado no ancestral mais próximo |
| `target_below_min` | classe interativa com `min-inline-size` ou `min-block-size` < 24 px (2.5.8) |

Mensagem no formato do `html-auy`: uma linha, `rule` + `message`, ordem determinística (pré-ordem do
documento, regras na ordem fixa do array).

## 12. Determinismo: o contrato de bytes

Saída canônica, nesta ordem exata:

1. `@layer tokens, reset, base, components, state, utilities, a11y, print;` — uma vez, primeiro.
2. Blocos `@property`, ordenados por **nome de token** (`BTreeMap`), cada um com `syntax`, `inherits`
   e `initial-value`. `@property` não é regra de estilo: não conta como declaração fora de camada.
3. Regras por camada na ordem fixa da declaração, e dentro da camada na **ordem de registro**. Nunca
   sort: em CSS a ordem é semântica.
4. `\n` apenas; sem BOM, sem comentário, sem linha em branco dupla; arquivo termina com `\n`.
5. Declaração por linha, `prop: value;`, indentação de 2 espaços, seletor em linha própria.
6. Números: inteiros com ponto decimal fixo (`1.25rem`), zero à esquerda sempre, `0` sem unidade,
   sem notação científica, sem `calc` (a composição acontece em inteiros antes de emitir).
7. Cores: `#rrggbb` minúsculo quando opaco; `oklch(L C H / A)` só quando houver alfa; `rgb()` nunca.

O que **não** existe, e por quê:

- `HashMap`/`HashSet` em qualquer caminho de emissão: `BTreeMap`/`Vec`.
- `f32`/`f64` no crate público: unidades são inteiros; a única conversão de cor acontece na macro.
- Hash de escopo: classes são vocabulário fechado; se houver colisão, o consumidor prefixa.
  (`DefaultHasher` é randomizado por processo e não é estável entre releases — se algum dia for
  inevitável, o algoritmo é fixo e documentado, nunca `DefaultHasher`.)
- Ordem de declaração do `struct` como ordem de saída: a ordem é o `Vec` de regras, não o fonte.

Teste de contrato: `insta` com três fixtures (portal, documentação, formulário denso), comparação
byte a byte, e um `proptest` que afirma `a == b ⇒ as_str(a) == as_str(b)` e que a emissão é
independente da ordem de inserção de tokens.


---

**Continuação.** §13 (testes e CI), §14–§16 (marcos, riscos, release), §17 (integração), §18 (orçamento), §19 (perguntas abertas) e §20 (sementes) estão em [`28-base-css-testes-e-release.md`](28-base-css-testes-e-release.md).
