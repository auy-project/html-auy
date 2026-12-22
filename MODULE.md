---
id: html-auy
token: html-auy
name: HTML AUY
owner: st-all-one
adoption: critical
waivers: []
context:
  token: html-auy.html-auy
summary: HTML tipado e determinístico com escape por contexto, semântica única e fronteira de confiança fechada.
roles:
  use_case:
    - crates/html-auy/src
  world:
    - crates/html-auy-macros/src
  proof:
    - crates/html-auy/tests
public:
  contracts:
    - AgentAnnouncement
    - AgentLiveRegion
    - AgentSpeaker
    - AgentToolState
    - ToolDescription
    - ToolId
    - ToolParamDescription
    - budget
    - citation
    - confirmation
    - error
    - message
    - tool_card
    - AssetKey
    - AssetMode
    - AssetOrder
    - AssetPlan
    - AssetPlanError
    - AssetPolicy
    - CrossOriginMode
    - MediaMode
    - OpenPlan
    - ResolvedAsset
    - ResolvedAssets
    - SriMode
    - StrictPlan
    - Accept
    - Autocapitalize
    - Autocorrect
    - ChoiceOption
    - EnterKeyHint
    - Field
    - FieldState
    - InputMode
    - InputType
    - SelectOption
    - Action
    - CsrfToken
    - Form
    - Method
    - SubmitKey
    - ToolForm
    - UploadMethod
    - CrossOrigin
    - FetchPriority
    - Hint
    - ImagePreload
    - LegacyReferrerPolicy
    - Preload
    - PreloadAs
    - ReferrerPolicy
    - Msg
    - html
    - List
    - Markup
    - Render
    - Audio
    - Controls
    - CustomControls
    - Decoding
    - Img
    - Loading
    - MediaPreload
    - MediaSource
    - Picture
    - Source
    - Track
    - TrackKind
    - Transcript
    - Video
    - Text
    - MainSwap
    - Partial
    - RegionUpdate
    - RequestClass
    - Swap
    - Sync
    - ProjectionKind
    - SemanticAlternative
    - SemanticError
    - SemanticNature
    - SemanticNode
    - SemanticNodeInput
    - SemanticStatus
    - Alternate
    - Asset
    - AssetKind
    - Assets
    - DataAttr
    - HtmxConfig
    - IconPurpose
    - IconSize
    - OpenGraph
    - OpenGraphKind
    - Page
    - Pwa
    - PwaIcon
    - Regions
    - Robots
    - RobotsDirective
    - RootAttributes
    - SearchLink
    - ServiceWorker
    - ShellData
    - Caption
    - Cell
    - CellSpan
    - DataCell
    - HeaderCell
    - Headers
    - Phrasing
    - Row
    - Scope
    - Sort
    - Table
    - TableBody
    - TableFoot
    - TableHead
    - ExternalFrame
    - ExternalHtml
    - RenderPolicy
    - RenderRegistry
    - Sandbox
    - SandboxToken
    - ThirdPartyError
    - TrustedMarkup
    - Alt
    - AttrVal
    - AttrValue
    - AudioFormat
    - Autocomplete
    - Class
    - ClassList
    - ClassToken
    - ColorValue
    - Date
    - DateTimeValue
    - Dir
    - ExternalUrl
    - FieldName
    - Fragment
    - HeightPx
    - Href
    - Hreflang
    - Id
    - ImageFormat
    - Integrity
    - JsonForScript
    - JsonGraph
    - JsonGraphError
    - JsonLd
    - LUrl
    - Label
    - Lang
    - MailAddr
    - Media
    - MediaPath
    - Mime
    - MimeError
    - Offset
    - PhoneNumber
    - RangeValue
    - Rel
    - Sizes
    - Src
    - SrcSet
    - Target
    - Timestamp
    - TimestampParts
    - Tone
    - Variant
    - WidthPx
    - View
    - escape
    - prelude
    - audit::check
    - table
    - __private
  events: []
data:
  tables: []
  migrations: []
