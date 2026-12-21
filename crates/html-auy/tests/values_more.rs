//! Matrizes de valores (continuação): JSON-LD, mídia, SRI, autocomplete e políticas.

use html_auy::{AttrValue, Autocomplete, Integrity, JsonGraph, JsonLd, LUrl, Media, Render, Src};

/// Escreve um valor de atributo como o crate faria.
fn attr_value(value: &impl AttrValue) -> String {
    let mut out = String::new();
    value.write_attr(&mut out);
    out
}

struct Graph;

impl JsonGraph for Graph {
    fn write_json(&self, out: &mut String) -> Result<(), html_auy::JsonGraphError> {
        out.push_str(r#"{"@context":"https://schema.org","name":"</script><b>x</b>"}"#);
        Ok(())
    }
}

#[test]
fn jsonld_escapes_at_construction() {
    let json = JsonLd::try_graph(&Graph).expect("grafo válido");
    assert!(!json.as_str().contains('<'));
    assert!(json.as_str().contains("\\u003c"));
    let rendered = json.render();
    assert!(
        rendered
            .as_str()
            .starts_with(r#"<script type="application/ld+json">"#)
    );
    assert!(rendered.as_str().ends_with("</script>"));
    assert!(!rendered.as_str().contains("</script><b>"));
}

struct MediaPath(LUrl<'static>);

impl html_auy::MediaPath for MediaPath {
    fn path(&self) -> &LUrl<'_> {
        &self.0
    }
}

#[expect(
    clippy::expect_used,
    reason = "auxiliar de teste: caminho interno fixo"
)]
fn media_path() -> MediaPath {
    MediaPath(LUrl::from_string(String::from("/media/a.avif")).expect("caminho interno"))
}

#[test]
fn media_src_reads_the_path() {
    let media = media_path();
    let source = Src::media(&media);
    assert_eq!(source.as_str(), "/media/a.avif");
    assert_eq!(attr_value(&source), "/media/a.avif");
}

#[test]
fn src_accepts_internal_paths_and_absolute_urls() {
    assert_eq!(
        Src::parse("/media/a.avif").map(|s| s.as_str()),
        Some("/media/a.avif")
    );
    assert_eq!(
        Src::parse("https://cdn.example.com/a.avif").map(|s| s.as_str()),
        Some("https://cdn.example.com/a.avif")
    );
    for bad in [
        "javascript:alert(1)",
        "data:image/png;base64,xx",
        "//cdn.example.com/a.avif",
        "media/a.avif",
        " /media/a.avif",
        "http://",
    ] {
        assert!(Src::parse(bad).is_none(), "{bad:?} não deveria construir");
    }
}

#[test]
fn media_validates_shape_and_ignores_invalid() {
    assert_eq!(Media::print().as_str(), "print");
    assert_eq!(Media::screen().as_str(), "screen");
    assert_eq!(
        Media::new("screen and (min-width: 48em)").as_str(),
        "screen and (min-width: 48em)"
    );
    assert_eq!(Media::new("print").as_str(), "print");
    for bad in ["", "  ", "(min-width: 48em", "min-width)", "print\u{1}"] {
        assert!(Media::new(bad).is_empty(), "{bad:?} deveria virar vazio");
        assert!(Media::try_new(bad).is_none());
    }
    assert!(Media::try_new("(prefers-color-scheme: dark)").is_some());
}

#[test]
fn integrity_validates_sri_metadata() {
    let sha256 = format!("sha256-{}=", "A".repeat(43));
    let sha384 = format!("sha384-{}", "A".repeat(64));
    let sha512 = format!("sha512-{}==", "A".repeat(86));
    assert_eq!(
        Integrity::parse(&sha256).map(|i| i.as_str()),
        Some(sha256.as_str())
    );
    assert_eq!(
        Integrity::parse(&sha384).map(|i| i.as_str()),
        Some(sha384.as_str())
    );
    assert_eq!(
        Integrity::parse(&sha512).map(|i| i.as_str()),
        Some(sha512.as_str())
    );
    assert!(Integrity::parse(&format!("{sha256} {sha512}")).is_some());
    for bad in [
        "",
        "sha1-abc",
        "md5-abc",
        "sha256",
        "sha256-",
        "sha256-abc",
        "sha384-AbC123+/=",
        "sha256-abc def",
        "sha256-abc;",
        &format!("sha256-{}", "A".repeat(44)),
        &format!("sha256-{}=", "A".repeat(42)),
        &format!("sha384-{}=", "A".repeat(63)),
        &format!("sha512-{}==", "A".repeat(85)),
    ] {
        assert!(
            Integrity::parse(bad).is_none(),
            "{bad:?} deveria ser recusado"
        );
    }
}

#[test]
fn autocomplete_accepts_passkey_tokens() {
    assert_eq!(
        Autocomplete::parse("username webauthn")
            .expect("token de passkey")
            .as_str(),
        "username webauthn"
    );
    assert_eq!(
        Autocomplete::parse("webauthn")
            .expect("token webauthn")
            .as_str(),
        "webauthn"
    );
    assert!(Autocomplete::parse("username  webauthn").is_none());
    assert!(Autocomplete::parse("passkey").is_none());
}

#[test]
fn rel_is_canonical_and_rejects_opener() {
    let rel = html_auy::Rel::parse("noopener external noopener").expect("rel");
    assert_eq!(rel.tokens(), &["external", "noopener"]);
    assert!(html_auy::Rel::parse("").is_none());
    assert!(html_auy::Rel::parse("opener").is_none());
    assert!(html_auy::Rel::parse("External").is_none());
}

#[test]
fn target_and_referrer_policy_are_closed() {
    assert_eq!(
        html_auy::Target::parse("_blank"),
        Some(html_auy::Target::Blank)
    );
    assert!(html_auy::Target::parse("frame").is_none());
    assert_eq!(
        html_auy::ReferrerPolicy::parse("no-referrer"),
        Some(html_auy::ReferrerPolicy::NoReferrer)
    );
    assert!(html_auy::ReferrerPolicy::parse("unsafe-url").is_none());
}
