[← Mídia](07-midia.md) · [Índice](README.md) · [Próximo →](09-conteudo-dinamico.md)

# 08 — Shell, assets e tema

**Em uma frase.** `Page` é o documento; `ShellData` são os dados que só o documento conhece;
`Assets` é a lista ordenada de CSS/JS; classes e `data-*` do `<html>`/`<body>` são atributos de
root, não markup livre.

## `ShellData`: o que o documento sabe

```rust
let data = ShellData::new(
    Text::msg(M::Title),   // <title>, obrigatório
    Text::msg(M::Heading), // <h1>, obrigatório
    lang,                  // Lang, obrigatório
)
.description(Text::msg(M::Description))
.robots([RobotsDirective::NoIndex, RobotsDirective::NoFollow].into_iter().collect())
.pwa(Pwa::new(
    ColorValue::new("#3366cc").expect("cor light"),
    ColorValue::new("#101010").expect("cor dark"),
))
.canonical(ExternalUrl::parse("https://example.org/noticias").expect("URL"))
.skip(Text::msg(M::Skip));
```

| Builder | Efeito |
|---|---|
| `new(title, heading, lang)` | documento mínimo |
| `.skip(Text)` | skip link para `#main`; primeiro focável |
| `.help(Markup)` | bloco de ajuda fixo entre header e `<main>` (WCAG 3.2.6) |
| `.description(Text)` | `<meta name="description">` |
| `.robots(Robots)` | `<meta name="robots">` com diretivas em ordem canônica, após `description` |
| `.pwa(Pwa)` | dois `theme-color` (light/dark) e `apple-mobile-web-app-capable` |
| `.canonical(ExternalUrl)` | `<link rel="canonical">` e `og:url` |
| `.manifest(LUrl)` | `<link rel="manifest">` |
| `.dir(Dir)` | `dir` do `<html>` |
| `.schemas(impl IntoIterator<Item = JsonLd>)` / `.schema(JsonLd)` | JSON-LD no fim do `<head>` (acrescenta; `replace_schemas` substitui) |
| `.alternates(impl IntoIterator<Item = Alternate>)` | `link rel="alternate"` (acrescenta; `replace_alternates` substitui) |
| `.open_graph(OpenGraph)` | `og:*` derivado do documento |
| `.hints(impl IntoIterator<Item = Hint>)` / `.hint(Hint)` | resource hints, deduplicados (acrescenta; `replace_hints` substitui) |
| `.htmx_config(HtmxConfig)` | meta de configuração segura do htmx |
| `.assets(Assets)` | assets do documento, somados aos da view (acrescenta; `replace_assets` substitui) |
| `.html_attributes(RootAttributes)` | classe/`data-*` do `<html>` |
| `.body_attributes(RootAttributes)` | classe/`data-*` do `<body>` |
| `.regions(Regions)` | header/breadcrumb/aside/footer |
| `.noscript(Text)` | fallback sem JS, no início do `<body>` |

`hints`/`hint` **acrescentam** e deduplicam; `schemas`, `alternates` e `assets` também
acrescentam (os métodos `replace_*` substituem); `regions` substitui o valor anterior.

## `View`: o miolo e o que ele exige

```rust
let view = View::new(html! {
    section { h2 { M::Title } … }
})
.modal(html! { dialog aria_label=(Label::text(M::Modal)) { … } })
.asset(Asset::script("/assets/home.js").expect("asset"));
```

| Método | Efeito |
|---|---|
| `View::new(main)` | conteúdo do `<main>` |
| `.modal(Markup)` | modal emitido depois do footer, na ordem |
| `.asset(Asset)` | asset exigido pela tela; deduplica |
| `.merge(other)` | soma modais/assets; o `main` de `self` vence |

Os assets do `View` entram **depois** dos assets do `ShellData`, na ordem declarada; duplicata não
move posição.

## Ordem do documento

`Page::new(&data, view)` emite, nesta sequência:

```text
<!DOCTYPE html>
<html lang="…" [dir] [class] [data-*]>
  <head>
    charset → viewport → title → description → robots → theme-color light → theme-color dark
    → apple-mobile-web-app-capable → og:* → canonical → manifest → alternates
    → hints → htmx-config → assets → JSON-LD
  </head>
  <body [class] [data-*]>
    skip link → role=status → noscript → header → help → before_main
    → main#main[h1 + view] → after_main → footer → modals
  </body>
</html>
```

Consequências:

- `Page` sempre emite **um** `<h1>`; não escreva outro na view.
- `<main id="main" tabindex="-1">` é do shell; a view começa no seu conteúdo.
- O `<div id="status" role="status" aria-atomic="true">` é sempre emitido, vazio; é a região viva persistente. Use `ShellData::status_id(Id)` quando o consumidor precisar mover o alvo sem duplicar `id="status"`.
- `noscript` fica depois do status e antes do header; o skip link continua sendo o primeiro focável.
- `help` fica depois do header e antes do `before_main`; o consumidor decide o conteúdo.
- Modais ficam no fim do `<body>`, fora do `<main>`.

