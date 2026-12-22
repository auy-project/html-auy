[← Exemplo completo: portal governamental](18-exemplo-portal.md) · [Índice](README.md)

# 99 — Referência rápida

**Uma página para consultar assinatura, construção e limite.** Para explicação, siga os links.

## Importações

```rust
use html_auy::{
    html, Accept, Action, Alt, Asset, Assets, AttrVal, Audio, AudioFormat, Autocapitalize, Autocomplete,
    Autocorrect, Class, ClassList, ClassToken, ChoiceOption, ColorValue, CrossOrigin, CsrfToken, DataAttr,
    Date, DateTimeValue, Dir, EnterKeyHint, ExternalUrl, Field, FieldName, FieldState, Form, Fragment,
    HeightPx, Href, IconPurpose, IconSize, Id, Img, ImageFormat, InputMode, InputType, Integrity,
    JsonGraph, JsonLd, Label, Lang, LUrl, Markup, Media, MediaSource, Method, Mime, Msg, Offset, Page,
    Partial, Picture, Pwa, PwaIcon, ReferrerPolicy, Regions, Render, RequestClass, Robots, RobotsDirective,
    RootAttributes, SelectOption, ServiceWorker, ShellData, Sizes, Src, SrcSet, SubmitKey, Swap, Text,
    Timestamp, TimestampParts, Tone, Track, Transcript, UploadMethod, Variant, View, Video, WidthPx,
    HtmxConfig, OpenGraph, OpenGraphKind, Hint, Preload,
};
```

Para o dia a dia, `use html_auy::prelude::*` reúne `html`, `Page`, `ShellData`, `View`, `Text`,
`Msg` (trait e derive), `Date`, `Timestamp`, `Href`, `LUrl`, `Lang`, `Dir`, `Markup`, `Asset`, `Assets`,
`Class`, `Regions`, `Alt`, `ExternalUrl`, `Label`, `JsonLd`, `JsonGraph`, `WidthPx`, `HeightPx`,
`Offset` e `Render`. O prelude não altera nenhuma regra; é só import.

## Página mínima

```rust
use html_auy::prelude::*;

#[derive(Clone, Copy, Msg)]
enum M {
    #[msg("Início")]
    Title,
    #[msg("Bem-vindo")]
    Heading,
    #[msg("Olá")]
    Welcome,
    #[msg("Pular para o conteúdo")]
    Skip,
}

let data = ShellData::new(
    Text::msg(M::Title),
    Text::msg(M::Heading),
    Lang::parse("pt-BR").expect("lang"),
).skip(Text::msg(M::Skip));

let view = View::new(html! {
    p { M::Welcome }
});

let page = Page::new(&data, view);
let html = page.markup().as_str();
```

`Page` emite `<!DOCTYPE html>`, `<html>`, `<head>`, `<body>` e `<main>`; sempre um `<h1>`.

## Macro

| Construção | Sintaxe |
|---|---|
| elemento | `div { … }` |
| vazio | `br;` / `picture { img …; }` |
| mensagem | `p { M::Title }` |
| texto dinâmico | `p { Text::new(&s) }` |
| markup | `div { (markup) }` |
| atributo literal | `type="button"` |
| rota literal validada | `href="/noticias"` / `src="/media/a.png"` |
| atributo tipado | `href=(Href::internal(url))` |
| composição explícita | `Markup::concat([a, b])` |
| opcional | `id?=(Option<Id>)` |
| booleano | `disabled=(true)` |
| classe | `class="a b"` / `class=(Class)` |
| dado | `data_kind="news"` |
| ARIA | `aria_label=(Label::text(M::X))` |
| condicional | `@if c { … } @else { … }` |
| loop | `for item in &items { … }` |
| componente | `(form)` / `(field)` (ambos são `Markup`) |

Não existem `@match`, `@let`, template runtime, `on*`, `<style>` nem `<form>` em `html!`.

## Valores

