//! Contrato do nó semântico: enums fechados, selo único, projeções derivadas e telemetria sem PII.

use html_auy::semantic::{
    ProjectionKind, SemanticAlternative, SemanticError, SemanticNature, SemanticNode,
    SemanticNodeInput, SemanticStatus,
};
use html_auy::{AttrVal, Field, FieldName, FieldState, Text};

type Case = (&'static str, Result<SemanticNode, SemanticError>);

#[expect(
    clippy::panic,
    reason = "auxiliar de teste: a entrada fixa é válida; falha indica contrato quebrado"
)]
fn alternative() -> SemanticAlternative {
    SemanticAlternative::try_new(
        "image",
        "description",
        "Nota fiscal com total em destaque",
        "pt-BR",
    )
    .unwrap_or_else(|error| panic!("alternativa válida: {error}"))
}

#[expect(
    clippy::panic,
    reason = "auxiliar de teste: a entrada fixa é válida; falha indica contrato quebrado"
)]
fn node() -> SemanticNode {
    SemanticNode::try_new(
        SemanticNodeInput::new(
            "issue_invoice.total",
            "Valor total",
            SemanticNature::Money,
            "R$ 10,00",
            "pt-BR",
        )
        .status(SemanticStatus::Saved)
        .alternative([alternative()]),
    )
    .unwrap_or_else(|error| panic!("nó válido: {error}"))
}

#[test]
fn closed_enums_cover_every_normative_value() {
    let expected_natures = [
        "text",
        "money",
        "date",
        "time",
        "duration",
        "percentage",
        "identifier",
        "quantity",
        "boolean",
        "enum",
        "status",
        "action",
        "link",
        "media",
        "group",
    ];
    let natures: Vec<&str> = SemanticNature::ALL
        .iter()
        .map(|nature| nature.as_str())
        .collect();
    assert_eq!(natures, expected_natures);
    assert_eq!(
        SemanticNature::parse("amount").unwrap_err().code(),
        "semantic.contract"
    );
    assert_eq!(
        SemanticNature::try_from("issued").unwrap_err().code(),
        "semantic.contract"
    );

    let expected_statuses = [
        "idle",
        "saving",
        "saved",
        "disabled",
        "error",
        "locked",
        "expiring",
        "expired",
        "recovery-available",
        "logged-out",
    ];
    let statuses: Vec<&str> = SemanticStatus::ALL
        .iter()
        .map(|status| status.as_str())
        .collect();
    assert_eq!(statuses, expected_statuses);
    assert_eq!(
        SemanticStatus::parse("issued").unwrap_err().code(),
        "semantic.contract"
    );
    assert_eq!(
        SemanticStatus::try_from("sealed").unwrap_err().code(),
        "semantic.contract"
    );
}

#[test]
fn try_new_rejects_each_missing_required_field() {
    let cases: [Case; 5] = [
        (
            "SemanticNode.id",
            SemanticNode::try_new(SemanticNodeInput::new(
                "",
                "Nome",
                SemanticNature::Text,
                "v",
                "pt-BR",
            )),
        ),
        (
            "SemanticNode.name",
            SemanticNode::try_new(SemanticNodeInput::new(
                "id",
                "  ",
                SemanticNature::Text,
                "v",
                "pt-BR",
            )),
        ),
        (
            "SemanticNode.value",
            SemanticNode::try_new(SemanticNodeInput::new(
                "id",
                "Nome",
                SemanticNature::Text,
                "",
                "pt-BR",
            )),
        ),
        (
            "SemanticNode.lang",
            SemanticNode::try_new(SemanticNodeInput::new(
                "id",
                "Nome",
                SemanticNature::Text,
                "v",
                "",
            )),
        ),
        (
            "SemanticNode.lang",
            SemanticNode::try_new(SemanticNodeInput::new(
                "id",
                "Nome",
                SemanticNature::Text,
                "v",
                "not a tag",
            )),
        ),
    ];
    for (field, result) in cases {
        let error = result.unwrap_err();
        assert!(error.message().contains(field), "{}", error.message());
        assert_eq!(error.code(), "semantic.contract");
        assert_eq!(error.reproduce(), "repo verify module=html-auy --strict");
        assert!(error.hint().contains("alternative"));
        assert!(!error.retryable());
        assert_eq!(error.to_string(), error.message());
    }

    let media_without_alternative = SemanticNode::try_new(SemanticNodeInput::new(
        "media.only",
        "Imagem",
        SemanticNature::Media,
        "v",
        "pt-BR",
    ));
    assert_eq!(
        media_without_alternative.unwrap_err().code(),
        "semantic.contract"
    );

    let bad_alternative = SemanticAlternative::try_new("image", "description", "", "pt-BR");
    assert_eq!(bad_alternative.unwrap_err().code(), "semantic.contract");
}