commands:
  test: repo test module=html-auy
  verify: repo verify module=html-auy --strict
  context: repo ctx module=html-auy
  generate: repo gen --check
  index: ./repo index --check
read_first:
  - MODULE.md
  - crates/html-auy/src/lib.rs
  - crates/html-auy/src/escape.rs
invariants:
  - id: markup.no_raw_string
    rule: "Markup não nasce de String; sem Raw, PreEscaped ou |safe."
    test: tests/ui/markup_from_string.rs
    oracle: derived
    counterexample: "Markup::from(String) ou Raw compila."
  - id: escape.single_context
    rule: "Escape único em escape.rs; o contexto está no tipo."
    test: tests/escape_props.rs
    oracle: derived
    counterexample: "Um tipo escapa com regra local fora de escape.rs."
  - id: vocabulary.generated
    rule: "spec/elements.toml é a fonte; table.rs é derivado."
    test: tools/gen_spec.py --check
    oracle: derived
    counterexample: "table.rs diverge de spec/elements.toml sem o gerador acusar."
  - id: id.audit_compatible
    rule: "Id: letra inicial, alfabeto fechado, até 64 bytes."
    test: tests/values.rs::id_and_field_name_normalize
    oracle: derived
    counterexample: "Id aceita dígito inicial ou mais de 64 bytes."
  - id: asset.plan.strict
    rule: "strict() só em AssetPlan<StrictPlan>; o resto resolve em Assets."
    test: tests/ui/asset_plan_strict_rejects_policy.rs
    oracle: derived
    counterexample: "strict() aceita política fora de StrictPlan."
  - id: third_party.single_producer
    rule: "TrustedMarkup só nasce de RenderRegistry::render."
    test: tests/third_party.rs::trusted_markup_only_from_registry
    oracle: derived
    counterexample: "Consumidor constrói TrustedMarkup sem passar pelo registry."
  - id: field.error_announced
    rule: "Erro de campo: role=alert vivo no nó do aria-describedby."
    test: tests/field.rs::text_error
    oracle: derived
    counterexample: "Erro de campo não tem role=alert no mesmo nó."
  - id: field.file_accept_allowlist
    rule: "Upload: Accept fechado e formulário Encoding::Multipart; enctype urlencoded com arquivo não existe."
    test: tests/forms.rs::file_has_no_value_and_emits_accept_multiple, tests/form.rs::upload_is_multipart
    oracle: derived
    counterexample: "Campo de arquivo aceita string livre ou formulário urlencoded."
  - id: track.srclang
    rule: "Track::subtitles exige Lang; construtor sem srclang é interno."
    test: tests/media.rs::track_subtitles_carries_srclang
    oracle: derived
    counterexample: "Track::subtitles emite faixa sem srclang."
  - id: focus.contrast
    rule: "Foco: contraste ≥3:1, halo e fallback em forced-colors."
    test: tools/check_preview.py --check
    oracle: derived
    counterexample: "CSS do preview remove halo ou fallback de forced-colors."
  - id: trust.boundary
    rule: "Sem I/O, ambiente ou locale."
    test: repo verify module=html-auy --strict
    oracle: derived
    counterexample: "O crate importa std::fs, std::env ou relógio no núcleo."
  - id: sinks.sealed
    rule: "Render e AttrValue selados; consumidor não implementa sink cru."
    test: tests/ui/render_sealed.rs
    oracle: derived
    counterexample: "Um tipo externo implementa Render fora do crate."
  - id: json.validated
    rule: "JsonLd::try_graph valida e escapa <, >, & e '."
    test: tests/values.rs, tests/golden.rs, tests/page.rs, tests/escape_props.rs
    oracle: derived
    counterexample: "JsonLd emite </script> ou & sem escape."
  - id: media.typed_ports
    rule: "Mime, Controls, Transcript, ColorValue e RangeValue: sem string/booleano livre."
    test: tests/media.rs, tests/forms.rs
    oracle: derived
    counterexample: "Mime::new aceita &str arbitrária ou Controls vira bool."
  - id: semantic.base
    rule: "Toda projeção deriva de SemanticNode; sem canal a11y paralelo."
    test: tests/semantic.rs
    oracle: derived
    counterexample: "Projeção visual/voice reconstrói regra fora do nó semântico."
  - id: semantic.exhaustive
    rule: "ProjectionKind fechado; kind sem projetor falha."
    test: tests/semantic.rs::projection_kinds_are_exhaustive
    oracle: derived
    counterexample: "ProjectionKind novo não tem projetor e ainda compila."
  - id: semantic.telemetry
    rule: "Telemetria: scalar|null, sem PII."
    test: tests/semantic.rs::telemetry_is_scalar_or_null
    oracle: derived
    counterexample: "telemetry carrega nome, e-mail ou objeto aninhado."
  - id: errors.structured.tools
    rule: "Ferramenta: --json com code, message, reproduce e hint."
    test: tools/tests/test_aioa_io.py
    oracle: derived
    counterexample: "Ferramenta falha com texto solto em stderr sem envelope JSON."
  - id: index.derived
    rule: "index.json deriva do MODULE.md; compara por manifestsHash."
    test: ./repo index --check
    oracle: derived
    counterexample: "Manifesto muda e index.json desatualizado ainda passa."
  - id: evidence.semantic
    rule: "Sem amostragem real: not_verified/not_verified, nunca aprovado."
    test: tools/semantic_evidence.py validate
    oracle: derived
    counterexample: "Registro sem amostragem recebe status pass automaticamente."
  - id: agent.measure
    rule: "agent-measure/1 não publica razão sem output_tokens."
    test: tools/agent_measure.py validate
    oracle: derived
    counterexample: "Medição com output_tokens=null publica razão em tokens."
  - id: adr.linked
    rule: "Gate, contrato ou fronteira exige ADR ligada ao diff."
    test: docs/adr/README.md
    oracle: derived
    counterexample: "Mudança de contrato ou gate sem ADR nova correspondente."
