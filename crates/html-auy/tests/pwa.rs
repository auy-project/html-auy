//! Robots e PWA: ordem canônica do `<head>` e vocabulário fechado (U1/U4).

use html_auy::{
    AudioFormat, ColorValue, IconPurpose, IconSize, ImageFormat, Lang, Mime, Page, Pwa, PwaIcon,
    Robots, RobotsDirective, ServiceWorker, ShellData, Sizes, Src, SrcSet, Text, Variant, View,
    html,
};

fn shell() -> ShellData<'static> {
    ShellData::new(Text::new("Notícias"), Text::new("Notícias"), lang())
        .description(Text::new("as últimas"))
}

#[expect(
    clippy::expect_used,
    reason = "auxiliar de teste: etiqueta fixa e válida"
)]
fn lang() -> Lang {
    Lang::parse("pt-BR").expect("etiqueta BCP-47 válida")
}

fn view() -> View {
    View::new(html! { p { (Text::new("conteúdo")) } })
}

#[test]
fn robots_are_canonical_after_description() {
    let robots: Robots = [RobotsDirective::NoFollow, RobotsDirective::NoIndex]
        .into_iter()
        .collect();
    let page = Page::new(&shell().robots(robots), view());
    assert!(page.markup().as_str().contains(
        "<meta name=\"description\" content=\"as últimas\"><meta name=\"robots\" content=\"noindex, nofollow\">"
    ));
}

#[test]
fn invalid_robots_directive_is_rejected() {
    assert!(RobotsDirective::parse("indexa").is_none());
    assert!(Robots::parse("noindex, indexa").is_none());
    assert!(Robots::parse("").is_none());
    let contradictory: Robots = [
        RobotsDirective::NoIndex,
        RobotsDirective::Index,
        RobotsDirective::NoFollow,
        RobotsDirective::Follow,
    ]
    .into_iter()
    .collect();
    let page = Page::new(&shell().robots(contradictory), view());
    assert!(
        page.markup()
            .as_str()
            .contains("<meta name=\"robots\" content=\"index, follow\">")
    );
}

#[test]
fn pwa_writes_two_theme_colors_in_light_dark_order() {
    fn pwa() -> Pwa<'static> {
        Pwa::new(
            ColorValue::new("#3366cc").expect("cor light"),
            ColorValue::new("#101010").expect("cor dark"),
        )
        .icon(PwaIcon::new(
            Src::parse("/icons/icon-192.png").expect("ícone"),
            IconSize::PX192,
            IconPurpose::Maskable,
        ))
    }

    let page = Page::new(&shell().pwa(pwa()), view());
    let html = page.markup().as_str();
    assert!(html.contains(
        "<meta name=\"description\" content=\"as últimas\"><meta name=\"theme-color\" content=\"#3366cc\" media=\"(prefers-color-scheme: light)\"><meta name=\"theme-color\" content=\"#101010\" media=\"(prefers-color-scheme: dark)\"><meta name=\"apple-mobile-web-app-capable\" content=\"yes\">"
    ));
    assert_eq!(ServiceWorker::new().path(), "/sw.js");
    assert!(!html.contains("/sw.js"));
    assert!(!html.contains("<link rel=\"icon\""));

    let pwa = pwa();
    assert_eq!(pwa.theme_color().as_str(), pwa.light().as_str());
    assert_eq!(pwa.background_color().as_str(), pwa.light().as_str());
    assert_eq!(pwa.icons().len(), 1);
    let icon = pwa.icons().first().copied();
    assert_eq!(icon.map(|item| item.purpose()), Some(IconPurpose::Maskable));
    assert_eq!(icon.map(|item| item.size()), Some(IconSize::PX192));
    assert_eq!(
        icon.map(|item| item.src().as_str()),
        Some("/icons/icon-192.png")
    );

    if let Some(icon) = icon {
        let mut size = String::new();
        icon.size().write(&mut size);
        assert_eq!(size, "192x192");
    }
}

struct Avif {
    src: &'static str,
    width: u32,
}

impl Variant for Avif {
    fn src(&self) -> &str {
        self.src
    }

    fn width(&self) -> u32 {
        self.width
    }

    fn format(&self) -> Option<ImageFormat> {
        Some(ImageFormat::Avif)
    }
}

#[test]
fn typed_formats_emit_canonical_source_type() {
    fn source() -> html_auy::Source<'static> {
        static VARIANTS: [Avif; 1] = [Avif {
            src: "/media/capa-360.avif",
            width: 360,
        }];
        html_auy::Source::new(
            SrcSet::from_variants(&VARIANTS),
            Sizes::new("(min-width: 48em) 33vw, 100vw"),
        )
        .expect("srcset e sizes")
    }

    let from_variant = source().variant_format(&Avif {
        src: "/media/capa-360.avif",
        width: 360,
    });
    assert!(
        from_variant
            .render()
            .as_str()
            .contains(" type=\"image/avif\"")
    );
    assert!(
        source()
            .format(ImageFormat::WebP)
            .render()
            .as_str()
            .contains(" type=\"image/webp\"")
    );
    assert!(
        source()
            .mime(AudioFormat::Opus.mime())
            .render()
            .as_str()
            .contains(" type=\"audio/opus\"")
    );
    assert_eq!(AudioFormat::Mp4Aac.mime(), Mime::MP4_AAC);
    assert_eq!(Mime::new("AUDIO/OPUS"), Some(Mime::OPUS));
}
