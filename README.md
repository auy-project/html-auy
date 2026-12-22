# html-auy

Biblioteca Rust `no_std + alloc` que trata HTML como **artefato**: o macro `html!` valida o
vocabulário em compilação, valores tipados escolhem o escape, `Page` monta o documento e `audit`
(opcional) verifica o HTML final. Sem VDOM, hidratação, template de runtime, I/O ou JavaScript
embutido.

- **Contrato:** [`MODULE.md`](MODULE.md)
- **Uso:** [`docs/usage/README.md`](docs/usage/README.md)
- **Decisões:** [`docs/adr/README.md`](docs/adr/README.md)
- **Operação e evidência:** [`docs/ops/README.md`](docs/ops/README.md) e
  [`docs/evidence/README.md`](docs/evidence/README.md)
- **Material para agentes:** [`SKILL.md`](SKILL.md) · [`llms.txt`](llms.txt) · [`llms-full.txt`](llms-full.txt)

## Começo rápido

```toml
[dependencies]
html-auy = "0.4"
```

```rust
use html_auy::prelude::*;

#[derive(Clone, Copy, Msg)]
enum M {
    #[msg("Notícias")]
    News,
}

let link = html! { a href="/news" { M::News } };
assert_eq!(link.as_str(), r#"<a href="/news">Notícias</a>"#);
```

Requisitos: Rust **1.92+**, edição 2024. A feature `audit` adiciona `html5ever` +
`markup5ever_rcdom` e expõe `html_auy::audit::check`; a árvore normal não a puxa.

## Crates

| Pacote | Papel |
|---|---|
| `html-auy` | superfície pública: valores, `Markup`, shell, componentes e `audit` opcional |
| `html-auy-macros` | proc-macro `html!` |
| `html-auy-macros-core` | parser, validação e codegen, sem `proc_macro` |

O crate **não é** framework HTTP, roteador, template engine, sanitizador de HTML de banco nem
substituto de `axe`, testes de teclado ou leitura por tela.

## Verificação

```bash
./repo verify module=html-auy --strict
./repo verify --self-test
```

`verify` é o único sinal de pronto: executa gates reais em ordem canônica e emite
`gate-report/1`; `not_verified`/`waived` nunca contam como verde em `--strict`.

O modo de release (`./repo verify module=html-auy --strict --release`) mantém o relatório e exige
uma ADR de liberação aceita para a versão quando há `not_verified`; `--strict` sozinho continua
bloqueando. A decisão vigente está em
[`docs/adr/0034-liberacao-0.4.0-com-autenticacao-e-evidencia-pendente.md`](docs/adr/0034-liberacao-0.4.0-com-autenticacao-e-evidencia-pendente.md).

Licença: **MIT OR Apache-2.0** ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)).
