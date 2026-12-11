---
id: html-auy
token: html-auy
name: HTML AUY
owner: st-all-one
summary: HTML tipado e determinístico: escape por contexto, contratos selados, semântica única e produto universal por construção.
public:
  contracts:
    - html_auy::Markup
    - html_auy::html
    - html_auy::Page
    - html_auy::Form
    - html_auy::Field
    - html_auy::SemanticNode
    - html_auy::ProjectionKind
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
  - README.md
  - crates/html-auy/src/lib.rs
  - spec/elements.toml
invariants:
  - id: markup.no_raw_string
    rule: "Markup não nasce de String; Raw, PreEscaped e |safe não existem."
    test: tests/ui/markup_from_string.rs
  - id: escape.single_context
    rule: "Todo escape passa por escape.rs; texto e atributo carregam o contexto no tipo."
    test: tests/escape_props.rs
  - id: vocabulary.generated
    rule: "spec/elements.toml é a única fonte; table.rs é derivado."
    test: tools/gen_spec.py --check
  - id: id.audit_compatible
    rule: "Id começa com letra, usa alfabeto fechado e cabe em 64 bytes."
    test: tests/values.rs::id_and_field_name_normalize
  - id: field.error_announced
    rule: "Erro de campo é região viva role=alert no mesmo nó do aria-describedby."
    test: tests/field.rs::text_error
  - id: track.srclang
    rule: "Track::subtitles exige Lang; o construtor sem srclang é interno."
    test: tests/media.rs::track_subtitles_carries_srclang
  - id: focus.contrast
    rule: "Foco do preview com contraste ≥3:1, halo e fallback em forced-colors."
    test: tools/check_preview.py --check
  - id: trust.boundary
    rule: "O crate não faz I/O, não lê ambiente e não escolhe locale."
    test: repo verify module=html-auy --strict
  - id: sinks.sealed
    rule: "Render e AttrValue são selados; nenhum consumidor implementa sink cru."
    test: tests/ui/render_sealed.rs
  - id: json.validated
    rule: "JsonLd::try_graph valida o grafo e escapa <, >, & e '."
    test: tests/jsonld.rs
  - id: media.typed_ports
    rule: "Mime, Controls, Transcript, ColorValue e RangeValue substituem strings e booleanos livres."
    test: tests/media.rs, tests/forms.rs
  - id: semantic.base
    rule: "Toda projeção deriva de SemanticNode; não existe canal a11y paralelo."
    test: tests/semantic.rs
  - id: semantic.exhaustive
    rule: "ProjectionKind é fechado; kind sem projetor falha."
    test: tests/semantic.rs::projection_kinds_are_exhaustive
  - id: semantic.telemetry
    rule: "Telemetria é scalar|null, sem PII."
    test: tests/semantic.rs::telemetry_is_scalar_or_null
  - id: errors.structured.tools
    rule: "Toda ferramenta aceita --json com code, message, reproduce e hint."
    test: tools/tests/test_aioa_io.py
  - id: index.derived
    rule: "index.json é derivado dos MODULE.md e comparado por manifestsHash."
    test: ./repo index --check
  - id: evidence.semantic
    rule: "Sem amostragem real, o gate reporta pending/manual; nunca aprovado."
    test: tools/semantic_evidence.py validate
  - id: agent.measure
    rule: "agent-measure/1 não publica razão com output_tokens null."
    test: tools/agent_measure.py validate
  - id: adr.linked
    rule: "Mudança de gate, contrato ou fronteira tem ADR ligada ao diff."
    test: docs/adr/README.md
---

# HTML AUY

## Como mudar

- Elemento ou atributo: edite `spec/elements.toml`, regenere e valide.
- Valor tipado: coloque em `value/`, reexporte em `lib.rs`, escreva o escape e teste.
- Semântica: use `SemanticNode`; projeção nova exige projetor em `ProjectionKind::ALL`.
- Gate novo: sinal observável, erro acionável, população, teste de remoção e medição antes de entrar em `verify`.
- Preview e índice: são derivados; regenere com os scripts, nunca edite à mão.

## Não fazer

- Não reintroduzir `Markup::from(String)`, `Raw`, `PreEscaped`, `|safe` ou `Display` para `Markup`.
- Não emitir document elements ou `<form>` dentro de `html!`; use `Page` e `Form::open`.
- Não usar `&str`/`String` em atributo tipado, nem criar `on*`, `srcdoc`, atributo arbitrário ou `accesskey`.
- Não adicionar I/O, relógio, aleatoriedade, ambiente, `unsafe` ou dependência normal ao crate.
- Não escrever `id`, `aria-describedby`, `aria-current` ou `srclang` à mão.
- Não criar `a11y.*`, `security.*` ou modo acessível paralelo.
- Não publicar `agent-measure/1` com `output_tokens: null`, `correct_decisions: 0` ou autorrelato.
- Não prometer contraste, leitor de tela ou conformidade a partir de gate interno.
- Não editar `table.rs`, `index.json`, `llms*.txt` ou o HTML do preview à mão.
