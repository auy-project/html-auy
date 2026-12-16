# ADR 0014 — Robots e formatos de mídia tipados

- Status: aceito
- Data: 2026-12-11

## Contexto

`meta.name="robots"` era texto livre e `source.type` era gramática MIME livre: um rascunho podia
se publicar sem `noindex`, e derivados AVIF/WebP/Opus exigiam string solta. U4 e U3 do
`FRAMEWORK/docs/design/02-limitacoes-upstream.md` pediam a mudança na fronteira do crate, não no
consumidor.

## Decisão

1. `RobotsDirective::{Index, NoIndex, Follow, NoFollow, NoArchive}` é enum fechado, com
   `as_str()` canônico e `parse()` que recusa qualquer outro token. `Robots` é conjunto com bitmask:
   deduplica, resolve o par contraditório pela última declaração e emite na ordem fixa
   `index/noindex`, `follow/nofollow`, `noarchive` (`noindex, nofollow` no caso de rascunho).
2. `ShellData::robots(Robots)` emite `<meta name="robots" content="…">` imediatamente após
   `description`. Não existe enum global para `meta.content`: ele colidiria com description,
   theme-color e htmx-config.
3. `ImageFormat::{Avif, WebP, Jpeg}` e `AudioFormat::{Opus, Mp4Aac}` expõem `mime()` canônico. A
   allowlist de `Mime` passa a incluir `audio/opus` e `audio/mp4`; o doc comment deixa de prometer
   `audio/*`/`video/*` genéricos. `Mime` implementa `AttrValue`, então `source type=(…mime())`
   funciona no `html!`.
4. `Variant::format()` é método **default** que devolve `None`: as dez implementações existentes
   continuam compilando. `Source::format(ImageFormat)` e `Source::variant_format(&impl Variant)`
   escrevem `type=` sem string solta. `srcset` continua gerado por `SrcSet::from_variants`.

## Consequências

- Diretiva inválida não existe: `Robots::parse("noindex, indexa")` devolve `None`, e nenhuma
  API pública aceita `String` como conteúdo de robots.
- A ordem de emissão não depende da ordem de declaração nem de `HashMap` (regra 11).
- Verificação: `tests/pwa.rs` (golden de `noindex`, diretiva inválida e `type=` tipado),
  `tests/values.rs`, `python3 tools/gen_spec.py --check`, `python3 tools/validate_spec.py`.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Enum global `MetaContent` | colide com description/theme-color/htmx-config e cria segunda verdade |
| `robots` como `AttrVal` | aceita diretiva arbitrária; o erro viraria runtime |
| Trocar `Variant` por enum fechado com `format` obrigatório | quebraria as dez implementações sem ganho de segurança |
| Manter `source.type` como string e validar no macro | não cobre os builders `Source`/`Picture`, que não passam pelo `html!` |
