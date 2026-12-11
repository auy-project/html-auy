# ADR 0008 — Índice derivado de manifestos

- Status: aceito
- Data: 2026-12-11

## Contexto

Manifesto, contrato e comando precisam ser descobertos sem varredura. Um índice escrito à mão
resolve a descoberta por um momento, mas começa a mentir na primeira mudança de `owner`, token ou
contrato público — e a mentira é silenciosa porque o índice parece autoridade. A tese AIOA exige
que o índice seja derivado, com `manifestsHash` e escritor único.

## Decisão

1. `tools/gen_index.py` é o único produtor de `index.json`. O arquivo tem
   `{"schema":"index/1","manifestsHash":"sha256:…","modules":[…]}`; nenhum campo é editado à mão.
2. Cada entrada de `modules[]` contém `id`, `token`, `owner`, `roles`, `public_contracts`,
   `published_events`, `data.tables`, `commands` e `manifest`. Os valores vêm do front matter do
   `MODULE.md` correspondente; campo ausente vira lista ou mapa vazio, nunca valor inventado.
3. `manifestsHash` é SHA-256 dos bytes canônicos dos manifestos versionados: caminho relativo,
   NUL, conteúdo UTF-8, NUL, em ordem determinística. Ele prova **freshness e derivação**, não
   integridade adversária nem assinatura criptográfica.
4. `tools/gen_index.py --check` e `./repo index --check` comparam os bytes gerados com o arquivo
   versionado. Divergência é conflito (exit `4`) com `index.stale` e comando de regeneração; ausência
   de manifesto legível é erro de schema (exit `8`).
5. Os manifestos de crate (`crates/*/MODULE.md`) entram no mesmo índice como fatias de produto;
   `index.json` continua com um único módulo de produto `html-auy`. Papéis de crate são declarados
   nos manifestos, não deduzidos do diretório.

## Consequências

- O mesmo par `(id, token)` e o mesmo dono aparecem em manifesto, índice e `ctx`; decisão tomada a
  partir do índice não pode usar contrato antigo sem `index.fresh` falhar.
- O custo é rodar `tools/gen_index.py` após qualquer mudança de manifesto. Esquecer o passo deixa
  `gen.only_path`/`index.fresh` vermelhos, nunca o produto errado em silêncio.
- Verificação: `python3 tools/gen_index.py --check --json`, `./repo index --check`, e a linha
  `manifestsHash` comparada com os bytes dos manifestos.
- O índice não contém PII, caminho absoluto, timestamp gerado nem conteúdo de golden; não substitui
  revisão de dependência nem cadeia de suprimentos.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Editar `index.json` junto com o manifesto | duas fontes de verdade divergem na primeira mudança rápida |
| Calcular o hash no momento da leitura | esconde divergência: o leitor sempre vê o valor "certo" e o arquivo versionado continua velho |
| Derivar o índice de `Cargo.toml` | perde invariantes, `read_first`, comandos de prova e fronteiras de propriedade |
| Assinar o índice com `manifestsHash` | confunde freshness com integridade adversária; assinatura exige protocolo próprio |
