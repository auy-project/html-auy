# 21 — Plano de implementação

**Status: contrato.** Documento de design verificado por `./repo verify module=html-auy --strict`; o que depende de navegador real permanece `manual pendente`.


> **Documento histórico.** O plano F0–F6 foi concluído no 0.1.0; os nomes de pacote abaixo seguem D35. O estado atual está em [`01`](01-arquitetura.md).
>
> **O que é:** a ordem executável para escrever o crate, já com as decisões fechadas
> (**D21–D26**) e as decisões fechadas (**D27–D32**). Cada fase é um verde de `cargo test`.
> **O que não é:** cronograma. Os números são de código, não de calendário.

## 0. Para começar

> **Critério de leitura:** o uso final está escrito em [`25`](25-exemplo-de-uso.md). Se o exemplo de lá
> não compilar, não gerar os bytes mostrados e não falhar onde está dito, a fase correspondente não está
> pronta — é a definição de "aceito" que vale para F0–F6.
>
> **MVP = F-1 → F6 + F6.1.** O corpus de conformidade exportado (**F7**) e a exportação para outros
> ecossistemas ([`24`](24-exportacao.md)) estão **descartados** por
> [ADR 0002](../adr/0002-sem-exportacao-fora-do-rust.md): o projeto é Rust-only e os `trybuild` já são o
> corpus. Tema/shell de consumidor (**D29**) também fica fora — o crate nasce sem I/O e sem cache.

### 0.1 Pré-requisitos (estado verificado)

| Pré-requisito | Como se verifica | Estado |
|---|---|---|
| `spec/elements.toml` (111 elementos, 71 invariantes) | `python3 tools/validate_spec.py` → `0 erro(s)` | ✅ pronto |
| `docs/design/00`–`25` + `tools/` (validador de spec, checador de links) | `python3 tools/check_links.py` → `0 quebrado(s)` | ✅ pronto |
| `sniff-css/` **fora** do workspace (workspace próprio, `resolver` próprio) | `ls sniff-css/Cargo.toml` | ✅ isolado |
| `.gitignore` cobrindo `target/`, `*.snap.new`, `fuzz/artifacts/` | `cat .gitignore` | ✅ pronto (corpus do fuzz é versionado) |
| **repositório git** | `git rev-parse` | ✅ inicializado |
| toolchain **1.99.0** (o pin que [`22`](22-rigor.md) §2 fixa) | `rustc -V` → `1.99.0` | ✅ instalado e igual ao pin |
| `clippy` + `rustfmt` no 1.99 | `rustup component list --installed` | ✅ instalados |
| **MSRV 1.92** (job de CI da matriz) | `rustup toolchain list` | ✅ instalado (`cargo +1.92 test`) |
| `miri` no nightly (job `miri`) | `rustup component list --installed --toolchain nightly` | ✅ instalado |
| `cargo-deny` · `cargo-audit` · `cargo-machete` · `cargo-fuzz` (nightly) | `--version` | ✅ no CI; `typos` saiu (dicionário inglês × corpus pt-BR) |
| decisões **D27–D32** | [`13`](13-decisoes.md) | ✅ decididas em 2026-11-06 (§0.4) |

**Estado:** o ambiente atende ao [`22`](22-rigor.md); o workspace tem `html-auy`, `html-auy-macros` e
`html-auy-macros-core`, e o `fuzz/` compila com `cargo +nightly build --manifest-path fuzz/Cargo.toml`.

### 0.2 Primeiro commit (árvore exata)

Nada de código de domínio ainda: este commit é o **rigor** ([`22`](22-rigor.md)), e ele só é aceitável se
o workspace compilar **vazio**.

```
Cargo.toml                 # [workspace] members = crates/*, resolver = "3", lints, rust-version
rust-toolchain.toml        # channel 1.99 (pin) + clippy + rustfmt
clippy.toml                # msrv = "1.92" + limiares + allowlists
rustfmt.toml               # só opções estáveis (+ hex_literal_case = "Lower")
deny.toml                  # advisories/yanked deny, licenças permissivas, wildcard/registry deny
.github/workflows/ci.yml   # jobs: check, supply-chain, miri, fuzz
crates/html-auy/Cargo.toml     # publicável, rust-version = 1.92, zero deps por padrão (feature `audit`)
crates/html-auy/src/lib.rs     # no_std + extern crate alloc + doc de topo (nada mais)
crates/html-auy-macros/Cargo.toml
crates/html-auy-macros/src/lib.rs   # proc-macro vazio + doc de topo
```

Aceitação do primeiro commit (rodar **duas vezes**, ADR-001):

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

### 0.3 O que **não** fazer no início

| Não | Por quê |
|---|---|
| `syn` no `html-auy-macros` | o fluxo é HTML, não Rust; `proc-macro2` + `quote` bastam ([`01`](01-arquitetura.md) §1) |
| `build.rs` / gerador / esquema de spec | D27 corta: a tabela vive em Rust (`macro_rules!`/`const`) |
| binário `cq` (`fmt`/`fix`/`audit`/`spec`) | D28 corta; o gate é `cargo` puro |
| tag/release sem gate | D35: o workflow `release.yml` verifica versão, testes e empacotamento antes de publicar |
| F7 (corpus) e [`24`](24-exportacao.md) (exportação) | pós-MVP; sem eles o crate funciona |
| tema, shell de tenant, cache | D29: o crate não faz I/O |
| `#[allow]` para "depois eu tiro" | `allow_attributes_without_reason` é `deny`; exceção é `#[expect(…, reason)]` |

