//! Legado inline: política obrigatória, aviso rico e CSP derivada.

#![expect(
    clippy::expect_used,
    reason = "teste: entradas fixas e válidas; o panic é diagnóstico"
)]

use html_auy::legacy::{
    CspHash, InlineScript, InlineStyle, LegacyKind, LegacyPolicy, LegacyReport, StyleAttribute,
    scan_inline, scan_style_attributes,
};

fn hash() -> CspHash {
    let digest = "A".repeat(44);
    CspHash::parse(&format!("sha256-{digest}")).expect("hash base64")
}

fn nonce_policy() -> LegacyPolicy {
    LegacyPolicy::nonce(
        "portal",
        "widget de terceiro sem build",
        "migrar para /assets/widget.js",
        "abc123",
    )
    .expect("política")
}

#[test]
fn script_with_nonce_is_marked_and_reported() {
    let mut report = LegacyReport::new();
    let markup = InlineScript::new("console.log('x')", nonce_policy())
        .render(&mut report)
        .expect("script");
    assert_eq!(
        markup.as_str(),
        "<script data-auy-legacy=\"inline\" nonce=\"abc123\">console.log('x')</script>"
    );
    assert_eq!(report.warnings().len(), 1);
    let warning = &report.warnings()[0];
    assert_eq!(warning.owner(), "portal");
    assert_eq!(warning.remediation(), "migrar para /assets/widget.js");
    assert!(warning.to_string().contains("dono=portal"));
}

#[test]
fn script_rejects_early_close_tag() {
    let mut report = LegacyReport::new();
    let error = InlineScript::new("</script><p>x</p>", nonce_policy())
        .render(&mut report)
        .expect_err("fechamento antecipado");
    assert_eq!(error.code(), "legacy.inline.script_close");
    assert!(report.is_empty());
}

#[test]
fn style_hash_exposes_csp_source() {
    let hash = hash();
    let policy = LegacyPolicy::hash(
        "tema",
        "CSS legado do portal",
        "extrair para /assets/portal.css",
        hash.clone(),
    )
    .expect("política");
    let mut report = LegacyReport::new();
    let markup = InlineStyle::new("body { color: red }", policy)
        .render(&mut report)
        .expect("estilo");
    assert_eq!(
        markup.as_str(),
        "<style data-auy-legacy=\"inline\">body { color: red }</style>"
    );
    assert!(
        report
            .csp_sources()
            .any(|source| source == hash.csp_source())
    );
}

#[test]
fn style_attribute_is_escaped_and_reported() {
    let mut report = LegacyReport::new();
    let policy = LegacyPolicy::hash(
        "portal",
        "atributo herdado",
        "mover para classe utilitária",
        hash(),
    )
    .expect("política");
    let rendered = StyleAttribute::new("color: red; --x: \"a\"", policy).render(&mut report);
    assert_eq!(rendered, "style=\"color: red; --x: &quot;a&quot;\"");
    assert_eq!(report.warnings().len(), 1);
}

#[test]
fn policy_requires_owner_reason_and_remediation() {
    assert_eq!(
        LegacyPolicy::nonce("", "r", "x", "abc")
            .expect_err("dono vazio")
            .code(),
        "legacy.policy.owner_empty"
    );
    assert_eq!(
        LegacyPolicy::nonce("o", "", "x", "abc")
            .expect_err("motivo vazio")
            .code(),
        "legacy.policy.reason_empty"
    );
    assert_eq!(
        LegacyPolicy::nonce("o", "r", "", "abc")
            .expect_err("remediação vazia")
            .code(),
        "legacy.policy.remediation_empty"
    );
    assert_eq!(
        LegacyPolicy::nonce("o", "r", "x", "chave com espaço")
            .expect_err("nonce inválido")
            .code(),
        "legacy.policy.nonce_invalid"
    );
}

#[test]
fn csp_hash_is_closed() {
    assert!(CspHash::parse("sha256-curto").is_none());
    assert!(CspHash::parse("md5-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").is_none());
    assert!(CspHash::parse(&format!("sha384-{}", "B".repeat(64))).is_some());
}

#[test]
fn style_attribute_is_a_macro_value() {
    let policy = LegacyPolicy::hash(
        "portal",
        "atributo herdado",
        "mover para classe utilitária",
        hash(),
    )
    .expect("política");
    let markup = html_auy::html! {
        div style=(StyleAttribute::new("color: red", policy)) { }
    };
    assert_eq!(markup.as_str(), "<div style=\"color: red\"></div>");
}

#[test]
fn scan_finds_inline_blocks_in_source_order() {
    let source = "<p>a</p><style>p{}</style><script type=\"module\">x()</script>";
    let blocks = scan_inline(source).expect("scan");
    assert_eq!(blocks.len(), 2);
    assert_eq!(blocks[0].kind(), LegacyKind::Style);
    assert_eq!(blocks[0].content(), "p{}");
    assert_eq!(blocks[1].kind(), LegacyKind::Script);
    assert_eq!(blocks[1].opening(), "<script type=\"module\">");
    assert_eq!(blocks[1].content(), "x()");
}

#[test]
fn scan_ignores_tag_prefix_and_reports_unterminated() {
    assert_eq!(
        scan_inline("<scripture>text</scripture>")
            .expect("scan")
            .len(),
        0
    );
    assert_eq!(
        scan_inline("<script>x()")
            .expect_err("sem fechamento")
            .code(),
        "legacy.scan.unterminated"
    );
}

#[test]
fn scan_finds_style_attributes_only_inside_tags() {
    let source = "<div class=\"a\" style=\"color:red\"><span data-style=\"x\">y</span></div>";
    let attributes = scan_style_attributes(source);
    assert_eq!(attributes.len(), 1);
    assert_eq!(attributes[0].value(), "color:red");
    assert_eq!(
        &source[attributes[0].start()..attributes[0].end()],
        " style=\"color:red\""
    );
}
