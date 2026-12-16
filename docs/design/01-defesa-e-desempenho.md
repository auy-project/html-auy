# 01 — Defesa e desempenho (rascunho)

> **Status: rascunho.** Não cria contrato, gate, ADR, versão nem tipo. Em conflito, valem
> `MODULE.md`, `AGENTS.md`, `docs/design/*.md` e `docs/adr/*.md`. Critério de referência:
> `../AIOA-thesis/AGENTS.md:172-193` e `docs/design/00-plano-aioa.md`.

Este documento levanta ameaças, superfícies, mecanismos já possuídos e medidas para `html-auy`.
Ele responde onde a defesa vive no crate e onde ela necessariamente pertence ao adaptador
(framework/consumidor) — sem transformar fronteira em promessa de segurança real.

## 1. Ameaças e superfícies específicas deste crate

O crate vê **bytes de markup** e tipos; ele não vê requisição, rede, navegador nem pessoa. As
superfícies abaixo são as que ele pode afetar:

| Superfície | Ameaça concreta | O que o crate enxerga |
|---|---|---|
| `html!` (texto e atributo) | `<script>` em título, `"` em `alt`, quebra de linha em valor | Só valores tipados; o escape é escolhido pelo tipo, não pelo chamador. |
| Nome de elemento/atributo | `onmouseover=` costurado dentro de um valor | Nomes vêm do literal validado pela spec, nunca de dado (`docs/design/08-seguranca.md:13-25`). |
| URL, `GET` e query | `javascript:`, `data:`, `//host`, `..`/`%2e%2e` vindos de query | `Href`/`Src`/`LUrl` recusam na construção; **o crate não lê query string** e não valida parâmetros de `GET`. |
| Formulário | `<form>` artesanal sem token, método inseguro, id de campo inventado | `Form::open` e `Method::Post/Put/Patch/Delete(CsrfToken)`; o valor do token é decidido pelo adaptador. |
| Envio/swap de resposta | aplicar fragmento ao alvo errado ou em ordem divergente | `Partial`/`Swap` são modelo tipado; não há transporte, serialização `hx-*` nem execução. |
| Assets/CDN | CDN trocada, digest desatualizado, `crossorigin` ausente em preload de fonte | `Asset::external_*` exige `Integrity` + `CrossOrigin`; o digest é derivado fora do crate. |
| Documento final | `<script>` inline, `on*`, `style=`, ids duplicados,referência ARIA órfã, `aria-current` duplicado | `audit::check` lê o HTML **final** e devolve achados em ordem fixa; não reemite markup. |
| Desempenho/cache | `ETag` instável, bytes diferentes por deploy, dupla download de fonte | Ordem canônica de atributos/classes/assets; `Page` emite `head` curto e `Asset`/`Hint` tipados. |
| Infection por markup cru | HTML de banco, CMS ou terceiro tratado como markup confiável | `Markup` não nasce de `String`; `audit` apenas lê `&str`. |
| CSP/headers | injetar nonce, permitir `unsafe-inline`, confundir `style=` com caminho normal | **Nada**: headers e CSP são do adaptador; o crate só evita emitir o que os enfraquece. |

Duas ameaças merecem nome explícito:

- **Infection por markup cru.** Não existe `Markup::from(String)`, `Raw`, `PreEscaped`, `|safe` ou
  `Display` para `Markup` (`MODULE.md:33-35`, `MODULE.md:104`, `AGENTS.md:93`). Um pedaço de HTML
  vindo de banco, busca ou resposta de terceiro não entra no fragmento pelo caminho normal; a única
  porta que aceita `&str` de documento é o auditor, que **lê e reporta** (`crates/html-auy/src/audit.rs:76`),
  nunca reexporta como markup. Se o adaptador colar esse `&str` em outro template, a infecção acontece
  fora do crate e o `audit` não a cura.
- **Cache poisoning por SRI ausente.** Em asset externo, `Integrity` e `CrossOrigin` são argumentos
  obrigatórios (`crates/html-auy/src/shell.rs:55-89`); em asset interno o construtor não exige SRI
  (`shell.rs:26-46`), e `with_integrity` é a porta explícita (`shell.rs:153-162`). O crate **não calcula
  digest**: a cadeia SRI depende do gerador do framework e da constante versionada pelo consumidor
  (`docs/adr/0013-sri-em-assets.md:22-24`, `docs/design/00-plano-aioa.md:25`, `:47`, `:99`). Digest
  desatualizado falha no navegador, não na compilação; sem SRI, um asset servido por CDN ou proxy
  pode ser trocado e ainda ser cacheado como se fosse o original.

## 2. Invariantes já possuídos (com caminho:linha)

