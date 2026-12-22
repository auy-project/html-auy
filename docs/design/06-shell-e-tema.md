# 06 — Shell, tema e atualização em runtime

**Status: contrato.** Documento de design verificado por `./repo verify module=html-auy --strict`; o que depende de navegador real permanece `manual pendente`.


> **Em revisão:** [`19`](19-revisao-arquitetural.md) §4.2 propõe que **tema e `/theme.css` saiam do
> crate** (viram contrato do consumidor); do crate fica `Page` + `Class`/`data-*`. As §3–§7 abaixo
> passariam a ser documentação de consumidor, não de crate.

## 1. A base estrutural é impossível de contornar

O crate não conhece framework: nada de `http`, nada de `axum`. A base estrutural é um **tipo**, e os
elementos de documento (`html`, `head`, `body`, `main`, etc.) **não existem** no vocabulário do `html!`
(`only = "shell"` no spec); `h1` é a exceção deliberada para shells próprios, com `single_h1` no `audit`):

```rust
// html_auy::shell — sem dependência de framework, sem I/O, sem status HTTP
pub struct Page { markup: Markup }

impl Page {
    /// Único jeito de produzir `<html>`: recebe os dados e a `View` e envolve no shell.
    /// `ShellData` tem `title` e `heading` não opcionais por padrão; o `h1` também pode ser
    /// declarado pela view e o `audit` cobra `single_h1` na saída.
    pub fn new(data: &ShellData<'_>, view: View) -> Self { /* … */ }
    pub fn markup(&self) -> &Markup { &self.markup }
}

// ShellData é builder de DADOS: `ShellData::new(title, heading, lang)`, depois
// `.description(…)`, `.canonical(…)`, `.alternates(…)`, `.open_graph(…)`, `.hints(…)`, `.dir(…)`,
// `.schemas(…)`, `.assets(…)`, `.regions(…)`, `.skip(Text)`, `.help(Markup)` e `.noscript(Text)`.

// consumidor (6 linhas, o crate não participa):
impl IntoResponse for Responder {          // Responder { status, page: Page }
    fn into_response(self) -> Response { /* status + headers + page.markup() */ }
}
```

Consequências:

- Um handler **não consegue** devolver HTML sem passar pelo shell: `document`/`head`/`body`/`title`/
  `meta`/`link`/`script`/`noscript` **não compilam** em `html!` (`shell_only_elements`, escopo
  `block` — é erro de compilação, não convenção).
- `Page` carrega só o `Markup`; status, cabeçalhos e `ETag` são do adaptador HTTP do consumidor.
- Uma view de módulo devolve `Markup` do **miolo**. O shell emite os elementos `only = "shell"`
  (`html`, `head`, `body`, `title`, `meta`, `link`, `script`, `noscript`, `main`); `header` e
  `footer` chegam como `Markup` em `Regions`. Os slots `before_main`/`after_main` posicionam
  breadcrumb/aside no `<body>`, fora do `<main>`.
- `POST` que altera estado responde **`303 See Other`** com `Location`, sempre — sem isso o F5
  reenvia o formulário e o usuário não tem como saber se a operação aconteceu.

### Ordem fixa do `<head>`

`charset` → `viewport` → `title` → `meta name="description"` → `meta name="robots"` (opcional) →
`meta name="theme-color"` light → `meta name="theme-color"` dark → `meta name="apple-mobile-web-app-capable"`
(opcionais, quando `Pwa` é declarado) → Open Graph (`og:*`, opcional) →
`link rel="canonical"` → `link rel="manifest"` (opcional) → `link rel="alternate" hreflang` (opcional) → resource hints
(`preconnect` → `dns-prefetch` → `preload` → `modulepreload` → `prefetch`) → `link rel="stylesheet"`
(`app.css`, `/theme.css`) → `script type="module"` com `defer` → JSON-LD.

`robots` vem de `ShellData::robots(Robots)` e é emitido em ordem canônica; os dois `theme-color`
e o `apple-mobile-web-app-capable` vêm de `ShellData::pwa(Pwa)`, nessa ordem, com a cor light
antes da dark. Não existe enum de `meta.content`: description, robots e theme-color são campos
distintos do shell.