---

# HTML AUY

## Como mudar

- Elemento ou atributo: edite `spec/elements.toml`, regenere e valide.
- Valor tipado: `value/`, reexporte em `lib.rs`, escape e teste.
- Semântica: use `SemanticNode`; projeção nova exige projetor em `ProjectionKind::ALL`.
- Tipo pedido por `template-auy`: entra aqui; a template só projeta. Ver design/20 §7 e ADRs 0018/0019.
- Gate novo: sinal, erro acionável, população, teste de remoção e medição antes de `verify`.
- Preview e índice: derivados; regenere.
- Contrato de fronteira: `docs/ref/boundary-contracts.jsonl` é derivado de `invariants` por
  `tools/gen_boundaries.py`; cada invariante tem `claim`, `oracle`, forma, limites, evidência e teto.

## Não fazer

- Não reintroduzir `Markup::from(String)`, `Raw`, `PreEscaped`, `|safe` ou `Display` para `Markup`, nem segundo produtor de `TrustedMarkup`.
- Não emitir document elements ou `<form>` dentro de `html!`; use `Page` e `Form::open`.
- Não usar `&str`/`String` em atributo tipado, nem criar `on*`, `srcdoc`, atributo arbitrário ou `accesskey`.
- Não adicionar I/O, relógio, aleatoriedade, ambiente, `unsafe` ou dependência normal ao crate.
- Não escrever `id`, `aria-describedby`, `aria-current` ou `srclang` à mão.
- Não criar `a11y.*`, `security.*`, modo acessível paralelo ou projeção `security`.
- Não publicar `exclusion-evidence/1` como `pass` sem amostragem real; `not_verified` é honesto.
- Não publicar `agent-measure/1` com `output_tokens: null`, `correct_decisions: 0` ou autorrelato.
- Não prometer contraste, leitor de tela ou conformidade a partir de gate interno.
- Não editar `table.rs`, `index.json`, `llms*.txt`, `docs/ref/api.txt`, `docs/ref/boundary-contracts.jsonl`
  ou o HTML do preview à mão.
