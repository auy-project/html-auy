[← Formulários](06-formularios.md) · [Índice](README.md) · [Próximo →](08-shell-assets-e-tema.md)

# 07 — Mídia

**Em uma frase.** Imagem, `picture`, vídeo e áudio são **dados do documento**, não assets de build;
os builders exigem `alt`, dimensões e legendas onde a acessibilidade exige.

## Imagem

```rust
use html_auy::{Alt, HeightPx, Img, Picture, Sizes, Src, SrcSet, Variant, WidthPx};

struct Avif { src: &'static str, width: u32 }

impl Variant for Avif {
    fn src(&self) -> &str { self.src }
    fn width(&self) -> u32 { self.width }
}

let variants = [
    Avif { src: "/media/capa-360.avif", width: 360 },
    Avif { src: "/media/capa-720.avif", width: 720 },
];

let img = Img::new(
    Src::parse("/media/capa.avif").expect("asset"),
    Alt::new("Fachada da prefeitura"),
    WidthPx::new(720),
    HeightPx::new(480),
)
.responsive(
    SrcSet::from_variants(&variants),
    Sizes::new("(min-width: 48em) 33vw, 100vw"),
)
.lazy();

let markup = Picture::new(img).render();
```

Saída (uma linha):

```html
<picture><img src="/media/capa.avif" srcset="/media/capa-360.avif 360w, /media/capa-720.avif 720w" sizes="(min-width: 48em) 33vw, 100vw" alt="Fachada da prefeitura" width="720" height="480" loading="lazy"></picture>
```

Regras:

- `alt` é obrigatório; `Alt::new` recusa vazio e `Alt::decorative()` é a declaração explícita.
- `width` e `height` são obrigatórios e nunca zero (`0` satura para `1`).
- `responsive` só emite `srcset` **e** `sizes` quando os dois têm conteúdo.
- `SrcSet` ordena por largura, deduplica e descarta `src` inválido.
- `lazy()` é atalho para `loading="lazy"`; `fetchpriority(FetchPriority::High)` para a imagem LCP.
- `crossorigin(CrossOrigin)` e `referrerpolicy(ReferrerPolicy)` são tipos fechados; use-os para
  imagem servida por CDN/storage em outra origem, sem `referrerpolicy` legado ou string livre.
- `img` só é aceito dentro de `picture`; o builder evita repetir a ordem dos atributos.

## `picture`

```rust
use html_auy::{
    Alt, HeightPx, ImageFormat, Img, Media, Picture, Sizes, Source, Src, SrcSet, Variant, WidthPx,
};

struct ImageFile { src: &'static str, width: u32 }

impl Variant for ImageFile {
    fn src(&self) -> &str { self.src }
    fn width(&self) -> u32 { self.width }
}

let avif = [
    ImageFile { src: "/media/capa-360.avif", width: 360 },
    ImageFile { src: "/media/capa-720.avif", width: 720 },
];
let webp = [
    ImageFile { src: "/media/capa-360.webp", width: 360 },
    ImageFile { src: "/media/capa-720.webp", width: 720 },
];
let sizes = Sizes::new("(min-width: 48em) 33vw, 100vw");

let fallback = Img::new(
    Src::parse("/media/capa.jpg").expect("asset"),
    Alt::new("Fachada da prefeitura"),
    WidthPx::new(720),
    HeightPx::new(480),
);

let picture = Picture::new(fallback)
    .source(
        Source::new(SrcSet::from_variants(&avif), sizes)
            .expect("srcset e sizes")
            .format(ImageFormat::Avif),
    )
    .source(
        Source::new(SrcSet::from_variants(&webp), sizes)
            .expect("srcset e sizes")
            .format(ImageFormat::WebP)
            .media(Media::new("(min-width: 40em)")),
    );

let markup = picture.render();
```

Saída (trecho): `<source srcset="…" sizes="…" type="image/avif">`.


- A ordem dos `Source` é a ordem de avaliação; preserve a intenção.
- `Img` é o fallback obrigatório e o último filho.
- `Source::new` devolve `None` se `srcset` ou `sizes` estiverem vazios.
- `format(ImageFormat)` e `mime(Mime)` escrevem `type=` a partir de valores tipados; `AttrVal`
  não é necessário. Para áudio, use `AudioFormat::{Opus, Mp4Aac}` com `mime()` em `<source type>`.
