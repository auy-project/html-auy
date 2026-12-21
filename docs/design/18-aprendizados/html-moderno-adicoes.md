# `html-moderno` — adições, armadilhas e lacunas

Continuação de [`html-moderno.md`](html-moderno.md) (§1–§4 no documento principal): §5, §6 e §7 abaixo, na ordem original.

## 5. Adições prontas para colar

`spec/elements.toml`, schema 2. Blocos completos para elementos ausentes; linhas de substituição (dentro do bloco existente, marcado em comentário) para os demais. A ordem dos atributos continua sendo a ordem de emissão (D14).

```toml
# 5.1 docs/design/06 §8, item novo (não é TOML):
#   9. `<html>` é precedido por `<!DOCTYPE html>`; o shell não emite comentários.

# 5.2 [element.head] — substitui `first_child = "title"` e `invariants`
head_order = ["charset", "viewport", "title"]      # 06_PERFORMANCE.md:139
invariants = ["head_order", "one_title"]

# 5.3 elementos ausentes
[element.hgroup]                   # 02_SEMANTIC_STRUCTURE.md:164
category = ["heading"]
allowed = ["class"]
accessible_name = "none"
children = ["h1", "h2", "h3", "h4", "h5", "h6", "p"]
required_children = ["h1"]
first_child = "h1"
invariants = ["hgroup_max_two"]

[element.data]                     # 01_ALL_TAGS.md:77, modern_html_example.md:438
category = ["phrasing"]
required = ["value"]
allowed = ["class"]
accessible_name = "none"
children = ["phrasing"]
invariants = ["value_typed"]       # Count | Money | Timestamp, nunca string

[element.dfn]                      # 15_DEFINE_TERMS.md:10
category = ["phrasing"]
allowed = ["class", "id"]
accessible_name = "none"
children = ["phrasing"]
invariants = ["dfn_first_occurrence"]

[element.media_source]             # <source src type> em video/audio (modern:516)
category = ["media"]
void = true
required = ["src", "type"]
allowed = ["media"]
accessible_name = "none"
children = ["none"]

[element.path]                     # SVG; `d` é PathData, nunca AttrVal
category = ["media"]
void = true
allowed = ["d", "class", "fill", "stroke", "stroke-width"]
invariants = ["path_data_grammar"]

# 5.4 substituições em blocos existentes
# [element.summary]
children = ["phrasing", "heading"]
invariants = ["summary_single_heading"]
# [element.noscript]
children = ["metadata", "flow", "phrasing"]
invariants = ["noscript_context"]
# [element.del]   (idem [element.ins])
invariants = ["datetime_profile"]
# [element.abbr]
invariants = ["abbr_expansion_nearby"]
# [element.input]
category = ["form", "interactive", "phrasing"]
required = ["type"]                # `name` só quando submittable
allowed = ["name", "value", "placeholder", "required", "disabled", "readonly", "autocomplete",
           "inputmode", "enterkeyhint", "autocapitalize", "spellcheck", "pattern", "min", "max",
           "step", "minlength", "maxlength", "size", "checked", "multiple", "accept", "form",
           "dirname", "capture", "autofocus", "aria-*", "data-*"]
invariants = ["label_or_labelledby_in_block", "label_exempt_types", "attribute_by_input_type",
              "autocomplete_enum", "pattern_flags_forbidden", "step_requires_min",
              "readonly_excludes_required", "autofocus_unique"]
# [element.label] / [element.textarea] / [element.select]
category = ["form", "phrasing"]                    # textarea/select: ["form","interactive","phrasing"]
# [element.option]
invariants = ["option_value_typed"]                # OptionValue::Placeholder é o único vazio
# [element.progress]
allowed = ["id", "value", "max", "class"]
# [element.meter]
allowed = ["id", "value", "min", "max", "low", "high", "optimum", "class"]
# [element.form]
allowed = ["action", "class", "id", "data-*", "enctype", "rel", "target", "autocomplete", "aria-*"]
# [element.button]
allowed = ["class", "id", "name", "value", "disabled", "form", "popovertarget",
           "popovertargetaction", "command", "commandfor", "autofocus", "aria-*", "data-*"]

# 5.5 listas e tabela
# [element.ol]
allowed = ["class", "data-*", "start", "reversed"]     # `type` removido (08_DEPRECATED.md:62)
# [element.li]
allowed = ["class", "data-*", "value", "aria-*"]
# [element.table]
children = ["caption", "colgroup", "thead", "tbody", "tfoot"]   # sem `tr` (A8)

# 5.6 mídia
# [element.video]
required = ["controls"]
allowed = ["src", "preload", "poster", "muted", "loop", "playsinline", "width", "height",
           "class", "crossorigin"]
children = ["media_source", "track"]
invariants = ["media_source_xor_src", "captions_kind"]
# [element.audio]                  (sem poster/muted/playsinline/crossorigin)
required = ["controls"]
children = ["media_source", "track"]
# [element.track]
invariants = ["kind_enum", "srclang_required_for_subtitles", "captions_kind"]
# [element.source]
invariants = ["srcset_requires_sizes_in_picture"]   # `src` deixa de existir aqui (A11)

# 5.7 imagem e iframe
# [element.img]
allowed = ["width", "height", "loading", "decoding", "fetchpriority", "sizes", "srcset",
           "crossorigin", "referrerpolicy", "elementtiming", "class", "data-*"]
# [element.iframe]
allowed = ["width", "height", "loading", "referrerpolicy", "sandbox", "allow", "class"]
invariants = ["cross_origin_requires_sandbox", "allow_tokens_closed"]

# 5.8 SVG
# [element.svg]
allowed = ["viewBox", "class", "width", "height", "aria-*", "focusable"]
children = ["svg_title", "desc", "path", "circle", "rect", "g"]
invariants = ["svg_icon_default_decorative", "svg_attribute_case"]

# 5.9 metadados
# [element.meta]
required = []
allowed = ["name", "property", "charset", "content", "media"]
invariants = ["meta_form_exclusive", "meta_name_enum", "no_http_equiv"]
# [element.link]
allowed = ["as", "type", "media", "title", "integrity", "crossorigin", "hreflang", "sizes",
           "fetchpriority", "disabled"]
invariants = ["link_rel_enum", "preload_requires_as",
              "preload_crossorigin_for_font_and_fetch", "stylesheet_unique"]
# [element.script]
required = []
allowed = ["src", "type", "defer", "async", "integrity", "crossorigin"]
invariants = ["script_form_exclusive", "script_is_jsonld_only"]   # `src` OU `json`

# 5.10 docs/design/02 §7 — linha da tabela de tipos
#  | `datetime` | `DateTimeValue` | enum: `Date` (2025-09-15) · `Month` (2019-01) · `Week`
#    (2001-W37) · `Time` (13:44) · `Local` (1986-01-28T11:38) · `Global` (RFC 3339 **com offset
#    obrigatório**) — nunca string livre, nunca UTC implícito (10_DATE_TIME_FORMATS.md:55-67) |

# 5.11 [globals] completo
[globals]
hidden = ["", "until-found"]
dir = ["ltr", "rtl", "auto"]
translate = ["yes", "no"]
spellcheck = ["true", "false"]
autocapitalize = ["off", "none", "on", "sentences", "words", "characters"]
inert = "presence"
popover = ["auto", "hint", "manual"]
tabindex = ["0", "-1"]             # > 0 é sempre erro (SC 2.4.3)
lang = "bcp47"
class = "tokens"
id = "id"
data = "declared"
aria = ["aria-atomic", "aria-busy", "aria-controls", "aria-current", "aria-describedby",
        "aria-details", "aria-expanded", "aria-haspopup", "aria-hidden", "aria-invalid",
        "aria-label", "aria-labelledby", "aria-live", "aria-modal", "aria-pressed",
        "aria-required", "aria-selected"]
# globais aplicados incondicionalmente; a allowlist do elemento NÃO repete
# class/id/lang/data-*/aria-* (uma só fonte para a ordem de emissão, D14)
```

