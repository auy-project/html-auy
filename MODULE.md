---
id: html-auy
token: html-auy
name: HTML AUY
owner: st-all-one
context:
  token: html-auy.html-auy
summary: HTML tipado e determinístico: escape por contexto e semântica única.
roles:
  use_case:
    - crates/html-auy/src
  world:
    - crates/html-auy-macros/src
  proof:
    - crates/html-auy/tests
public:
  contracts:
    - html_auy::Markup
    - html_auy::html
    - html_auy::Page
    - html_auy::SearchLink
    - html_auy::Form
    - html_auy::AssetPlan
    - html_auy::AssetPolicy
    - html_auy::ResolvedAssets
    - html_auy::TrustedMarkup
    - html_auy::ExternalFrame
    - html_auy::Field
    - html_auy::Accept
    - html_auy::SemanticNode
    - html_auy::ProjectionKind
    - html_auy::ToolId
    - html_auy::ToolForm
    - html_auy::AgentLiveRegion
    - html_auy::JsonForScript
    - html_auy::Decoding
    - html_auy::table
    - html_auy::List
    - html_auy::audit::check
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
  - id: escape.single_context
    rule: "Escape único em escape.rs; o contexto está no tipo."
    test: tests/escape_props.rs
  - id: vocabulary.generated
    rule: "spec/elements.toml é a fonte; table.rs é derivado."
    test: tools/gen_spec.py --check
  - id: id.audit_compatible
    rule: "Id: letra inicial, alfabeto fechado, até 64 bytes."
    test: tests/values.rs::id_and_field_name_normalize
  - id: asset.plan.strict
    rule: "strict() só em AssetPlan<StrictPlan>; o resto resolve em Assets."
    test: tests/ui/asset_plan_strict_rejects_policy.rs
  - id: third_party.single_producer
    rule: "TrustedMarkup só nasce de RenderRegistry::render."
    test: tests/third_party.rs::trusted_markup_only_from_registry
  - id: field.error_announced
    rule: "Erro de campo: role=alert vivo no nó do aria-describedby."
    test: tests/field.rs::text_error
  - id: field.file_accept_allowlist
    rule: "Upload: `Accept` fechado (sem string livre) e formulário `Encoding::Multipart`; enctype urlencoded com arquivo não existe."
    test: tests/forms.rs::file_has_no_value_and_emits_accept_multiple, tests/form.rs::upload_is_multipart
  - id: track.srclang
    rule: "Track::subtitles exige Lang; construtor sem srclang é interno."
    test: tests/media.rs::track_subtitles_carries_srclang
  - id: focus.contrast
    rule: "Foco: contraste ≥3:1, halo e fallback em forced-colors."
    test: tools/check_preview.py --check
  - id: trust.boundary
    rule: "Sem I/O, ambiente ou locale."
    test: repo verify module=html-auy --strict
  - id: sinks.sealed
    rule: "Render e AttrValue selados; consumidor não implementa sink cru."
    test: tests/ui/render_sealed.rs
  - id: json.validated
    rule: "JsonLd::try_graph valida e escapa <, >, & e '."
    test: tests/values.rs, tests/golden.rs, tests/page.rs, tests/escape_props.rs
  - id: media.typed_ports
    rule: "Mime, Controls, Transcript, ColorValue e RangeValue: sem string/booleano livre."
    test: tests/media.rs, tests/forms.rs
  - id: semantic.base
    rule: "Toda projeção deriva de SemanticNode; sem canal a11y paralelo."
    test: tests/semantic.rs
  - id: semantic.exhaustive
    rule: "ProjectionKind fechado; kind sem projetor falha."
    test: tests/semantic.rs::projection_kinds_are_exhaustive
  - id: semantic.telemetry
    rule: "Telemetria: scalar|null, sem PII."
    test: tests/semantic.rs::telemetry_is_scalar_or_null
  - id: errors.structured.tools
    rule: "Ferramenta: --json com code, message, reproduce e hint."
    test: tools/tests/test_aioa_io.py
  - id: index.derived
    rule: "index.json deriva dos MODULE.md; compara por manifestsHash."
    test: ./repo index --check
  - id: evidence.semantic
    rule: "Sem amostragem real: pending/manual, nunca aprovado."
    test: tools/semantic_evidence.py validate
  - id: agent.measure
    rule: "agent-measure/1 não publica razão sem output_tokens."
    test: tools/agent_measure.py validate
  - id: adr.linked
    rule: "Gate, contrato ou fronteira: ADR no diff."
    test: docs/adr/README.md
---

# HTML AUY

## Como mudar

- Elemento ou atributo: edite `spec/elements.toml`, regenere e valide.
- Valor tipado: `value/`, reexporte em `lib.rs`, escape e teste.
- Semântica: use `SemanticNode`; projeção nova exige projetor em `ProjectionKind::ALL`.
- Tipo pedido por `template-auy`: entra aqui; a template só projeta. Ver design/20 §7 e ADRs 0018/0019.
- Gate novo: sinal, erro acionável, população, teste de remoção e medição antes de `verify`.
- Preview e índice: derivados; regenere.

## Não fazer

- Não reintroduzir `Markup::from(String)`, `Raw`, `PreEscaped`, `|safe` ou `Display` para `Markup`, nem segundo produtor de `TrustedMarkup`.
- Não emitir document elements ou `<form>` dentro de `html!`; use `Page` e `Form::open`.
- Não usar `&str`/`String` em atributo tipado, nem criar `on*`, `srcdoc`, atributo arbitrário ou `accesskey`.
- Não adicionar I/O, relógio, aleatoriedade, ambiente, `unsafe` ou dependência normal ao crate.
- Não escrever `id`, `aria-describedby`, `aria-current` ou `srclang` à mão.
- Não criar `a11y.*`, `security.*` ou modo acessível paralelo.
- Não publicar `agent-measure/1` com `output_tokens: null`, `correct_decisions: 0` ou autorrelato.
- Não prometer contraste, leitor de tela ou conformidade a partir de gate interno.
- Não editar `table.rs`, `index.json`, `llms*.txt` ou o HTML do preview à mão.