- `Variant::format()` é opcional: `Source::variant_format(&variant)` só emite `type=` quando a
  variante declara `ImageFormat`; as implementações existentes de `Variant` não mudam.


```rust
use html_auy::{AudioFormat, Mime};

assert_eq!(AudioFormat::Opus.mime(), Mime::OPUS);
assert_eq!(AudioFormat::Mp4Aac.mime(), Mime::MP4_AAC);
```

`Mime::new` aceita apenas a allowlist (`image/*`, `audio/opus`, `audio/mp4`, `audio/mpeg`,
`audio/ogg`, `video/mp4`, `video/webm`, `font/woff2`): `text/html` não constrói. Use
`Mime::VIDEO_MP4`, `Mime::VIDEO_WEBM`, `Mime::AUDIO_MPEG` e `Mime::AUDIO_OGG` para fontes de
mídia. `source type=(AudioFormat::Opus.mime())` também funciona no `html!`.

## Vídeo

```rust
use html_auy::{HeightPx, Lang, MediaPreload, Src, Text, Track, Video, WidthPx};

let captions = Track::captions(
    Src::parse("/media/aula.vtt").expect("legenda"),
    Text::msg(M::CaptionsPt),
);

let video = Video::new(
    Src::parse("/media/aula.mp4").expect("vídeo"),
    captions,
)
.poster(Src::parse("/media/aula.jpg").expect("poster"))
.preload(MediaPreload::Metadata)
.dimensions(WidthPx::new(1280), HeightPx::new(720))
.track(Track::subtitles(
    Src::parse("/media/aula-en.vtt").expect("legenda"),
    Text::msg(M::CaptionsEn),
    Lang::parse("en").expect("idioma"),
))
.track(Track::descriptions(
    Src::parse("/media/aula-ad.vtt").expect("audiodescrição"),
    Text::msg(M::AudioDescription),
))
.fallback(Text::msg(M::VideoFallback));

let markup = video.render();
```

- `Video::new` exige uma faixa `captions`; sem ela, não compila (WCAG 1.2.2).
- `controls` é `true` por padrão; desligue só com controles próprios acessíveis.
- `dimensions` exige as duas dimensões para evitar layout shift.
- `preload`, `poster`, `muted`, `looping`, `playsinline` e `crossorigin` são builders explícitos.
- `Track::subtitles` exige `Lang` (o `srclang`); `Track::captions` não.
- `Track::descriptions` é a audiodescrição (WCAG 1.2.3/1.2.5); `chapters`/`metadata` entram por `Track::new` ou `.track`.
- Sem faixa `descriptions`, use `Video::transcript(Transcript::new(…))` como alternativa de 1.2.3.
- Para mais de um formato, use `Video::from_sources(vec![MediaSource::new(src, Mime::VIDEO_WEBM), …], captions)`:
  as `<source>` saem na ordem declarada, antes das faixas, e o `<video>` não recebe `src` (invariante
  `media_source_xor_src`). Lista vazia devolve `None`.

```rust
use html_auy::{MediaSource, Mime, Src, Text, Track, Video};

let captions = Track::captions(Src::parse("/media/aula.vtt").expect("legenda"), Text::msg(M::CaptionsPt));
let video = Video::from_sources(
    vec![
        MediaSource::new(Src::parse("/media/aula.webm").expect("webm"), Mime::VIDEO_WEBM),
        MediaSource::new(Src::parse("/media/aula.mp4").expect("mp4"), Mime::VIDEO_MP4),
    ],
    captions,
).expect("há fontes").crossorigin(html_auy::CrossOrigin::Anonymous);
let markup = video.render();
```

`MediaSource::media(Media)` acrescenta a condição de mídia (`media="(min-width: …)"`) quando
necessário; o tipo `Mime` impede `text/html` em `type`.

## Áudio