O `Page` emite essa sequência; cada bloco só aparece quando o dado existe. `canonical`, os
`hreflang` alternates e `og:url`/`og:image` são URLs absolutas (`ExternalUrl`): o Google exige
`hreflang` totalmente qualificado. Os hints vêm de `ShellData::hints`/`ShellData::hint` e são
deduplicados; `manifest` é emitido quando `ShellData::manifest(LUrl)` recebe um caminho interno
validado. Esses `link` são `only = "shell"` no spec, então não há escape pelo `html!`.

A ordem não é estilo: `charset` nas primeiras 1024 posições é detectado mais cedo. Assets seguem
**estritamente** a ordem declarada (CSS e scripts misturados, sem inferência); para evitar FOUC,
declare o CSS antes dos scripts. O **prefixo do `<head>`** (até o último `<script>` do head) tem
limite absoluto de **14 KB comprimidos**: acima disso o primeiro pacote TCP se divide e o ganho de
streaming se perde.

### O que o shell resolve (uma vez por request)

`ShellData` e `View` são montados pelo consumidor antes de renderizar:

| Dado | Onde entra | Uso |
|---|---|---|
| locale | `ShellData::new(…, lang)` | `lang` e `Msg` resolvido antes da view |
| direção | `ShellData::dir(Dir)` | `dir` do `<html>`; o crate não infere de `lang` |
| título e `h1` | `ShellData::new(title, heading, …)` | `<title>` e `<h1>` obrigatórios |
| SEO | `description`, `canonical`, `alternates`, `open_graph` | `<meta>`/`<link>` no `<head>` |
| JSON-LD | `schemas(impl IntoIterator<Item = JsonLd>)` / `schema(JsonLd)` | `<script type="application/ld+json">`; acrescenta, `replace_schemas` substitui |
| assets | `assets(Assets)` | CSS/JS na ordem declarada; acrescenta aos da view, `replace_assets` substitui |
| regiões | `regions(Regions)` | header, before-main, after-main, footer |
| root | `html_attributes`/`body_attributes` | classe e `data-*` validados |
| sem JS | `noscript(Text)` | fallback no início do `<body>` |
| main | `View::new(Markup)` | um único miolo |
| modais/assets da tela | `View::modal`/`View::asset` | depois do footer e do shell |

`RootAttributes` aceita `class` (ex.: `dark` do Tailwind) e `data-*` validados (ex.: `data-bs-theme`);
a ordem é classe e depois os `data-*` na ordem de declaração. O shell não aceita atributo arbitrário
no root.

Tema, cookies de a11y, manifesto de navegação, busca e registries de slots continuam no consumidor:
o crate não emite CSS, cookie nem cabeçalho HTTP.

`alternates` recebe `Alternate::new(Lang, ExternalUrl)` e `Alternate::x_default(ExternalUrl)`;
`open_graph` recebe `OpenGraph::new().kind(OpenGraphKind::Article).image(ExternalUrl)` e deriva
`title`/`description`/`url` do documento (tipo e imagem são declarados).

- **Slot não preenchido não emite nada** — nem placeholder, nem fallback silencioso, nem comentário.
  A região colapsa e o grid se resolve em CSS (mobile-first `fr` + `gap`); preencher "*quase*" um slot
  para segurar espaço é o caminho mais curto para `CLS` e para leitor de tela anunciando vazio.

### Gate que fecha o cerco (`layout-contract`)

Todo corpo renderizado tem: exatamente um `<main>`, um `<header>`, `<html lang>` válido, `<title>`
não vazio; nada de `<html>`/`<head>`/`<style>` dentro do `<main>`; `style=` inline é escape hatch auditado; nenhum `<script>` sem
`src` (exceto `application/ld+json`).

## 2. Precedência de layout

A resolução é uma cadeia de sobreposições, avaliada **uma vez** e em ordem fixa:

```
default → global → preset → URL (profile) → instance
```

Regras:

- O resultado é um conjunto **completo** de campos (sem `Option` vazando para a view).
- Valor inválido em qualquer camada é **ignorado** (a camada anterior vence). Nunca quebra a página.
- O token final é serializado em ordem canônica → o `ETag` do `/theme.css` só muda quando o valor muda.