| Necessidade | Construção |
|---|---|
| texto | `Text::new(&s)` / `Text::msg(M)` |
| atributo | `AttrVal::new(&s)` |
| rota | `LUrl::new("/x")` / `LUrl::with_segments("/x", &["a b"])` |
| link | `Href::internal(LUrl)` / `fragment` / `external` / `mailto` / `tel` |
| URL externa | `ExternalUrl::parse("https://…")` |
| mídia | `Src::parse("/x")` / `Src::media(&obj)` / `Src::asset(&asset)` |
| `srcset` | `SrcSet::from_variants(&variants)` |
| `sizes` | `Sizes::new("(min-width: 48em) 50vw, 100vw")` |
| alt | `Alt::new("…")` / `Alt::decorative()` |
| dimensões | `WidthPx::new(720)` / `HeightPx::new(480)` |
| data | `Date::new(2026, 11, 5).expect(…)` / `Date::parse("2026-11-05")?` |
| instante | `Timestamp::parse_rfc3339("2026-11-05T09:00:00-03:00")?` / `Timestamp::new(unix, offset)` |
| idioma | `Lang::parse("pt-BR")` |
| classes | `Class::of(&[MeuToken::X])` / `Class::new("a b")` |
| classe dinâmica | `ClassList::try_new(tokens)?` |
| id | `Id::new("x")` / `Id::try_new("x")?` |
| campo | `FieldName::new("nome")` |
| SRI | `Integrity::parse("sha384-…")?` |
| autocomplete | `Autocomplete::parse("email")?` |
| OTP / teclado | `InputMode::Numeric` · `EnterKeyHint::Done` · `Autocapitalize::None` · `Autocorrect::Off` |
| JSON-LD | `JsonLd::try_graph(&graph)` |

## Formulários

```rust
let action = Action::new(LUrl::new("/x").expect("rota"));
let token = CsrfToken::new(csrf).expect("csrf");
let form = Form::open(&action, Method::Post(token), children);
let upload = Form::upload(&action, UploadMethod::Post(token), children);

let state = FieldState::new(AttrVal::new(&value))
    .required(true)
    .autocomplete(Autocomplete::parse("one-time-code").expect("token"))
    .inputmode(InputMode::Numeric)
    .enterkeyhint(EnterKeyHint::Done)
    .spellcheck(false)
    .autocapitalize(Autocapitalize::None)
    .autocorrect(Autocorrect::Off)
    .autofocus(true)
    .help(Text::msg(M::Help))
    .error(Text::msg(M::Error));

let field = Field::text(FieldName::new("nome"), M::Name, &state);
```

| Método | Retorno |
|---|---|
| `Form::open` / `open_with_class` / `open_with_submit` | `Markup` |
| `Form::upload` / `upload_with_class` / `upload_with_submit` | `Markup` multipart |
| `Method::{Get, Post, Put, Patch, Delete}` | `Method` |
| `UploadMethod::{Post, Put, Patch}` / `UploadMethod::new(Method)` | upload sem GET/DELETE |
| `Field::text/input/textarea/file/checkbox` | `Markup` |
| `Field::select` | `Option<Markup>` |
| `Field::checkbox_group/radio_group` | `Option<Markup>` |
| `InputType` | 12 tipos nativos; `ColorValue`/`RangeValue` cobrem `color`/`range` |

`Field` deriva `f-<nome>`, `label for`, `aria-describedby`, `aria-invalid`, `required`; `password`
suprime `value` no HTML. `FieldState` também emite `inputmode`, `enterkeyhint`, `spellcheck`,
`autocapitalize`, `autocorrect` e `autofocus` tipados. `select` usa `SelectOption::selected`;
grupos usam `ChoiceOption`.

## Mídia

```rust
let img = Img::new(src, Alt::new("…"), WidthPx::new(720), HeightPx::new(480))
    .responsive(srcset, sizes)
    .lazy();
let markup = Picture::new(img).render();

let video = Video::new(src, Track::captions(vtt, Text::msg(M::Captions)))
    .track(Track::descriptions(ad_vtt, Text::msg(M::AudioDescription)))
    .poster(poster)
    .dimensions(WidthPx::new(1280), HeightPx::new(720));

let audio = Audio::new(
    src,
    Transcript::new(
        Href::internal(LUrl::new("/transcricao").expect("rota")),
        Text::msg(M::Transcript),
    ),
);

let video_multi = Video::from_sources(
    vec![
        MediaSource::new(src_webm, Mime::VIDEO_WEBM),
        MediaSource::new(src_mp4, Mime::VIDEO_MP4),
    ],
    Track::captions(vtt, Text::msg(M::Captions)),
)?.crossorigin(CrossOrigin::Anonymous);
```

`Picture::new(fallback).source(Source::new(srcset, sizes)?)`;
`Track::subtitles(vtt, Text, Lang)`; `Video::transcript(Transcript)` é a alternativa de 1.2.3
quando não há `descriptions`. `Img::crossorigin/referrerpolicy` e `Video`/`Audio::crossorigin`
são tipos fechados; `Mime` inclui `video/mp4`, `video/webm`, `audio/mpeg` e `audio/ogg`.

