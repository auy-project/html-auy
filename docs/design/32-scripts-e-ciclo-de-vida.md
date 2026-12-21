# Scripts e ciclo de vida do documento

**Status: contrato.** Documento de design verificado por `./repo verify module=html-auy --strict`; o que depende de navegador real permanece `manual pendente`.


> Estado: `Hint`, `FetchPriority`, `AssetPlan`/`AssetPolicy`, `ServiceWorker` e `JsonLd` são
> contrato existente; a orquestração por página é do `template-auy` e a entrega HTTP é do
> `router-auy`. Este documento fixa o que o `html-auy` possui e onde termina.

## 1. Princípio

O documento declara o que o navegador pode descobrir **antes** do conteúdo (hints), o que é
conteúdo **na primeira resposta** (markup e JSON-LD) e o que é enriquecimento **depois** (worker,
service worker, analytics). O `html-auy` é dono da forma; não executa nem decide política.

```text
antes do conteúdo     hints tipados (preconnect, dns-prefetch, preload, modulepreload, prefetch)
primeira resposta     markup SSR + JSON-LD + assets declarados
depois                service worker, web worker, analytics, interação (app)
```

## 2. O que o `html-auy` possui

| Elemento | Tipo | Regra |
|---|---|---|
| `preconnect`, `dns-prefetch` | `Hint::Preconnect`, `Hint::DnsPrefetch` | `<link>` é shell-only; não se escreve à mão |
| `preload` | `Hint::Preload`, `Hint::ImagePreload` | `as` obrigatório; fonte com `crossorigin`; `imagesrcset` só com `imagesizes` |
| `modulepreload` | `Hint::ModulePreload` | módulo ES crítico |
| `prefetch` | `Hint::Prefetch` | navegação provável, nunca página autenticada |
| `fetchpriority` | `FetchPriority` | em `Preload` e `Img`; `Picture` herda no `<img>` de fallback |
| Ordem e dedupe de hints | `Hint` | espécie fixa: `preconnect` → `dns-prefetch` → `preload` → `modulepreload` → `prefetch` |
| Scripts | `Asset::script`/`classic_script`/externos | arquivo externo, `type="module" defer`; sem inline, sem `on*` |
| JSON-LD | `JsonLd::try_graph` + `ShellData::schemas` | dado, não script executável; escape fixo |
| Service worker | `ServiceWorker::PATH` | path fixo `/sw.js`; o conteúdo é do app |
| Política de assets | `AssetPolicy`/`AssetPlan` | ordem `First/Normal/Last`, SRI, CORS, prioridade, mídia |

## 3. O que não é do `html-auy`

| Decisão | Dono |
|---|---|
| Quais hints cada página usa | `template-auy` (composição) |
| `Link` header, `103 Early Hints`, `Speculation-Rules` | `router-auy` |
| Conteúdo de `/sw.js` e dos Web Workers | app |
| Analytics, chat, personalização | app |
| CSP, cache, `Vary`, compressão | `router-auy` |
| HSTS, HTTP/3, 103 de fato | Caddy/CDN |
| Medição de vitals | `log-auy` |

## 4. Regras

1. Hint não é conteúdo: nenhum conteúdo crítico depende de preload, prefetch ou JS.
2. No máximo uma ou duas prioridades altas por documento; LCP nunca é `loading="lazy"`.
3. `preconnect` só para origem externa realmente usada cedo; `dns-prefetch` é o fallback barato.
4. `prefetch` é opt-in por operação e nunca para página autenticada.
5. Service worker nunca faz gate de HTML: crawler de IA não o executa.
6. Analytics e interação são póstumos e externos; nada de script inline que injete conteúdo ou
   JSON-LD.
7. Speculation Rules, se adotadas, vêm do header do router, não de `<script>` inline (o crate
   proíbe script inline; um tipo de dado novo exigiria ADR).

## 5. Invariantes candidatos

| Candidato | Regra | Teste |
|---|---|---|
| `hint.shell_only` | `<link>` de hint não existe em `html!`, só no shell | `view_cannot_write_link` |
| `hint.ordered` | Ordem por espécie e dedupe estáveis | `hints_are_ordered_and_deduped` |
| `script.external_only` | Nenhum script inline ou `on*` no markup | `no_inline_script` |
| `sw.path_fixed` | `/sw.js` é o único path de service worker | `service_worker_path_is_fixed` |
| `jsonld.not_script` | JSON-LD nunca vira script executável | `jsonld_is_escaped_data` |

## 6. Critério de aceitação

Todo hint vem de `Hint`; todo script é asset externo tipado; JSON-LD é dado; `/sw.js` é o path
fixo; nenhuma decisão de header ou de conteúdo de worker dentro do crate.