## 3. Tema = dados, nunca CSS no banco

```toml
# settings.theme (jsonb, schema tipado)
[theme.tokens]
primary    = "oklch(0.55 0.14 250)"
surface    = "oklch(0.98 0.01 250)"
on_primary = "oklch(0.99 0 0)"
radius     = "0.5rem"
[theme.sections]
"home-hero"  = { background = "primary", text = "on_primary" }
"news-card"  = { accent = "primary" }
```

O que o schema **aceita**: escalas e tokens semânticos, valores `oklch()` validados. O que **não
aceita**: CSS, HTML, `style`, cor fora da paleta, unidade física.

## 4. O arquivo `/theme.css`

```
GET /theme.css              → 200 + ETag (sha256 do CSS canônico) | 304
Cache-Control: public, no-cache      # revalida sempre; 304 é barato
```

Conteúdo (ordem canônica, tokens em `BTreeMap`):

```css
:root{--tenant-primary:oklch(0.55 0.14 250);--tenant-surface:oklch(0.98 0.01 250);…}
[data-section="home-hero"]{--section-bg:var(--tenant-primary)}
[data-section="news-card"]{--card-accent:var(--tenant-primary)}
.tone-primary{background:var(--section-bg);color:var(--tenant-on-primary)}
```

Propriedades garantidas:

- **sem inline** → CSP intacto e página cacheável;
- se não há override, o `<link>` **não é emitido** (zero request extra);
- determinístico: dois tenants com o mesmo tema têm o mesmo `ETag`;
- `304` por revalidação, não por `immutable` (o tema muda sem deploy).

### 4.1 Contrato do CSS emitido

Vale para `app.css` e para `/theme.css` — os dois únicos arquivos de estilo do shell.

```css
@layer tokens, reset, base, components, utilities, a11y, print;
```

1. **Nada fora de camada.** Regra sem `@layer` vence qualquer camada; o lint do CSS gerado exige zero
   declarações fora de camada e zero `@import`.
2. **`a11y` antes de `print`, e ambas depois de `utilities`.** A camada de acessibilidade nunca é
   sobrescrita pelo tema do tenant; `print` pode, porque só existe em mídia de impressão.
3. **`@property` para todo token que tenha sintaxe possível**, sempre com `initial-value` — sem isso o
   token é string opaca (não anima, não valida, não herda com tipo). E o motivo é concreto: `var()`
   com valor inválido cai no **valor inicial**, não no herdado — sem `@property`, um token digitado
   errado vira preto silenciosamente em vez de erro no save.
4. **Cor canônica:** `oklch(L C H[ / A])`, sem notação ad hoc. `hex`, nome de cor, `hsl()`/`rgb()` são
   rejeitados no schema do tema.
5. **Unidade:** `rem`, `ch`, `%`, `fr`, `dvh`, `clamp()` com mínimo em `rem`. `px` só em `@media print`;
   unidade física nunca.
6. **No máximo dois `<link rel="stylesheet">` render-blocking** (`app.css` + `/theme.css` quando há
   override). Preload/prefetch só com `crossorigin` explícito.
7. **Padrões proibidos no CSS emitido:** `order` e `flex-direction: *-reverse` (a ordem visual deixa de
   ser a ordem do DOM — WCAG 1.3.2/2.4.3), `!important`, `display: contents` em elemento focável,
   `content-visibility: auto` sem `contain-intrinsic-size` (a altura colapsa e o CLS estoura),
   **`display: grid`/`flex` em `<table>`** e **`list-style: none` em `ul`/`ol`** — os dois destroem a
   semântica nativa (tabela deixa de ser tabela, lista deixa de ser lista) e não há `role` no
   vocabulário para repor o que se perdeu (D4).
8. **O contrato da camada `a11y` inclui as preferências do SO, não só `prefers-color-scheme`:** `:focus-visible`;
   `@media (prefers-contrast: more)`; `@media (forced-colors: active)` com `Canvas`/`CanvasText`/
   `ButtonText`/`LinkText`/`Highlight`; `@media (prefers-reduced-motion: reduce)`; `@media
   (prefers-reduced-transparency: reduce)` e `(prefers-reduced-data: reduce)`; `color-scheme` no
   `:root`; e regras de espaçamento de texto (1.4.12). Essa camada é a última de tela; o token do
   tenant não a sobrescreve.