## 6. Armadilhas de complexidade

1. **SVG completo** — ~60 elementos próprios e `d` é uma linguagem; todo ícone em markup vira fonte editável contra um `<img src>` de asset com hash (D13). Fica só o recorte de §5.8.
2. **`http-equiv`** — cada valor é uma gramática (`content="3;url=…"`); `refresh` redireciona sem interação (`19:92`) e `set-cookie`/`x-ua-compatible` são deprimidos (`19:77-78`). CSP é header (`docs/design/08 §6`).
3. **Invoker Commands** — resolve modal sem JS, mas é experimental (`03:80`) e move estado de UI para o HTML: entra como atributo, nunca como requisito.
4. **`popover="manual"` com estado no servidor** — sem light-dismiss, abrir/fechar exige script e o estado não é representável no `Markup`: entra o atributo, não o estado.
5. **`contenteditable`** (+`plaintext-only`, `virtualkeyboardpolicy`, `writingsuggestions`) — editor no browser: sem JS não salva, com JS devolve HTML de usuário. Substituído por `Asset::Editor` (`docs/design/07 §2`).
6. **`template`/`slot`/`shadowrootmode`/`is`/`exportparts`** — exigem script de componente e criam conteúdo inerte que o lint não alcança; já proibidos (spec l. 33-36).
7. **`canvas`/`object`/`embed`/`math`** — conteúdo ativo ou vocabulário paralelo (`object` pediria `param`).
8. **Microdata (`itemscope`/`itemprop`)** — `03:294-320` espalha Schema.org por 10 elementos; `JsonLd` tipado (`docs/design/07 §6`) dá um grafo, um bloco, determinístico.
9. **`speculationrules`/`importmap` inline** — exigem `<script>` sem `src` com JSON livre, reabrindo a porta que `script_is_jsonld_only` fecha; `rel=modulepreload` cobre.
10. **`accesskey`/`autocorrect`/`anchor`/`draggable`** — atalhos invisíveis e hints sem cobertura de teste (`18:30-43`, `18:66-70`). Só `autocapitalize` entra.