`robots` usa `RobotsDirective::{Index, NoIndex, Follow, NoFollow, NoArchive}`: `parse` recusa
diretiva inválida e `Robots` resolve pares contraditórios pela última declaração. A emissão é
canônica (`noindex, nofollow`), independente da ordem de entrada. `Pwa` leva duas `ColorValue`
validadas; o manifesto (`theme_color`, `background_color`, ícones com `IconPurpose`) e o registro
do `ServiceWorker` em `/sw.js` são do consumidor. O crate não gera JS; declara
`<link rel="icon">` e `<link rel="search">` via `ShellData::icon`/`SearchLink`.
`delivery.pwa` segue bloqueado no FRAMEWORK enquanto não houver affordance de instalação tipada.

## Assets

```rust
use html_auy::prelude::*;
use html_auy::Media;

let assets: Assets = [
    Asset::style("/assets/app.css"),
    Asset::style_media("/assets/print.css", Media::print()),
    Asset::script("/assets/app.js"),
    Asset::classic_script("/assets/legacy.js"),
].into_iter().collect();
```

O `collect` aceita `Option<Asset>`: um caminho inválido vira `None` e não interrompe a composição
dos demais. Se quiser tratar o erro, use `Asset::style(…)?` antes de inserir.

| Construtor | Emite |
|---|---|
| `Asset::style("/…")` | `<link rel="stylesheet" href="/…">` |
| `Asset::style_media("/…", Media)` | o mesmo, com `media` (vazio ⇒ `None`) |
| `Asset::script("/…")` | `<script type="module" defer src="/…"></script>` |
| `Asset::classic_script("/…")` | `<script defer src="/…"></script>` |
| `Asset::external_style("https://…", Integrity, CrossOrigin)` | CDN externo; SRI e CORS obrigatórios |
| `Asset::external_script("https://…", Integrity, CrossOrigin)` | módulo externo; SRI e CORS obrigatórios |
| `Asset::external_classic_script("https://…", Integrity, CrossOrigin)` | clássico externo; SRI e CORS obrigatórios |

- A ordem é a de declaração; **não** há inferência “CSS antes de JS”. Se a cascata precisa dessa
  ordem, declare nessa ordem.
- `Assets` deduplica por `(tipo, href, media, módulo, integrity, crossorigin)`; repetir não move a posição.
- `View::asset` e `ShellData::assets` seguem a mesma regra; o shell vem primeiro.
- O caminho interno precisa começar com `/`; `http(s)` só entra pelos construtores `external_*`.
- O caminho é `&'static str`: um nome com hash de build deve virar constante Rust no build do
  consumidor, não uma `String` de runtime.
- `Asset` carrega `integrity` e `crossorigin` como valores tipados. Os construtores `external_*` exigem os dois; `with_integrity` permite opt-in em asset da própria origem.
- O digest é calculado no build do consumidor, sobre os bytes finais. O hash no nome do arquivo não serve como `integrity`.
- Até existir `auy gen`, `SRI_FROM_BUILD` é uma constante gerada no build e **versionada com o
  artefato**: um digest desatualizado falha no navegador em runtime, não na compilação. Não há
  promessa de que nada é escrito à mão nesse interim.

### CDN e scripts clássicos

```rust
let sri = Integrity::parse(SRI_FROM_BUILD).expect("SRI gerado no build");
let assets: Assets = [
    Asset::external_style("https://cdn.example/reset.css", sri, CrossOrigin::Anonymous).expect("cdn"),
    Asset::external_classic_script("https://cdn.example/bootstrap.bundle.js", sri, CrossOrigin::Anonymous).expect("cdn"),
    Asset::script("/assets/app.js").expect("app"),
].into_iter().collect();
```

O uso é explícito para não esconder dependência externa. A CSP precisa allowlistar a origem
(`style-src`/`script-src`), e o navegador só verifica SRI em recurso CORS — por isso `crossorigin`
acompanha `integrity`. Com `CrossOrigin::UseCredentials`, a origem remota precisa responder com
origem explícita e `Access-Control-Allow-Credentials: true`; `Access-Control-Allow-Origin: *`
faz o navegador rejeitar a resposta credencialada e o SRI nunca é verificado. Prefira
`CrossOrigin::Anonymous` quando a CDN é pública. Não há `latest`/URL mágica no crate.

## Atributos do root

```rust
use html_auy::prelude::*;
use html_auy::{DataAttr, RootAttributes};

let html_attrs = RootAttributes::new().class(Class::new("dark"));
let body_attrs = RootAttributes::new()
    .class(Class::new("app"))
    .data(DataAttr::new("data-bs-theme", "dark").expect("nome válido"));

let data = ShellData::new(title, heading, lang)
    .html_attributes(html_attrs)
    .body_attributes(body_attrs);
```

