# ADR 0032 — Upload multipart e mídia com fontes tipadas

- Status: aceito
- Data: 2026-12-22
- Dono: st-all-one

## Gatilho

O storage de arquivos do AUY usa formulário interno para emitir a URL assinada e o player precisa
servir mídia do mesmo storage, muitas vezes em outra origem. `Form::upload` ainda aceitava
`Method::Get` e `Method::Delete`, o que permitia um formulário de arquivo sem corpo multipart ou
com método que não envia bytes; `Video`/`Audio` só aceitavam um `src`; `Field::file` documentava
`Option<AttrVal>` em vez do `Accept` tipado.

## Pedido

Fechar a porta de upload no tipo, expor `<source>` tipado para áudio/vídeo, permitir política
de origem/referrer em `<img>` e mídia, e atualizar a allowlist de `Mime` para os formatos que o
storage serve.

## População afetada

Consumidores de `html-auy` que usam `Form::upload`, `Field::file`, `Video`/`Audio` ou `Mime`; a
migração é obrigatória apenas para `Form::upload` (novo `UploadMethod`) e para quem fazia match
exaustivo em novos atributos de spec. Quem usa `Form::open` e `Video::new`/`Audio::new` continua
compilando.

## Oráculo

Derivado: `crates/html-auy/tests/form.rs`, `crates/html-auy/tests/media.rs`,
`crates/html-auy/tests/forms.rs` e `spec/elements.toml` (`spec_version = "2.2.0"`), conferidos por
`python3 tools/validate_spec.py` e `python3 tools/gen_spec.py --check`.

## Contraexemplo

`Form::upload(&action, Method::Get, children)` compila e emite `<form method="get"
enctype="multipart/form-data">`; `Video` com `<source>` não passa pelo tipo; `Mime::new("video/mp4")`
devolve `None` e força string livre; `Field::file` aceita `AttrVal` arbitrário.

## Alternativa real

1. Manter `Method` em `Form::upload` e depender do servidor para recusar GET/DELETE: rejeitada;
   o formulário continua renderizável com método inválido.
2. Aceitar `String` em `MediaSource::type`: rejeitada; reabriria `text/html` em `<source>`.
3. Adicionar uma crate de upload: rejeitada; o formulário e a mídia são vocabulário HTML e não
   precisam de I/O.

## Escolha

- `UploadMethod::{Post, Put, Patch}(CsrfToken)` é o único argumento de `Form::upload` e
  `ToolForm::upload`; `UploadMethod::new(Method)` devolve `None` para `Get`/`Delete`.
  Entram `upload_with_class`, `upload_with_submit` e os espelhos em `ToolForm`.
- `MediaSource::new(Src, Mime)` com `.media(Media)` é o `<source>` de mídia; `Video::from_sources`
  e `Audio::from_sources` recebem `Vec<MediaSource>` e devolvem `None` se vazio.
- `Mime` ganha `VIDEO_MP4`, `VIDEO_WEBM`, `AUDIO_MPEG` e `AUDIO_OGG`; `Accept::ALL` reúne a
  allowlist de upload de usuário.
- `Img::crossorigin`/`referrerpolicy` e `Video`/`Audio::crossorigin` usam `CrossOrigin` e
  `ReferrerPolicy`; a spec `2.2.0` aceita `crossorigin` opcional em `img`, `video` e `audio`.

## Consequência

Upload de arquivo não é representável como GET/DELETE; mídia multiplataforma é expressa em ordem
canônica sem strings de MIME; `<source>` de áudio/vídeo e `referrerpolicy` não ficam mais fora do
tipo. O custo é uma quebra 0.x documentada em `CHANGELOG.md` e a atualização de `spec_version` para
`2.2.0`.

## Não provado

Não há teste de navegador real para upload multipart, troca de faixa/legenda ou comportamento de
`crossorigin` em CDN; os testes cobrem bytes canônicos, tipos e validação de spec.

## Gatilho de reavaliação

Reabrir se o storage exigir upload direto por `<form>` para domínio externo, se `MediaSource`
precisar de `srcset` ou se a allowlist de MIME ganhar formatos fora de imagem/áudio/vídeo/PDF/zip.
