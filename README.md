<div align="center">

# html-auy

Vocabulário HTML tipado para Rust — atributos validados em compilação, escape por contexto e acessibilidade por construção.

[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-2b3a42?style=for-the-badge)](./LICENSE-MIT)
[![Rust](https://img.shields.io/badge/rust-1.92%2B-DEA584?style=for-the-badge&logo=rust&logoColor=000)](https://www.rust-lang.org/)
[![crates.io](https://img.shields.io/badge/crates.io-0.2.0-009739?style=for-the-badge)](https://crates.io/crates/html-auy)
[![Version](https://img.shields.io/badge/version-0.2.0-6E56CF?style=for-the-badge)](CHANGELOG.md)

</div>

Checklist de release: [`docs/release/0.2.0.md`](docs/release/0.2.0.md).

O `html-auy` é uma biblioteca Rust que trata HTML como **artefato**, não como projeção de uma árvore reativa. O macro `html!` valida elementos, atributos, aninhamento e semântica em tempo de compilação; valores tipados escolhem o escape; a saída é determinística e acessível por construção. Não há VDOM, hidratação, template de runtime, JavaScript embutido ou dependência de framework HTTP.

```toml
[dependencies]
html-auy = "0.2"
```

```rust
use html_auy::prelude::*;

#[derive(Clone, Copy, Msg)]
enum M {
    #[msg("Início")]
    Home,
    #[msg("Olá, mundo.")]
    Greeting,
}

let data = ShellData::new(
    Text::msg(M::Home),
    Text::msg(M::Home),
    Lang::parse("pt-BR").expect("idioma"),
);
let view = View::new(html! {
    p { M::Greeting }
});
let page = Page::new(&data, view);
```

O crate publicado é [`html-auy`](https://crates.io/crates/html-auy). O macro é implementado por [`html-auy-macros`](https://crates.io/crates/html-auy-macros) e [`html-auy-macros-core`](https://crates.io/crates/html-auy-macros-core).

## Instalação

Requisitos: **Rust 1.92+**, edição 2024, `no_std` + `alloc`. O toolchain de desenvolvimento é fixado separadamente em `rust-toolchain.toml`; a MSRV é testada no CI.

```bash
cargo add html-auy
```

Para habilitar o passe de documento inteiro:

```toml
[dependencies]
html-auy = { version = "0.2", features = ["audit"] }
```

`audit` adiciona `html5ever` + `markup5ever_rcdom` e expõe `html_auy::audit::check`. Ele fica fora da árvore de dependências padrão.

## Uso

```rust
use html_auy::prelude::*;

#[derive(Clone, Copy, Msg)]
enum M {
    #[msg("Notícias")]
    News,
}

let link = html! {
    a href="/news" { M::News }
};

assert_eq!(link.as_str(), r#"<a href="/news">Notícias</a>"#);
```

`prelude` reúne o vocabulário do dia a dia; rotas internas literais são validadas no macro, e URL
externa continua tipada.

- Texto de UI estático usa `#[derive(Msg)]` + `#[msg("…")]` e entra como `M::X`; onde a API pede
  `Text`, use `Text::msg(M::X)`. Texto dinâmico usa `Text::new`; markup já renderizado entra como `(markup)`.
- `Markup::concat([a, b])` compõe irmãos; `(a)(b)` é erro com essa dica.
- `Regions::new().header(…).before_main(…).footer(…)` compõe o shell; `Assets` é coletado de
  `[Option<Asset>]` (`collect` ou `extend_options`).
- `Date::new`/`Date::parse` e `Timestamp::parse_rfc3339` preenchem `<time datetime>`; o crate valida,
  não formata a data visível.
- Atributos tipados usam `attr=(valor)`; opcionais usam `attr?=(Option<T>)`.
- Booleanos usam presença (`disabled=(true)`), nunca `disabled="false"`.
- `class` é canônica: ordenada e sem duplicatas.
- `Form::open` é a única porta para `<form>`; `Field` deriva `label`, `id`, `aria-describedby`, `aria-invalid` e `required`.
- `Page` é a única porta para `html`, `head`, `body`, `main` e `<title>`.

## Garantias

- **HTML é o artefato.** Bytes determinísticos, sem VDOM, hidratação ou estado serializado.
- **Escape é tipo.** `Text`, `AttrVal`, `Href`, `Src`, `SrcSet` e `JsonLd` carregam o contexto; `Markup` não nasce de `String`.
- **Acessibilidade por ausência de API.** `img` sem `Alt` não compila; `Video::new` sem legendas não compila; `Field` emite a semântica.
- **Erros são de compilação.** Diagnósticos com span e mensagens cobertas por `trybuild`.
- **Sem runtime.** `no_std` + `alloc`, zero `unsafe`, zero JavaScript embutido, zero I/O.
- **Bytes canônicos.** Ordem de atributos, classes, `srcset`, assets e datas é estável; `ETag` é confiável.
- **Base semântica única.** `SemanticNode` gera `semantic`, `json`, `summary`, `trace`, `visual`, `voice`, `cli` e `telemetry`; não existe camada `a11y` paralela.
- **Superfície derivada.** `index.json` é comparado por `manifestsHash`; tabela, preview, índice e evidência humana pendente são fiscalizados por `./repo verify`.

O crate **não é** framework web, roteador, ORM, template de runtime, sanitizador de HTML de banco ou substituto de `axe`, `sniffCSS` e testes de teclado. Ele reduz o custo de chegar a esses gates; não os substitui.

## Crates

| Pacote | Papel |
|---|---|
| [`html-auy`](crates/html-auy) | Biblioteca pública: valores, `Markup`, shell, componentes e `audit` opcional. |
| [`html-auy-macros`](crates/html-auy-macros) | Proc-macro `html!`. |
| [`html-auy-macros-core`](crates/html-auy-macros-core) | Parser, validação e geração de código; testável e fuzzável sem plugin de compilador. |

Aplicações dependem apenas de `html-auy`. Os outros dois são publicados porque a proc-macro precisa deles.

## Acessibilidade

Acessibilidade é parte do vocabulário, não uma revisão final:

- `Img` exige `Alt` e dimensões; decoração é explícita com `Alt::decorative()`.
- `Video::new` exige `Track::captions`; `Track::descriptions` cobre audiodescrição.
- `Transcript`, `Audio::transcript` e `Video::transcript` cobrem alternativas textuais.
- `Field` deriva label, ids, ajuda, erro e `aria-*`; `Autocomplete` aceita passkeys (`username webauthn`).
- `Page` emite skip link, `<main>`, região viva persistente e o slot `ShellData::help`.
- `audit` cobre 13 regras de documento, incluindo `aria_current_unique_per_nav`.
- Contraste, alvo de toque, foco visível e layout continuam gates do consumidor (`axe`, `sniffCSS`, e2e).

Detalhes: [`docs/design/acessibility.md`](docs/design/acessibility.md) e [`docs/design/05-acessibilidade.md`](docs/design/05-acessibilidade.md).

## Documentação

| Tema | Referência |
|---|---|
| Wiki de uso | [`docs/usage/README.md`](docs/usage/README.md) |
| Exemplo multilíngue | [`examples/portal_governamental_preview/`](examples/portal_governamental_preview/README.md) |
| Índice da documentação | [`docs/README.md`](docs/README.md) |
| Guia para agentes/LLM | [`SKILL.md`](SKILL.md) |
| Manifesto AIOA | [`MODULE.md`](MODULE.md) — dono, token, contrato público, invariantes e limites. |
| Plano AIOA (rascunho, não contrato) | [`docs/design/00-plano-aioa.md`](docs/design/00-plano-aioa.md) |
| Defesa e desempenho (rascunho, não contrato) | [`docs/design/01-defesa-e-desempenho.md`](docs/design/01-defesa-e-desempenho.md) |
| Superfície única | [`repo`](repo) — `ctx`, `test`, `verify`, `gen --check` e `index --check`. |
| Semântica e gates | [`docs/design/29-semantica-e-gates.md`](docs/design/29-semantica-e-gates.md) · [`evidence/semantic/`](evidence/semantic/) |
| Medição de agente | [`agent-measure/1`](tools/agent_measure.py) · [`evidence/agent/`](evidence/agent/README.md) — dataset fixo; sem token contado, a razão não é publicada. |
| Acessibilidade | [`docs/design/acessibility.md`](docs/design/acessibility.md) · [`docs/design/05`](docs/design/05-acessibilidade.md) |
| Arquitetura | [`docs/design/01-arquitetura.md`](docs/design/01-arquitetura.md) |
| Validação | [`docs/design/04-validacao.md`](docs/design/04-validacao.md) |
| Segurança | [`docs/design/08-seguranca.md`](docs/design/08-seguranca.md) |
| Testes | [`docs/design/12-testes.md`](docs/design/12-testes.md) |
| Decisões | [`docs/adr/README.md`](docs/adr/README.md) · [`docs/design/13-decisoes.md`](docs/design/13-decisoes.md) |
| Histórico de mudanças | [`CHANGELOG.md`](CHANGELOG.md) |
| Contribuição | [`AGENTS.md`](AGENTS.md) |

## Verificação

# superfície AIOA: gates em ordem fixa e envelope JSON
./repo verify module=html-auy --strict

# comandos individuais
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test -p html-auy --features audit
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
python3 tools/validate_spec.py
python3 tools/gen_spec.py --check
python3 tools/check_links.py
python3 tools/data_check.py --spec spec/data.toml --markup tools/fixtures/consumer --js tools/fixtures/consumer
python3 tools/check_preview.py --check
python3 tools/gen_index.py --check
python3 tools/semantic_evidence.py validate
python3 -m unittest discover -s tools/tests
./repo verify module=html-auy --strict

## Licença

Licenciado sob **[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)** — uso livre, inclusive comercial, com atribuição.

Repository: <https://github.com/st-all-one/html-auy>.
