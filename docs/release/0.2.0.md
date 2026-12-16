# html-auy 0.2.0

> **Estado:** versão já fixada em `Cargo.toml`; checklist pronta, sem tag, push ou publicação nova.
> **Data de referência:** 2026-12-16.
> **Norma:** [`../../Cargo.toml`](../../Cargo.toml), [`../../CHANGELOG.md`](../../CHANGELOG.md) e
> [`../design/11-estabilidade.md`](../design/11-estabilidade.md).

## O que entra

- Workspace em `0.2.0`, MSRV `1.92` e `resolver = "3"`.
- Contrato de `html-auy`, `html-auy-macros` e `html-auy-macros-core` na linha `0.2.x`.
- Superfície de agente: `ToolId`, `ToolForm`, `AgentLiveRegion` e `JsonForScript`.
- README e design `30` descrevendo o que é contrato e o que continua no adaptador.

## Ordem de publicação

1. `html-auy-macros-core`
2. `html-auy-macros`
3. `html-auy`

O `cargo package` da crate principal só verifica contra o registry depois que as duas internas estão
publicadas.

## Gate local

```bash
cd html-auy
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test -p html-auy --features audit
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
cargo package -p html-auy-macros-core --locked
python3 tools/validate_spec.py
python3 tools/gen_spec.py --check
python3 tools/check_links.py
python3 -m unittest discover -s tools/tests
./repo verify module=html-auy --strict
```

O CI também roda `cargo deny check`, `cargo audit`, `cargo machete` e o job de MSRV.

## Bloqueios antes da tag

- A seção `[Unreleased]` do `CHANGELOG.md` não é a `0.2.0`: classificá-la antes de criar a próxima
  tag, sem reescrever a entrada `0.2.0` já publicada.
- Confirmar que `html-auy-macros-core` e `html-auy-macros 0.2.0` estão no registry antes do
  `cargo publish -p html-auy`.
- Resolver o dossiê `_ref/` e a evidência humana de navegador/leitor de tela.
- Confirmar `CARGO_REGISTRY_TOKEN`.
- Criar commit, tag anotada `v0.2.0` e push; nada disso foi feito ainda.

## Rollback

Antes da publicação: reverter documentação e versão. Depois: yank na ordem inversa e correção em
nova versão; a tag não é movida.