#[test]
fn all_projections_derive_from_the_same_node() {
    let node = node();
    let expected = [
        ProjectionKind::Semantic,
        ProjectionKind::Json,
        ProjectionKind::Summary,
        ProjectionKind::Trace,
        ProjectionKind::Visual,
        ProjectionKind::Voice,
        ProjectionKind::Cli,
        ProjectionKind::Telemetry,
    ];
    assert_eq!(ProjectionKind::ALL.len(), expected.len());

    let names: Vec<&str> = ProjectionKind::ALL
        .iter()
        .map(|kind| kind.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "semantic",
            "json",
            "summary",
            "trace",
            "visual",
            "voice",
            "cli",
            "telemetry"
        ]
    );

    for (index, kind) in ProjectionKind::ALL.iter().enumerate() {
        let projected = node
            .project(*kind)
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(*kind, expected[index]);
        assert_eq!(
            projected,
            node.project_named(kind.as_str())
                .unwrap_or_else(|error| panic!("{error}"))
        );
    }

    assert!(node.json().contains("\"nature\":\"money\""));
    assert!(node.json().contains("\"status\":\"saved\""));
    assert!(
        node.json()
            .contains("\"alternative\":[{\"media\":\"image\"")
    );
    assert!(
        node.visual()
            .contains("<span class=\"semantic-status\">saved</span>")
    );
    assert!(node.voice().contains("name=\"Valor total\""));
    assert!(node.cli().contains("status=\"saved\""));
    assert_eq!(node.id(), "issue_invoice.total");
    assert_eq!(node.name(), "Valor total");
    assert_eq!(node.nature(), SemanticNature::Money);
    assert_eq!(node.value(), "R$ 10,00");
    assert_eq!(node.lang(), "pt-BR");
    assert_eq!(node.status(), Some(SemanticStatus::Saved));
    assert_eq!(node.alternatives().len(), 1);
}

#[test]
fn escapes_use_the_canonical_context_per_projection() {
    let node = SemanticNode::try_new(SemanticNodeInput::new(
        "esc.note",
        "A <b> & \"c\"",
        SemanticNature::Text,
        "linha\n</script>",
        "pt-BR",
    ))
    .unwrap_or_else(|error| panic!("nó válido: {error}"));

    let semantic = node.semantic();
    assert!(semantic.contains("name=\"A &lt;b&gt; &amp; &quot;c&quot;\""));
    assert!(semantic.contains("value=\"linha&#10;&lt;/script&gt;\""));

    let json = node.json();
    assert!(json.contains(r#"A \u003cb\u003e \u0026 \"c\""#));
    assert!(!json.contains("</script>"));
    assert!(!json.contains('\''));
    assert!(json.contains("\\u003c/script\\u003e"));
    assert!(json.contains("\\n"));
    assert!(!json.contains('\n'));

    let visual = node.visual();
    assert!(visual.contains("A &lt;b&gt; &amp; &quot;c&quot;"));
    assert!(visual.contains("linha\n&lt;/script&gt;"));

    let trace = node.trace();
    assert!(trace.contains("name=\"A &lt;b&gt; &amp; &quot;c&quot;\""));
    assert!(trace.contains("value=\"linha&#10;&lt;/script&gt;\""));
}

#[test]
fn projection_kinds_are_exhaustive() {
    for kind in ProjectionKind::ALL {
        assert!(ProjectionKind::parse(kind.as_str()).is_ok());
    }
    let unknown = ProjectionKind::parse("voice-override").unwrap_err();
    assert_eq!(unknown.code(), "semantic.exhaustive");
    assert!(unknown.message().contains("voice-override"));
    assert_eq!(
        unknown.reproduce(),
        "repo test module=html-auy --test semantic"
    );
    assert!(
        unknown
            .hint()
            .contains("semantic, json, summary, trace, visual, voice, cli, telemetry")
    );
    assert!(!unknown.retryable());

    let named_unknown = node().project_named("voice-override").unwrap_err();
    assert_eq!(named_unknown.code(), "semantic.exhaustive");
    assert_eq!(ProjectionKind::try_from("cli"), Ok(ProjectionKind::Cli));
}

#[test]
fn telemetry_is_scalar_or_null() {
    let node = node();
    assert_eq!(node.telemetry_scalar(), Some(1));
    assert_eq!(node.telemetry(), "1".to_owned());

    let without_alternative = SemanticNode::try_new(
        SemanticNodeInput::new(
            "plain.note",
            "Nota",
            SemanticNature::Text,
            "texto com PII sensível",
            "pt-BR",
        )
        .status(SemanticStatus::Error),
    )
    .unwrap_or_else(|error| panic!("nó válido: {error}"));
    assert_eq!(without_alternative.telemetry_scalar(), None);
    assert_eq!(without_alternative.telemetry(), "null");

    let scalar = without_alternative.telemetry();
    assert!(!scalar.contains("PII"));
    assert!(!scalar.contains("Nota"));
    assert!(!scalar.contains("Error"));
    assert!(!scalar.contains("texto"));
    assert!(scalar.parse::<usize>().is_err());
}

#[test]
fn field_node_matches_markup_identity_and_redacts_value() {
    let name = FieldName::new("email");
    let state = FieldState::new(AttrVal::new("ana@example.com"))
        .required(true)
        .error(Text::new("informe um e-mail válido"));
    let node = state
        .semantic(
            name.clone(),
            Text::new("E-mail"),
            SemanticNature::Text,
            "pt-BR",
        )
        .expect("nó válido");
    let markup = Field::text(name, "E-mail", &state);
    assert!(markup.as_str().contains(&format!("id=\"{}\"", node.id())));
    assert_eq!(node.value(), "preenchido");
    assert!(node.json().contains("\"status\":\"error\""));
}

#[test]
fn boolean_field_node_reads_check_state() {
    let state = FieldState::new(AttrVal::new("on")).checked(true);
    let node = state
        .semantic(
            FieldName::new("aceite"),
            Text::new("Aceito os termos"),
            SemanticNature::Boolean,
            "pt-BR",
        )
        .expect("nó válido");
    assert_eq!(node.value(), "marcado");
    assert!(node.json().contains("\"status\":null"));
}