- `RootAttributes` aceita **classe** e **`data-*`**; nada de atributo arbitrário.
- A ordem é classe e depois os `data-*` na ordem de inserção; `data-*` com o mesmo nome é
  substituído.
- `DataAttr::new` exige `data-` + segmentos `[a-z0-9]` separados por `-`; `data-bs-theme` é válido,
  `data-BS-theme` não.
- O valor de `DataAttr` é `&'static str` e é escapado. Para um valor dinâmico, mapeie-o para um
  conjunto finito de constantes (`dark`/`light`, por exemplo) antes de construir; não invente nome
  de atributo em runtime.
- Exemplos: Tailwind `class="dark"`, Bootstrap `data-bs-theme="dark"`, tema próprio
  `data-theme="high-contrast"`.

## Tema é dado do consumidor

O crate **não emite CSS**, não resolve tokens e não conhece `theme.css`. O padrão é:

- tokens de design no consumidor (`tokens.css` ou dados);
- classes semânticas via `ClassToken`/`Tone`;
- o `<link>` do CSS entra em `Assets`;
- o estado do tema entra em `RootAttributes` (`class="dark"`, `data-theme="…"`);
- contraste e paleta são validados no consumidor.

Isso mantém o `Page` determinístico: o mesmo `ShellData` gera os mesmos bytes.

## Regiões

```rust
use html_auy::prelude::*;

let regions = Regions::new()
    .header(html! {
        header {
            nav aria_label=(Label::text(M::MainNav)) {
                a href="/" aria_current="page" { M::Home }
            }
        }
    })
    .before_main(html! {
        nav aria_label=(Label::text(M::Breadcrumb)) { … }
    })
    .after_main(html! { aside aria_label=(Label::text(M::Related)) { … } })
    .footer(html! { footer { … } });
```

Os campos públicos continuam disponíveis para composição incremental; o builder só evita mutação
manual.

- Slot vazio não emite nada; não preencha “quase” para segurar espaço.
- `header`/`footer`/`aside`/`nav` são regiões; a ordem do DOM é a ordem visual.
- Com dois ou mais `nav`/`aside`, cada um precisa de nome acessível (`audit`).

## Metadados e hints

```rust
let data = ShellData::new(title, heading, lang)
    .description(Text::msg(M::Description))
    .canonical(canonical)
    .alternates(vec![
        Alternate::new(Lang::parse("en").expect("lang"), english_url),
        Alternate::x_default(default_url),
    ])
    .open_graph(
        OpenGraph::new()
            .kind(OpenGraphKind::Article)
            .image(og_image),
    )
    .hints(vec![
        Hint::Preconnect(ExternalUrl::parse("https://cdn.example").expect("URL")),
        Hint::Preload(Preload::font(Src::parse("/assets/font.woff2").expect("fonte"))),
        Hint::ModulePreload(Src::parse("/assets/app.js").expect("módulo")),
    ]);
```

- `OpenGraph` só emite tags se você chamar `.open_graph`; `title`, `description` e `canonical` são
  reaproveitados. `og:image` é declarado.
- `alternates` e `canonical` usam `ExternalUrl`, não caminho interno.
- `hints` são ordenados por espécie na saída (`preconnect`, `dns-prefetch`, `preload`,
  `modulepreload`, `prefetch`), independentemente da ordem do vetor.
- `Preload::font` já inclui `type="font/woff2"` e `crossorigin="anonymous"`.
- O orçamento de `<head>` é do projeto; o crate não corta nem reordena o que você declarou além da
  sequência fixa acima.

## htmx

O crate não emite `hx-*`. Se você vendoriza htmx, ligue só a configuração segura:

```rust
let data = ShellData::new(title, heading, lang)
    .htmx_config(HtmxConfig::safe());
```

Isso emite `<meta name="htmx-config">` antes dos assets, com `allowEval:false`,
`allowScriptTags:false`, `selfRequestsOnly:true`, `historyCacheSize:0` e `timeout:10000`. O
`<script src>` do htmx continua sendo um `Asset`; o comportamento de swap é do seu adaptador
(veja [HTTP e integrações](12-http-e-integracoes.md)).

## Limites que valem saber

- `Page` não carrega status HTTP nem cabeçalhos.
- `Page` não aceita atributos no `<main>`; o id `main` e `tabindex="-1"` são fixos.
- `Form::open` não aceita classe; envolva o formulário.
- `Asset` é `&'static str`; não há asset com nome gerado em runtime.
- `style=` inline é permitido, mas `audit` sinaliza e a CSP muda. Prefira `Class`.
- O crate não injeta CSS, não resolve tema e não mede contraste.

---

[← Mídia](07-midia.md) · [Índice](README.md) · [Próximo →](09-conteudo-dinamico.md)
