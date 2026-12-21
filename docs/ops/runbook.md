# Runbook de release

**Status: contrato.** Procedimento operacional; não substitui `MODULE.md` nem o CI.

## Antes da tag

1. `cargo fmt --all -- --check`, clippy nos dois conjuntos de features, testes e docs com
   `RUSTDOCFLAGS="-D warnings"`.
2. `./repo verify module=html-auy --strict` duas vezes seguidas; nenhum gate em `fail` ou
   `not_verified`. Se houver pendência declarada, a liberação exige ADR aceita e o comando de
   release é `./repo verify module=html-auy --strict --release` (ver ADR 0029).
3. `python3 tools/validate_spec.py`, `python3 tools/gen_spec.py --check`,
   `python3 tools/check_links.py`, `python3 tools/gen_index.py --check`.
4. `cargo package --list -p html-auy-macros-core --locked`, `cargo package -p
   html-auy-macros-core --locked` e `cargo publish --dry-run --locked` por crate na ordem
   `html-auy-macros-core → html-auy-macros → html-auy`.
5. Confirme `CHANGELOG.md` e a versão do workspace; crie a tag `vX.Y.Z` no commit verificado.

## Publicação

O workflow `.github/workflows/release.yml` usa o environment `crates-io`, permissões mínimas e
publica folha → raiz com espera no índice entre crates. Falha de publicação não é contornada com
novo upload da mesma versão; publique uma versão corretiva.

## Incidente

1. Pare a publicação e preserve o log do CI.
2. Se a versão já estiver no crates.io, avalie yank (`cargo yank --version X`) apenas para impedir
   novas resoluções; não reescreva a versão.
3. Registre o incidente em `docs/evidence/` com commit, instrumento e população afetada; abra ADR
   se o contrato ou o gate precisar mudar.