| Invariante | Fonte normativa | Onde se materializa |
|---|---|---|
| `Markup` não nasce de `String`; sem `Raw`/`PreEscaped`/`safe` | `MODULE.md:33-35`, `MODULE.md:104`, `AGENTS.md:93` | API pública e `tests/ui/markup_from_string.rs`. |
| Escape único, com contexto no tipo | `MODULE.md:36-38`, `AGENTS.md:97`, `crates/html-auy/src/escape.rs:13-50` | `escape::text`, `escape::attr`, `escape::json_script`; `tests/escape_props.rs`. |
| Vocabulário gerado da spec; nome nunca dinâmico | `MODULE.md:39-41`, `AGENTS.md:89`, `AGENTS.md:98` | `spec/elements.toml` → `table.rs`; `python3 tools/gen_spec.py --check`. |
| `Page` é a única porta do documento; `Form::open` a do `<form>` | `MODULE.md:42-47`, `AGENTS.md:94-95` | `crates/html-auy/src/shell.rs:1-6`, `form.rs:22-34`; `tests/page.rs`, `tests/form.rs`. |
| `SemanticNode` é a base única; sem `a11y.*` paralelo | `MODULE.md:66-74`, `MODULE.md:109`, `AGENTS.md:59`, `AGENTS.md:119` | `crates/html-auy/src/semantic.rs:1-12`; `tests/semantic.rs`. |
| Sinks selados, sem I/O/relógio/ambiente/aleatoriedade no crate | `MODULE.md:54-59`, `MODULE.md:107`, `AGENTS.md:101-105` | `crates/html-auy/src/sealed.rs`; `repo:131-133` (`determinism.injected`). |
| Erro estruturado e gate como único sinal de pronto | `MODULE.md:75-80`, `AGENTS.md:49-60` | envelope do `./repo verify`; `./repo gen --check`, `./repo index --check`. |
| Bytes canônicos; sem `HashMap`, locale ou indentação na saída | `AGENTS.md:103`, `MODULE.md:99`, `README.md:98-104` | `tests/determinism.rs:1-55`, `tests/golden.rs`. |
| Acessibilidade por ausência de API: `Alt`, dimensões, legendas, transcrição, `Field` | `AGENTS.md:111-118`, `MODULE.md:45-50` | `crates/html-auy/src/media.rs:75-97`, `:352-408`, `:566-577`; `tests/media.rs`, `tests/field.rs`. |
| Sem VDOM, hidratação, runtime, JS embutido | `AGENTS.md:69-73`, `AGENTS.md:93-99`, `README.md:14`, `README.md:98-102` | API e ausência de dependência normal; `crates/html-auy/src/response.rs:1-7`. |
| Novo gate exige sinal observável, erro acionável, população, remoção e medição | `MODULE.md:99`, `AGENTS.md:109-118`, `docs/design/00-plano-aioa.md:94` | regra do `../AIOA-thesis/AGENTS.md:37`. |

## 3. Divisão framework/adaptador vs crate

**O crate garante a forma do artefato.** Ele decide quais elementos e valores podem existir, como
cada valor escapa, a ordem dos bytes e o que o documento final viola estruturalmente.

**O adaptador (framework/consumidor) decide o mundo.** São dele: roteamento, leitura e validação de
query string e parâmetros de `GET`, autenticação/sessão, geração e verificação do token CSRF, envio
da requisição, escolha de transporte para `Partial`/`Swap`, headers HTTP (CSP, HSTS,
`Cache-Control`, `Vary`, referrer), locale, CSS, inpainting de pintura, geração e versionamento do
digest SRI, publicação do artefato e gates de navegador (`axe`, `sniffCSS`, e2e, teclado).

O crate **não deve**:

- abrir I/O, relógio, aleatoriedade, ambiente, `unsafe`, dependência normal ou `build.rs`
  (`MODULE.md:107`, `AGENTS.md:101-105`);
- ler query/URL da requisição, decidir `GET` versus `POST`, gerar/verificar CSRF ou enviar
  requisição (`AGENTS.md:73`, `AGENTS.md:95`, `crates/html-auy/src/form.rs:65-68`);
- escrever headers, CSP, nonce ou `Cache-Control` — ele apenas evita emitir inline que force
  `unsafe-inline` (`docs/design/08-seguranca.md:73-99`);
- calcular `sha384`/`ETag` ou emitir `<link>` com digest inventado (`docs/design/09-desempenho-e-cache.md:9-10`,
  `docs/adr/0013-sri-em-assets.md:22-24`);
- sanitizar HTML de terceiros, fazer VDOM/hidratação, template de runtime ou substituir `axe`/`sniff`
  (`AGENTS.md:73`, `README.md:107`, `MODULE.md:111`);