## 7. Lacunas do corpus

- **Locale por trecho e `dir`** — `04:246` só trata `lang` no `<html>`; nada sobre `dir="auto"` em texto de usuário nem precedência entre `lang` do elemento e do documento. A crate decide (`Text::lang(Locale)`).
- **`alternate` + `hreflang`** — `link.hreflang` está na allowlist, mas o corpus não trata o par como canônico de portal multilíngue.
- **Precedência de `referrerpolicy`** — três níveis aparecem (`05:96` `rel="noreferrer"`, `19:26` `meta name="referrer"`, header) e nenhum arquivo diz quem vence. A crate fixa "header > meta > elemento".
- **`fetchpriority` + `loading="lazy"`** — `06:107-119` mostra os dois juntos sem notar que prioridade alta e carregamento tardio se contradizem.
- **Tamanho de `alt`/`caption`** — exigidos, nunca limitados. A crate pode impor advisory sem evidência no corpus.
- **`hidden="until-found"` + `beforematch`** — `18:154-158` cita o valor, não o evento; sem JS não há reação ao "encontrado". Fica o valor, sem o evento.
- **Re-render pós-POST** — `04:190-200` mostra `aria-describedby`/`role="alert"`, não o contrato de quando `aria-invalid` aparece. Decisão da crate (só depois do POST).
- **`step` em `time` com segundos não zero** — `10:37-45` dá os formatos e `16:106-120` os defaults, mas não a interação entre `step="900"` e `value` com segundos.