## Shell e assets

```rust
let assets: Assets = [
    Asset::style("/assets/app.css"),
    Asset::script("/assets/app.js"),
].into_iter().collect();

let data = ShellData::new(title, heading, lang)
    .assets(assets)
    .html_attributes(RootAttributes::new().class(Class::new("dark")))
    .body_attributes(RootAttributes::new().data(
        DataAttr::new("data-bs-theme", "dark").expect("attr"),
    ))
    .robots([RobotsDirective::NoIndex, RobotsDirective::NoFollow].into_iter().collect())
    .pwa(Pwa::new(
        ColorValue::new("#3366cc").expect("cor light"),
        ColorValue::new("#101010").expect("cor dark"),
    ))
    .regions(regions);
```

| Asset | Emissão |
|---|---|
| `style` / `style_media` | `<link rel="stylesheet">` |
| `script` / `classic_script` | `<script defer>` (module ou clássico) |
| `external_*` | CDN `http(s)` com `Integrity` + `CrossOrigin` obrigatórios |

`.robots(Robots)` emite `noindex, nofollow` em ordem canônica após `description`; diretiva inválida
não constrói. `.pwa(Pwa)` emite dois `theme-color` (light, dark) e `apple-mobile-web-app-capable`.
Ícones, manifesto e `/sw.js` (`ServiceWorker`) são dados do consumidor; o crate não gera JS.

Ordem = declaração; dedupe sem mover. `Assets::extend_options([Option<Asset>])` compõe sem
interromper no `None`. `View::asset` entra depois do shell.

## `Page` / `View`

| Método | Efeito |
|---|---|
| `View::new(main)` | `<main>` |
| `.with_own_heading()` | o `Page` suprime o `h1` do shell (a view contém o único `h1`) |
| `.owns_heading()` | consulta a posse do `h1` |
| `.modal(Markup)` | depois do footer |
| `.asset(Asset)` | asset da view |
| `.merge(other)` | soma; `main` de `self` vence |
| `ShellData::main_id(Id)` | move o alvo do skip link e o `id` do `<main>` |
| `ShellData::status_id(Id)` | move o `id` da região viva `role="status"` (padrão `status`) |
| `ShellData::body_assets(Assets)` | assets depois de modais, antes de `</body>` |
| `Page::new(&data, view)` | documento |
| `.markup()` | `&Markup` |
| `.into_markup()` | consome |

## Resposta parcial

| Método | Efeito |
|---|---|
| `Partial::new(main)` | substitui alvo |
| `Partial::keep_main()` | só updates |
| `.update(Id, Swap, Markup)` | ordem de aplicação |
| `.focus(Id)` | foco pós-swap |
| `.select(Id)` / `.reselect(Id)` | seleção |
| `.select_oob(Vec<Id>)` | OOB |

`Swap`: `Inner`, `Outer`, `BeforeBegin`, `AfterBegin`, `BeforeEnd`, `AfterEnd`, `Delete`, `None`.
`RequestClass::vary()`: `""`, `HX-Request`, `HX-Request, HX-Target`, etc.

## Audit e testes

```rust
// features = ["audit"]
let findings = html_auy::audit::check(document.markup().as_str());
assert!(findings.is_empty(), "{findings:#?}");
```

Regras: `main_unique`, `single_h1`, `heading_levels_no_skips`, `ids_unique`, `autofocus_unique`,
`landmark_names_distinct`, `landmark_names_required`, `aria_current_unique_per_nav`, `aria_refs_resolve`,
`popover_target_resolves`, `no_content_derived_identifiers`, `no_inline_script`,
`no_style_attribute`, `no_event_handler`.

## Não existe

| Não existe | Consequência |
|---|---|
| `Markup::from(String)` | dado não vira HTML |
| `Raw`/`PreEscaped`/`\|safe` | bypass de escape é inexprimível |
| `Href::new(&str)` | URL arbitrária não constrói |
| `String` em `class`/`href` | use `Class`/`Href` |
| `on*` / `<style>` / script inline | comportamento é asset |
| `<form>` em `html!` | use `Form::open` |
| `<main>`/`head`/`body` em `html!` | use `Page` |
| template em runtime | view é função Rust |
| locale no crate | `Msg` é trait do consumidor |
| CSS/tema no crate | tokens são do consumidor |

---

[← Exemplo completo: portal governamental](18-exemplo-portal.md) · [Índice](README.md)