- prometer contraste, leitor de tela, alvo, foco ou layout a partir de gate interno
  (`MODULE.md:111`, `AGENTS.md:117-118`).

## 4. Superfície → mecanismo → prova

| Superfície | Mecanismo existente | Prova executável / artefato |
|---|---|---|
| Texto em `html!` | `Text`/`Msg` entram por `escape::text` (`& < > " ' NUL`); literal de texto direto é erro de compilação (`AGENTS.md:96`). | `cargo test -p html-auy --locked --test escape_props`; `tests/ui/*` para literal; `crates/html-auy/src/escape.rs:13-24`. |
| Atributo tipado | `escape::attr` acrescenta `\r \n \t`; `AttrVal`, `Href`, `Src`, `Class` carregam o contexto. | `tests/escape_props.rs`, `tests/ui/attr_value_free_str.rs`, `tests/ui/classes_free_string.rs`. |
| `Raw`/`PreEscaped`/`safe` | Ausência de API e de `Display` para `Markup`; sinks `Render`/`AttrValue` selados. | `MODULE.md:33-35`, `MODULE.md:104`, `MODULE.md:57-59`; `tests/ui/markup_from_string.rs`, `tests/markup.rs:1`. A prova `tests/ui/render_sealed.rs` está **declarada** em `MODULE.md:59`, mas o arquivo não existe neste checkout: pendência de verificação. |
| Nome de elemento/atributo | spec gerada; nenhum nome dinâmico; `on*`, `srcdoc`, `accesskey`, `style` inline fora do escape hatch são recusados. | `python3 tools/gen_spec.py --check`; `python3 tools/validate_spec.py`; `tests/ui/forbidden_onclick.rs`, `tests/ui/accesskey_forbidden.rs`. |
| URL, `GET` e query | `Href` só `https?`/`mailto`/`tel`/`LUrl`/`Fragment`; `LUrl` recusa `..` e `%2e%2e`; `Method::Get` não leva token. Query continua fora do crate. | `crates/html-auy/src/value/url.rs:71-79`, `:189-291`; `tests/values.rs`, `tests/forms.rs`; `docs/design/08-seguranca.md:27-42`. |
| Formulário/CSRF | `Form::open` é a única porta; `Post/Put/Patch/Delete` exigem `CsrfToken`; token vazio não constrói. | `crates/html-auy/src/form.rs:22-68`; `tests/form.rs`, `tests/acceptance_forms.rs`; `tests/ui/form_in_macro.rs`, `tests/ui/form_without_csrf.rs`. |
| Envio/resposta parcial | `Partial`, `MainSwap`, `Swap` tipados; nenhum `hx-*`, transporte ou aplicação no DOM. | `crates/html-auy/src/response.rs:1-7`; `tests/response.rs`; adaptador prova OOB/foco/`axe` pós-swap. |
| Asset externo e SRI | `Asset::external_style`, `external_script`, `external_classic_script` exigem `Integrity` + `CrossOrigin`; interno usa `with_integrity`. | `crates/html-auy/src/shell.rs:55-89`, `:153-162`; `tests/hints.rs`, `tests/page.rs`; ADR `docs/adr/0013-sri-em-assets.md`. |
| `crossorigin` de preload | `Preload::font` emite `as="font" type="font/woff2" crossorigin="anonymous"`; `write_preload` escreve `crossorigin`/`integrity` quando presentes. `Preload::new` é a porta genérica e **não** impõe `crossorigin`. | `crates/html-auy/src/hint.rs:193-230`, `:430-437`; `tests/hints.rs`; `docs/design/09-desempenho-e-cache.md:37-38`. |
| Documento final | `Page` emite documento, skip link, `<main>` e região viva; `html_auy::audit::check(&str)` cobre 13 regras em ordem fixa, incluindo `no_inline_script`, `no_event_handler`, `no_style_attribute`. | `cargo test -p html-auy --features audit --locked`; `crates/html-auy/src/audit.rs:20-34`, `:76`; `tests/audit.rs`. |
| Inline `on*` / `<script>` | Não existe atributo `on*` no vocabulário; `<script>` inline e `<style>` não são emitidos pelo macro. | `tests/determinism.rs:80-100`; `tests/ui/forbidden_onclick.rs`; `audit::check`; `docs/design/08-seguranca.md:120-129`. |
| VDOM/hidratação | Produto é `String` dentro de `Markup`; nenhum estado serializado, runtime ou hidratação. | `README.md:14`, `README.md:98`; API pública em `crates/html-auy/src/lib.rs`. |
| Bytes canônicos e sem comentários | Ordem de atributos/classes/srcset/assets pela spec e dedupe; escape na escrita; nenhum `<!--` no emissor. | `cargo test -p html-auy --locked --test determinism`; `tests/determinism.rs:7-55`; `tests/golden.rs`; `./repo gen --check`. |
| `width`/`height` e alternativas textuais | `Img::new(src, alt, width, height)`; `Alt::decorative()` para decoração; `Video::new` exige `Track::captions`; `Transcript`/`Track::descriptions`. | `crates/html-auy/src/media.rs:75-97`, `:352-408`; `tests/media.rs`, `tests/acceptance_media.rs`; `AGENTS.md:111-113`. |
| CSP/headers | Não emitidos: `style-src 'self'`, `script-src-attr 'none'`, `base-uri 'none'` etc. são política do adaptador; o crate evita inline. | `docs/design/08-seguranca.md:73-99`, `:101-109`; verificação no adaptador, fora deste repo. |
| Infection por markup cru | Origem `String` não vira `Markup`; auditor só lê. | `MODULE.md:33-35`; `crates/html-auy/src/audit.rs:76`; `tests/ui/markup_from_string.rs`. |
| Cache poisoning por SRI ausente | Digest fora do crate, derivado dos bytes canônicos; ausência em asset externo não compila; interno depende de `with_integrity`/pipeline do consumidor. | `shell.rs:55-89`; `docs/design/09-desempenho-e-cache.md:7-22`; `docs/design/00-plano-aioa.md:99`; pendência H2 (`:47`). |
| Desempenho/ETag | Uma alocação por bloco com capacidade estimada, `render_to` reusa buffer; bytes estáveis dão `ETag` estável (hash fora do crate). | `docs/design/09-desempenho-e-cache.md:1-24`; medição com `criterion` fica no consumidor (`:77-83`). |

