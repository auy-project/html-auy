# html-auy 0.2.3

> **Estado:** versão oficial fixada em `Cargo.toml`, `CHANGELOG.md` e derivados; commit e tag
> `v0.2.3` preparados.
> **Data de referência:** 2026-12-21.
> **Norma:** [`../../Cargo.toml`](../../Cargo.toml), [`../../CHANGELOG.md`](../../CHANGELOG.md) e
> [`../design/11-estabilidade.md`](../design/11-estabilidade.md).

## O que entra

- Workspace em `0.2.3` (os três crates publicáveis compartilham a mesma versão), MSRV `1.92` e
  `resolver = "3"`.
- Consolidação das mudanças de API e contrato acumuladas desde `0.2.0`, com notas de migração no
  `CHANGELOG.md` (ADR 0013, 0017, 0025 e 0026).
- `llms-full.txt` único e completo (§1–§18); `llms-full-part2.txt` foi removido.
- Documentação de contrato e gates sincronizada: `MODULE.md` único, derivados em `docs/ref/`,
  evidência tri-estado `exclusion-evidence/1` e `./repo verify` com `gate-report/1`.

## Ordem de publicação

1. `html-auy-macros-core`
2. `html-auy-macros`
3. `html-auy`

O `cargo package` da crate principal só verifica contra o registry depois que as duas internas estão
publicadas. O job de publicação usa `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` para aceitar as
versões recém-publicadas das próprias crates e verifica o índice antes de publicar, pulando versões
que já existem.

## Gate local

```bash
cd html-auy
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo test -p html-auy --features audit --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
cargo package -p html-auy-macros-core --locked
python3 tools/validate_spec.py
python3 tools/gen_spec.py --check
python3 tools/check_links.py
python3 -m unittest discover -s tools/tests
./repo verify --self-test
./repo verify module=html-auy --strict
```

## Pendências declaradas

- `evidence.semantic` está em `not_verified` (amostragem humana com leitor de tela ainda não
  realizada) e `agent.measure` está em `not_verified` (sem medições versionadas com
  `output_tokens` do provedor). Ver [`../evidence/README.md`](../evidence/README.md).
- Por desenho (ADRs 0024 e 0027), `./repo verify module=html-auy --strict` continua não verde com
  esses dois gates em `not_verified`; os registros não são promovidos a `pass` sem amostragem ou
  medição real.
- A decisão humana de liberação está registrada na
  [ADR 0029](../adr/0029-liberacao-0.2.3-com-evidencia-pendente.md): `CI` e release usam
  `./repo verify module=html-auy --strict --release`, que exige essa ADR aceita e mantém as
  pendências visíveis no relatório; `--strict` isolado permanece bloqueante.

## Rollback

Antes da publicação: reverter documentação e versão. Depois: yank na ordem inversa e correção em
nova versão; a tag não é movida.