### 0.4 Decisões fechadas (2026-11-06)

Todas as pendências foram decididas e estão registradas em [`13`](13-decisoes.md):

| ID | Decisão | Efeito em §1.1 e nas fases |
|---|---|---|
| **D27** | TOML normativo + `tools/gen_spec.py` + teste de paridade | sem `build.rs`; `spec/table.rs` versionado |
| **D28** | sem binário `cq` | gate = `cargo fmt/clippy/test` |
| **D29** | tema/shell de consumidor fora do crate ([`26`](26-d29-consumidor.md)) | F5 expõe `Page`+`ShellData`, nada de CSS/`ETag` |
| **D30** | `N4` como módulo atrás de `feature = "audit"` | html5ever opcional; consumidor roda no CI dele |
| **D31** | `Msg` é trait do consumidor; `Text::msg(m)` | F0 não conhece locale |
| **D32** | pin `1.99`; MSRV `1.92` em três lugares | F-1 fixa os dois números |

**Nada disso reverte o critério de parada:** o `M1`/`M3` de [`16`](16-roadmap.md) continua valendo como
teste de que o desenho menor paga — se o `M3` não achar ≥ 3 defeitos reais, o corte foi caro e a reversão
é da peça específica, não da tese.

### 0.5 Ordem do primeiro dia

1. `git init` (o **humano** commita) e o primeiro commit de §0.2.
2. **F-1** fechada: gates verdes duas vezes no workspace vazio.
3. **F0** — tipos e valores, **sem macro**; é a fase do **M1** ([`16`](16-roadmap.md)) e o **ponto de
   parada**: se F0 não pagar, o plano B é maud + estes mesmos valores (`html-auy` de ~600 LOC), e F2–F6 não
   começam.

## 1. Regras de execução

| Regra | Consequência prática |
|---|---|
| workspace com **3 crates** (`html-auy`, `html-auy-macros`, `html-auy-macros-core`) | `html-auy` só depende de `core`/`alloc`; o núcleo do macro depende de `proc-macro2`+`quote` (nunca `syn`) |
| gate único: `cargo fmt --check` + `cargo clippy --all-targets -- -D warnings` + `cargo test` | não há binário de tarefas: o `cq` não existe (D28 pendente; até lá, nada depende dele) |
| **1 mensagem de erro = 1 caso `trybuild`** | `crates/html-auy-macros/tests/ui/*.rs` + `.stderr`; o texto de [`10`](10-ergonomia.md) §2 é contrato |
| **1 saída canônica = 1 snapshot `insta`** | `crates/html-auy/tests/snapshots/`; bytes determinísticos são testados, não prometidos |
| nenhum `HashMap` em ordem de saída | `BTreeMap`/`Vec` ordenado; sem tempo, sem `rand`, sem ordem de FS (ADR-001 do projeto pai) |
| uma fase por vez, sempre verde | fase 4 não começa com fase 3 vermelha |
| `sniff-css/` é workspace **independente** | tem `Cargo.toml` próprio e `resolver` próprio: não entra em `members`, não é tocado por `cargo fmt --all`/`clippy --workspace` daqui |

### 1.1 `Cargo.toml` de partida

```toml
# Cargo.toml (workspace)
[workspace]
members = ["crates/html-auy", "crates/html-auy-macros", "crates/html-auy-macros-core"]
resolver = "3"
# `exclude` explícito: `sniff-css/` e `spec/` não são membros


[workspace.lints.rust]
unsafe_code = "forbid"
missing_docs = "warn"

[workspace.lints.clippy]
pedantic = { level = "warn", priority = -1 }
```

```toml
# crates/html-auy/Cargo.toml
[package]
name = "html-auy"
edition = "2024"
rust-version = "1.92"          # MSRV; o pin do toolchain vive no rust-toolchain.toml

[lints]
workspace = true

[dependencies]                 # nenhuma, por padrão: só core/alloc
html5ever = { version = "0.27", optional = true }   # `output` (D30)

[features]
audit = ["dep:html5ever"]      # `N4` chamável pelo consumidor, fora do binário sem a feature

[dev-dependencies]
insta = "1"
proptest = "1"
```

```toml
# crates/html-auy-macros/Cargo.toml
[package]
name = "html-auy-macros"
edition = "2024"
rust-version = "1.92"

[lib]
proc-macro = true

[lints]
workspace = true

[dependencies]
proc-macro2 = "1"
quote = "1"                    # nunca `syn`: o fluxo é HTML, não Rust

[dev-dependencies]
trybuild = "1"
```

## 2. Estado de partida

- `spec/elements.toml`: **111 elementos**, **71 invariantes** (59 `block` / 4 `type` / 8 `output`),
  `only`: 9 `shell` (`html head body title meta link script noscript main`) + 1 `component` (`form`).
- `docs/design/00`–`24`: contrato completo (o que é garantia, o que é gate, e por quê).
- `tools/validate_spec.py`: **a especificação executável do validador** — categorias, conteúdo-modelo,
  globais, escopos, `only`, rastreabilidade com `docs/design/04`, contagem nos docs. É a referência a portar;
  quando o passe de validação existir em Rust, o script sai.


---

**Continuação.** §3 (fases F-1 a F7), §4 (ordem), §5 (aceitação), §6 (riscos) e §7 (DoD global) estão em [`21-implementacao-fases.md`](21-implementacao-fases.md).
