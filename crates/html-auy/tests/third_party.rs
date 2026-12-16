//! Porta de terceiros: iframe estrito, sandbox fechado e um único produtor de markup confiável
//! (ADR 0019).

#![expect(
    clippy::expect_used,
    reason = "auxiliares e testes com entradas fixas e válidas"
)]

use html_auy::{
    ExternalFrame, ExternalHtml, HeightPx, Loading, Markup, RenderPolicy, RenderRegistry, Sandbox,
    SandboxToken, Text, ThirdPartyError, TrustedMarkup, WidthPx,
};

fn url(value: &'static str) -> html_auy::ExternalUrl<'static> {
    html_auy::ExternalUrl::parse(value).expect("URL externa válida")
}

fn frame() -> ExternalFrame {
    ExternalFrame::new(
        url("https://widgets.example.com/embed"),
        Text::new("Mapa interativo"),
        HeightPx::new(320),
    )
    .expect("frame válido")
}

fn policy(name: &'static str) -> RenderPolicy<'static> {
    RenderPolicy::new(name, "team-web", "2026.12", "allowlist_change").expect("política válida")
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "a assinatura do renderer registrado é fixa em Result"
)]
fn render_widget(input: ExternalHtml<'_>) -> Result<Markup, ThirdPartyError> {
    Ok(Markup::from_render(&Text::new(input.as_str())))
}

#[test]
fn external_frame_emits_title_sandbox_and_referrerpolicy() {
    let markup = frame()
        .width(WidthPx::new(640))
        .sandbox(
            Sandbox::empty()
                .insert(SandboxToken::AllowPopups)
                .expect("popups")
                .insert(SandboxToken::AllowForms)
                .expect("forms"),
        )
        .loading(Loading::Lazy)
        .render();

    assert_eq!(
        markup.as_str(),
        concat!(
            r#"<iframe src="https://widgets.example.com/embed" title="Mapa interativo" "#,
            r#"width="640" height="320" sandbox="allow-forms allow-popups" "#,
            r#"loading="lazy" referrerpolicy="no-referrer"></iframe>"#
        )
    );
}

#[test]
fn external_frame_reserves_height_without_width_or_loading() {
    let markup = frame().render();
    assert!(markup.as_str().contains(r#" height="320""#));
    assert!(!markup.as_str().contains("width="));
    assert!(!markup.as_str().contains("loading="));
    assert!(
        markup
            .as_str()
            .contains(r#" sandbox="" referrerpolicy="no-referrer""#)
    );
}

#[test]
fn external_frame_escapes_the_title_as_an_attribute() {
    let markup = ExternalFrame::new(
        url("https://widgets.example.com/embed"),
        Text::new(r#"a "b" <c>"#),
        HeightPx::new(100),
    )
    .expect("frame válido")
    .render();
    assert!(
        markup
            .as_str()
            .contains(r#"title="a &quot;b&quot; &lt;c&gt;""#)
    );
}

#[test]
fn external_frame_rejects_an_empty_title() {
    let error = ExternalFrame::new(
        url("https://widgets.example.com/embed"),
        Text::new(""),
        HeightPx::new(320),
    )
    .expect_err("título vazio");
    assert_eq!(error.code(), "third_party.frame.title_empty");
    assert_eq!(error.reproduce(), "repo verify module=html-auy --strict");
    assert!(!error.retryable());
}

#[test]
fn sandbox_rejects_scripts_with_same_origin_in_both_orders() {
    let scripts = Sandbox::empty()
        .insert(SandboxToken::AllowScripts)
        .expect("scripts isolado");
    assert_eq!(
        scripts
            .insert(SandboxToken::AllowSameOrigin)
            .expect_err("conflito")
            .code(),
        "third_party.sandbox.scripts_with_same_origin"
    );

    let same_origin = Sandbox::empty()
        .insert(SandboxToken::AllowSameOrigin)
        .expect("same-origin isolado");
    assert_eq!(
        same_origin
            .insert(SandboxToken::AllowScripts)
            .expect_err("conflito")
            .code(),
        "third_party.sandbox.scripts_with_same_origin"
    );
}

#[test]
fn sandbox_deduplicates_and_keeps_canonical_order() {
    let sandbox = Sandbox::empty()
        .insert(SandboxToken::AllowTopNavigation)
        .expect("top navigation")
        .insert(SandboxToken::AllowForms)
        .expect("forms")
        .insert(SandboxToken::AllowTopNavigation)
        .expect("repetição é idempotente");

    assert_eq!(
        sandbox.tokens(),
        [SandboxToken::AllowForms, SandboxToken::AllowTopNavigation]
    );
    assert_eq!(sandbox.len(), 2);
    assert!(!sandbox.is_empty());
    assert!(Sandbox::empty().is_empty());
}

#[test]
fn registry_rejects_a_duplicate_name() {
    let error = RenderRegistry::new()
        .register(policy("widget"), render_widget)
        .expect("primeiro registro")
        .register(policy("widget"), render_widget)
        .expect_err("nome repetido");
    assert_eq!(error.code(), "third_party.registry.duplicate_name");
}

#[test]
fn registry_rejects_an_unknown_name() {
    let registry = RenderRegistry::new()
        .register(policy("widget"), render_widget)
        .expect("registro");
    let error = registry
        .render("missing", ExternalHtml::new("<b>x</b>"))
        .expect_err("nome desconhecido");
    assert_eq!(error.code(), "third_party.registry.unknown_name");
    assert!(!error.hint().contains("missing"));
}

#[test]
fn trusted_markup_only_from_registry() {
    let registry = RenderRegistry::new()
        .register(policy("widget"), render_widget)
        .expect("registro");
    assert_eq!(registry.names().collect::<Vec<_>>(), ["widget"]);

    let trusted: TrustedMarkup = registry
        .render("widget", ExternalHtml::new("<b>x</b>"))
        .expect("renderer registrado");
    assert_eq!(trusted.as_markup().as_str(), "&lt;b&gt;x&lt;/b&gt;");
    assert_eq!(trusted.into_markup().as_str(), "&lt;b&gt;x&lt;/b&gt;");
}

#[test]
fn render_policy_rejects_invalid_fields() {
    for policy in [
        RenderPolicy::new("", "team", "v1", "change"),
        RenderPolicy::new("Widget", "team", "v1", "change"),
        RenderPolicy::new("widget", "team web", "v1", "change"),
        RenderPolicy::new("widget", "team", "v1", "mudou!"),
    ] {
        let error = policy.expect_err("campo inválido");
        assert_eq!(error.code(), "third_party.policy.invalid");
        assert!(!error.message().contains("Widget"));
        assert!(!error.hint().contains("team web"));
    }
}