## 5. Gates — nenhum específico ativo

Nenhum gate específico deste crate entra em `verify` por padrão. Valem os gates base do catálogo AIOA e os condicionais já declarados. Um rótulo novo só vira gate se o sinal **não** estiver coberto pelos testes da §4, com linha de base, ADR ligada ao diff e teste de remoção; se desligá-lo não muda diff, erro ou custo, ele sai. Regra canônica em [`00-rascunho-de-decisoes.md`](../../../FRAMEWORK/docs/design/00-rascunho-de-decisoes.md).

## 6. Limites honestos

- O crate prova **forma**, não resultado: nenhum teste interno prova resistência a ataque real,
  XSS em navegador, contraste composto, foco visível, leitor de tela, alvo, reflow ou ordem de
  tabulação (`MODULE.md:111`, `AGENTS.md:117-118`, `docs/design/00-plano-aioa.md:103`).
- **SRI:** não há digest gerado neste crate. A constante de build do consumidor pode ficar
  desatualizada; a falha aparece no navegador, não na compilação (`docs/adr/0013-sri-em-assets.md:22-24`,
  `docs/design/00-plano-aioa.md:47`, `:99`). Asset interno sem `with_integrity` não é protegido por SRI.
- **CSP** é responsabilidade do adaptador. O documento descreve a política recomendada, não a
  aplica; `style=` continua escape hatch que exige decisão de `style-src-attr` (`docs/design/08-seguranca.md:88-90`).
- **Query/GET/headers/request:** não existem no crate. Este documento não inventa validação de Query
  nem promete que parâmetros de `GET` são seguros: o adaptador os valida antes de construir tipos.
- **`Partial`/`Swap`:** o crate entrega modelo tipado; OOB, `<hx-partial>`, foco pós-swap e `axe`
  dependem do adaptador (`docs/design/00-plano-aioa.md:102`).
- **`agent.measure` e `evidence.semantic`:** `skip`/`pending` honestos; nenhum selo de
  universalidade, segurança real ou correção de domínio é concedido (`../AIOA-thesis/AGENTS.md:202`).
- **`verify < 60 s` e duas execuções verdes** são critério da tese, não resultado medido aqui
  (`docs/design/00-plano-aioa.md:104`).
- Nenhum campo `a11y.*` ou `security.*` é proposto; acessibilidade e segurança continuam sendo
  propriedades do contrato e do gate (`MODULE.md:109`, `AGENTS.md:59`).

## 7. Próximo comando

```bash
./repo verify module=html-auy --strict
```

Duas execuções consecutivas com o mesmo golden e envelope acumulado são a definição de pronto
(`docs/design/00-plano-aioa.md:109-111`). Transformar qualquer gate da seção 5 em ativo exige, no
mesmo diff, ADR ligada, teste de remoção executado, medição publicada e atualização de `MODULE.md`
(`MODULE.md:87-89`, `AGENTS.md:109`, `../AIOA-thesis/AGENTS.md:37`).