## 5. Cor de elemento individual: identidade, não CSS

O elemento nunca recebe uma cor. Recebe um **nome**:

```rust
html! { section(data_section: SectionId::HomeHero) { … } }
html! { div(class: Class::of(&[Token::Card]), data_tone: Tone::Primary) { … } }
```

- `Tone` é enum fechado; `SectionId` é enum por módulo.
- O mapa `seção → token` é dado, validado; o CSS é derivado e entra no mesmo `/theme.css`.
- `style="background:#ff0"` é permitido como escape hatch, mas não é o caminho de tema: `audit` sinaliza e CSP muda.
- Hex vindo do banco é rejeitado no schema e o valor é ignorado (fail-safe).

Ganho de manutenção: "cor do bloco da home", "acento dos cards", "cor do rodapé" são três chaves de um
mapa — não N folhas inline, não cache fragmentado por página.

## 6. Preview (interatividade real, sem publicar)

| Endpoint | Cache | Fonte |
|---|---|---|
| `GET /theme.css` | `public, no-cache` + `ETag` | tema **publicado** |
| `GET /theme.css?draft=<id>` | `private, no-store` | rascunho da sessão |

- O editor altera o rascunho, recarrega o iframe de preview (mesmo shell, mesmo CSS) e vê a mudança.
- Publicar = trocar a fonte do endpoint público e invalidar o cache do tema; a próxima request recebe
  outro `ETag`. **Sem deploy, sem restart.**
- O preview nunca contamina o cache público: `no-store` + sessão.

## 7. Contraste é verificado no save

- A paleta é ampla, mas **bounded**. Cada par (texto, fundo) é validado em 4.5:1 (texto) e 3:1
  (não-texto) **ao salvar**.
- Valor que quebra o mínimo é rejeitado com a razão (par + taxa medida).
- A camada de acessibilidade (`@layer a11y`, sempre última) continua por cima: alto contraste P&B,
  escala de fonte, espaçamento. O tema do tenant nunca ganha da a11y.

## 8. O que o shell garante, em lista

0. `<!DOCTYPE html>` é o primeiro byte, `<html>` é o primeiro elemento e `<head>` o primeiro filho —
   é o único gatilho de modo "no-quirks"; sem ele o box model e o `height: 100%` mudam.
1. Nenhuma página existe sem base estrutural (tipo, não lint).
2. Skip link (quando `ShellData::skip` recebe texto) e região viva `role="status"` persistente com `id="status"` (ou `ShellData::status_id`).
   `ShellData::help(Markup)` fixa o bloco de ajuda depois do header e antes do `<main>` (3.2.6).
   `ShellData::noscript(Text)` emite o fallback sem JS logo depois da região viva, antes do header,
   sem deslocar o skip link como primeiro focável. `ShellData::htmx_config(HtmxConfig::safe())`
   emite o `<meta name="htmx-config">` seguro antes de qualquer asset.
3. `lang`/`dir`/`canonical` do locale ativo; `hreflang` alternates e Open Graph quando declarados.
4. Um único `<h1>` (o `Page` o emite por padrão; um shell próprio pode declará-lo, e o `audit` cobra a contagem).
5. Ordem do DOM = ordem visual (sidebar por CSS lógico).
6. `<script>`/`<link>` só com `src`/`href`; ordem **de declaração**, sem inferência.
7. `ETag` do corpo calculável a partir do `Markup` final (o cabeçalho é do consumidor).
8. Somente o shell conhece `Ctx`; módulos recebem apenas os dados do seu domínio.

## 9. Modos de falha conhecidos

| Falha | Efeito | Mitigação |
|---|---|---|
| Tema com valor inválido | campo ignorado; camada anterior vence | validação no save + fail-safe |
| `SectionId` sem entrada no mapa | cai no token global | default explícito no resolver |
| Asset declarado e não existente | falha no teste de assets do consumidor | gate de assets |
| `ctx.require` chamado depois do shell | impossível: `shell()` consome o `Ctx` | assinatura |
