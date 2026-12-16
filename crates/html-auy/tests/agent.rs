//! Superfície de agente: `WebMCP` tipado, semântica e região viva única.

use html_auy::{
    AgentAnnouncement, AgentLiveRegion, AgentSpeaker, AgentToolState, AttrVal, CsrfToken, Field,
    FieldName, FieldState, Form, JsonForScript, JsonGraph, JsonGraphError, LUrl, Method,
    SemanticNature, SemanticStatus, Text, ToolDescription, ToolId, ToolParamDescription, budget,
    citation, confirmation, error, message, tool_card,
};

#[derive(Clone, Copy)]
enum M {
    Email,
}

impl html_auy::Msg for M {
    fn as_str(self) -> &'static str {
        match self {
            Self::Email => "E-mail",
        }
    }
}

#[test]
fn tool_form_emits_typed_webmcp_attributes_with_csrf() {
    let action = html_auy::Action::new(LUrl::new("/confirm").expect("url"));
    let token = CsrfToken::new("tok").expect("token");
    let tool = ToolId::try_new("confirm-agent-effect").expect("tool id");
    let description = ToolDescription::new("Confirma o efeito nomeado").expect("descrição");
    let markup = Form::tool(tool, description).open(
        &action,
        Method::Post(token),
        html_auy::Markup::from_render(&Text::new("corpo")),
    );
    assert!(
        markup
            .as_str()
            .contains("toolname=\"confirm-agent-effect\"")
    );
    assert!(
        markup
            .as_str()
            .contains("tooldescription=\"Confirma o efeito nomeado\"")
    );
    assert!(markup.as_str().contains("name=\"_token\""));
    assert!(!markup.as_str().contains("exposedTo"));
    assert!(!markup.as_str().contains("fromOrigins"));
}

#[test]
fn field_tool_param_is_on_the_control_not_the_label() {
    let param = ToolParamDescription::new("Endereço de e-mail da pessoa").expect("descrição");
    let state = FieldState::new(AttrVal::new("a@b.test")).tool_param(param);
    let markup = Field::text(FieldName::new("email"), M::Email, &state);
    assert!(
        markup
            .as_str()
            .contains("toolparamdescription=\"Endereço de e-mail da pessoa\"")
    );
    assert_eq!(markup.as_str().matches("toolparamdescription=").count(), 1);
}

#[test]
fn tool_id_and_descriptions_reject_free_text() {
    assert!(ToolId::try_new("../x").is_none());
    assert!(ToolDescription::new("").is_none());
    assert!(ToolDescription::new("linha\nquebrada").is_none());
    assert!(ToolParamDescription::new("").is_none());
}

#[test]
fn agent_nodes_use_existing_nature_and_status() {
    let msg = message("msg-1", AgentSpeaker::Agent, Text::new("olá"), "pt-BR").expect("nó");
    assert_eq!(msg.nature(), SemanticNature::Text);
    assert_eq!(msg.value(), "olá");

    let tool = ToolId::try_new("confirm-agent-effect").expect("tool");
    let card = tool_card(
        "card-1",
        &tool,
        AgentToolState::AwaitingConfirmation,
        Text::new("aguardando aceite"),
        "pt-BR",
    )
    .expect("nó");
    assert_eq!(card.nature(), SemanticNature::Group);
    assert_eq!(card.status(), Some(SemanticStatus::Expiring));

    let cite = citation("cite-1", "doc://a", Text::new("ver documento"), "pt-BR").expect("nó");
    assert_eq!(cite.nature(), SemanticNature::Link);
    assert!(cite.name().contains("doc://a"));

    let pending = confirmation(
        "confirm-1",
        Text::new("publicar"),
        Some(Text::new("10 min")),
        "pt-BR",
    )
    .expect("nó");
    assert_eq!(pending.nature(), SemanticNature::Action);
    assert_eq!(pending.status(), Some(SemanticStatus::Expiring));

    let failure = error(
        "err-1",
        Text::new("falhou"),
        Text::new("tentar de novo"),
        "pt-BR",
    )
    .expect("nó");
    assert_eq!(failure.status(), Some(SemanticStatus::Error));
    assert!(failure.value().contains("próxima ação"));

    let cost = budget("cost-1", 1234, "BRL", "pt-BR").expect("nó");
    assert_eq!(cost.nature(), SemanticNature::Money);
    assert_eq!(cost.value(), "12.34 BRL");
}

#[test]
fn live_region_is_single_polite_and_stable() {
    let region = AgentLiveRegion::new(html_auy::Id::new("agent-status"));
    let phrase = region.announce(AgentAnnouncement::Phrase(Text::new("resposta concluída")));
    assert_eq!(phrase.as_str().matches("<div").count(), 1);
    assert!(phrase.as_str().contains("aria-live=\"polite\""));
    assert!(phrase.as_str().contains("aria-atomic=\"false\""));

    let failure = region.announce(AgentAnnouncement::Error(Text::new("falha: tente de novo")));
    assert_eq!(failure.as_str().matches("<div").count(), 1);
    assert!(failure.as_str().contains("agent-status"));
    assert!(failure.as_str().contains("falha: tente de novo"));
}

#[test]
fn json_for_script_never_emits_closing_script() {
    struct Injection;
    impl JsonGraph for Injection {
        fn write_json(&self, out: &mut String) -> Result<(), JsonGraphError> {
            out.push_str(r#"{"x":"</script><b>","y":"<&"}"#);
            Ok(())
        }
    }
    let json = JsonForScript::try_graph(&Injection).expect("grafo");
    assert!(!json.as_str().contains("</script"));
    assert!(!json.as_str().contains('<'));
    let rendered = html_auy::Markup::from_render(&json);
    assert!(
        rendered
            .as_str()
            .starts_with("<script type=\"application/json\">")
    );
    assert!(rendered.as_str().contains(r"\u003c"));
}