```rust
use html_auy::{Audio, Href, LUrl, MediaPreload, Src, Text, Transcript};

let transcript = Transcript::new(
    Href::internal(LUrl::new("/media/podcast-transcricao").expect("rota")),
    Text::msg(M::Transcript),
);

let audio = Audio::new(Src::parse("/media/podcast.mp3").expect("áudio"), transcript)
    .preload(MediaPreload::Metadata)
    .fallback(Text::msg(M::AudioFallback));

let markup = audio.render();
```

Áudio aceita faixas (`Track`), mas não as exige. **`Track::captions` não substitui a
transcrição exigida por 1.2.1**: áudio não tem área visual para legenda. `Audio::transcript` envolve
o player em `<figure><audio>…</audio><figcaption><a>…</a></figcaption></figure>`.

Para múltiplos formatos, use `Audio::from_sources(vec![MediaSource::new(src, Mime::AUDIO_OGG), …], transcript)`;
`crossorigin(CrossOrigin)` vale para o áudio em CDN/storage de outra origem.

## `preload` de mídia

Quando a imagem LCP é conhecida, declare o hint com **as mesmas instâncias** de `SrcSet` e `Sizes`
usadas no `<img>`:

```rust
use html_auy::{Hint, Preload, Src};

// Recorte: `srcset` e `sizes` são as mesmas instâncias usadas no <img>.
let hint = Hint::ImagePreload(
    Preload::image(Src::parse("/media/capa.avif").expect("imagem"))
        .responsive(srcset.clone(), sizes),
);
```

`ImagePreload::responsive` só emite `imagesrcset`/`imagesizes` quando ambos têm conteúdo; sem isso o
navegador baixa a imagem duas vezes. Para fonte, `Preload::font` já emite `type` e `crossorigin`.

## Mídia não é `Asset`

| Coisa | Tipo | Onde entra |
|---|---|---|
| imagem de conteúdo | `Img`/`Picture`/`Src` | view |
| vídeo/áudio | `Video`/`Audio`/`MediaSource`/`Track` | view |
| CSS/JS do build | `Asset` | `ShellData`/`View` |
| arquivo do usuário | URL/dado do consumidor | `Src`/`MediaPath` |

`Asset` é para `<link>`/`<script>`; mídia de conteúdo carrega dados e não tem hash de build.

## Acessibilidade

| Requisito | Mecanismo |
|---|---|
| alternativa textual | `Alt` obrigatório |
| imagem decorativa | `Alt::decorative()` explícito |
| dimensões (CLS) | `WidthPx`/`HeightPx` obrigatórios |
| legendas de vídeo | `Video::new(src, Track::captions(…))` |
| idioma de legenda | `Track::subtitles(…, Lang)` |
| audiodescrição de vídeo | `Track::descriptions(…)` (1.2.3/1.2.5) |
| transcrição de áudio/vídeo | `Audio::transcript(Transcript::new(…))` / `Video::transcript(Transcript::new(…))` |
| controles nativos | `controls` por padrão |
| fallback sem suporte | `.fallback(Text)` |

O crate não mede contraste, tamanho de alvo ou legibilidade da imagem; isso continua no gate do
consumidor.

## Erros comuns

| Sintoma | Correção |
|---|---|
| `img exige alt` | `Alt::new("…")` ou `Alt::decorative()` |
| `img exige width/height` | `WidthPx::new(…)` + `HeightPx::new(…)` |
| `srcset` não aparece | `Sizes` vazio/inválido ou `SrcSet` vazio |
| `source` não aparece | `Source::new` devolveu `None`; faltou `srcset`/`sizes` |
| `video exige captions` | `Video::new(src, Track::captions(…))` |
| `Video::from_sources` devolve `None` | informe ao menos um `MediaSource` |
| `Mime::new("text/html")` devolve `None` | use um `Mime` da allowlist fechada (ex.: `Mime::VIDEO_MP4`) |
| legenda sem idioma | use `Track::subtitles(…, Lang)` |
| imagem baixa duas vezes | reutilize as mesmas instâncias no `ImagePreload` |

---

[← Formulários](06-formularios.md) · [Índice](README.md) · [Próximo →](08-shell-assets-e-tema.md)
