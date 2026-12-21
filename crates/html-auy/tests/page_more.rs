//! Metadados do documento: alternates, Open Graph, manifest, ícone, busca e htmx.

use html_auy::{
    Alternate, Asset, Dir, ExternalUrl, HtmxConfig, JsonGraph, JsonLd, LUrl, Lang, OpenGraph,
    OpenGraphKind, Page, Regions, SearchLink, ShellData, Text, View, html,
};

struct Graph;

impl JsonGraph for Graph {
    fn write_json(&self, out: &mut String) -> Result<(), html_auy::JsonGraphError> {
        out.push_str(r#"{"@type":"WebSite"}"#);
        Ok(())
    }
}

#[expect(
    clippy::expect_used,
    reason = "auxiliar de teste: etiqueta fixa e válida"
)]
fn lang() -> Lang {
    Lang::parse("pt-BR").expect("etiqueta BCP-47 válida")
}

#[expect(
    clippy::expect_used,
    reason = "auxiliar de teste: entradas fixas e válidas"
)]
fn shell() -> ShellData<'static> {
    let regions = Regions::new()
        .header(html! { header { (Text::new("topo")) } })
        .footer(html! { footer { (Text::new("base")) } });
    ShellData::new(
        Text::new("Notícias — exemplo"),
        Text::new("Notícias"),
        lang(),
    )
    .description(Text::new("as últimas"))
    .canonical(ExternalUrl::parse("https://example.com/noticias").expect("URL absoluta"))
    .dir(Dir::Ltr)
    .schemas(vec![JsonLd::try_graph(&Graph).expect("grafo válido")])
    .assets(
        [
            Asset::style("/assets/a.css").expect("css"),
            Asset::script("/assets/a.js").expect("js"),
        ]
        .into_iter()
        .collect(),
    )
    .regions(regions)
}

#[test]
fn alternates_follow_canonical_and_keep_consumer_order() {
    let data = shell().alternates(vec![
        Alternate::new(
            lang(),
            ExternalUrl::parse("https://example.com/en/noticias").expect("URL absoluta"),
        ),
        Alternate::x_default(
            ExternalUrl::parse("https://example.com/noticias").expect("URL absoluta"),
        ),
    ]);
    let page = Page::new(&data, View::new(html! { p { (Text::new("corpo")) } }));
    let drawn = page.markup().as_str();
    let canonical = drawn.find("rel=\"canonical\"").expect("canonical");
    let english = drawn
        .find(
            "<link rel=\"alternate\" hreflang=\"pt-BR\" href=\"https://example.com/en/noticias\">",
        )
        .expect("alternate pt-BR");
    let fallback_default = drawn
        .find(
            "<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://example.com/noticias\">",
        )
        .expect("x-default");
    assert!(canonical < english && english < fallback_default);
}

#[test]
fn without_alternates_there_is_no_alternate_link() {
    let page = Page::new(&shell(), View::new(html! { p { (Text::new("corpo")) } }));
    assert!(!page.markup().as_str().contains("rel=\"alternate\""));
}

#[test]
fn open_graph_derives_from_document_data() {
    let image = ExternalUrl::parse("https://example.com/media/capa.png").expect("URL absoluta");
    let data = shell().open_graph(OpenGraph::new().image(image));
    let page = Page::new(&data, View::new(html! { p { (Text::new("corpo")) } }));
    let drawn = page.markup().as_str();
    assert!(drawn.contains("<meta property=\"og:type\" content=\"website\">"));
    assert!(drawn.contains("<meta property=\"og:title\" content=\"Notícias — exemplo\">"));
    assert!(drawn.contains("<meta property=\"og:description\" content=\"as últimas\">"));
    assert!(drawn.contains("<meta property=\"og:url\" content=\"https://example.com/noticias\">"));
    assert!(
        drawn.contains(
            "<meta property=\"og:image\" content=\"https://example.com/media/capa.png\">"
        )
    );
    let description = drawn.find("name=\"description\"").expect("description");
    let open_graph = drawn.find("property=\"og:type\"").expect("og:type");
    assert!(description < open_graph, "OG vem depois da description");
}

#[test]
fn open_graph_without_image_omits_og_image() {
    let data = shell().open_graph(OpenGraph::new());
    let page = Page::new(&data, View::new(html! { p { (Text::new("corpo")) } }));
    assert!(!page.markup().as_str().contains("og:image"));
}

#[test]
fn open_graph_escapes_title() {
    let data = ShellData::new(Text::new("a \"b\" <c>"), Text::new("Título"), lang())
        .open_graph(OpenGraph::new());
    let page = Page::new(&data, View::new(html! { p { (Text::new("corpo")) } }));
    assert!(
        page.markup()
            .as_str()
            .contains("property=\"og:title\" content=\"a &quot;b&quot; &lt;c&gt;\"")
    );
}

#[test]
fn open_graph_kind_is_data_not_a_hardcoded_website() {
    let data = shell().open_graph(OpenGraph::new().kind(OpenGraphKind::Article));
    let page = Page::new(&data, View::new(html! { p { (Text::new("corpo")) } }));
    assert!(
        page.markup()
            .as_str()
            .contains("<meta property=\"og:type\" content=\"article\">")
    );
    let data = shell().open_graph(OpenGraph::new().kind(OpenGraphKind::Product));
    let page = Page::new(&data, View::new(html! { p { (Text::new("corpo")) } }));
    assert!(
        page.markup()
            .as_str()
            .contains("<meta property=\"og:type\" content=\"product\">")
    );
}

#[test]
fn manifest_is_emitted_between_canonical_and_alternates() {
    let manifest = LUrl::new("/manifest.webmanifest").expect("caminho válido");
    let data = shell()
        .alternates(vec![Alternate::x_default(
            ExternalUrl::parse("https://example.com/noticias").expect("URL absoluta"),
        )])
        .manifest(manifest);
    let page = Page::new(&data, View::new(html! { p { (Text::new("corpo")) } }));
    let drawn = page.markup().as_str();
    assert!(drawn.contains("<link rel=\"manifest\" href=\"/manifest.webmanifest\">"));
    let canonical = drawn.find("rel=\"canonical\"").expect("canonical");
    let manifest = drawn.find("rel=\"manifest\"").expect("manifest");
    let alternate = drawn.find("rel=\"alternate\"").expect("alternate");
    assert!(canonical < manifest && manifest < alternate);
}

#[test]
fn manifest_escapes_the_path() {
    let manifest = LUrl::new("/manifest?x=1&y=2").expect("caminho válido");
    let data = shell().manifest(manifest);
    let page = Page::new(&data, View::new(html! { p { (Text::new("corpo")) } }));
    assert!(
        page.markup()
            .as_str()
            .contains("href=\"/manifest?x=1&amp;y=2\"")
    );
}

#[test]
fn icon_and_search_follow_manifest_and_escape() {
    let manifest = LUrl::new("/manifest.webmanifest").expect("caminho válido");
    let icon = LUrl::new("/favicon.ico").expect("caminho válido");
    let search = LUrl::new("/opensearch.xml?x=1&y=2").expect("caminho válido");
    let data = shell()
        .manifest(manifest)
        .icon(icon)
        .search(SearchLink::new(search, Text::new("Buscar <site>")));
    let page = Page::new(&data, View::new(html! { p { (Text::new("corpo")) } }));
    let drawn = page.markup().as_str();
    assert!(drawn.contains("<link rel=\"icon\" href=\"/favicon.ico\">"));
    assert!(drawn.contains(
        "<link rel=\"search\" type=\"application/opensearchdescription+xml\" href=\"/opensearch.xml?x=1&amp;y=2\" title=\"Buscar &lt;site&gt;\">"
    ));
    let manifest = drawn.find("rel=\"manifest\"").expect("manifest");
    let icon = drawn.find("rel=\"icon\"").expect("icon");
    let search = drawn.find("rel=\"search\"").expect("search");
    assert!(manifest < icon && icon < search);
}

#[test]
fn htmx_config_is_safe_and_precedes_assets() {
    let data = shell()
        .assets(
            [
                Asset::style("/assets/a.css").expect("css"),
                Asset::script("/assets/a.js").expect("js"),
            ]
            .into_iter()
            .collect(),
        )
        .htmx_config(HtmxConfig::safe());
    let page = Page::new(&data, View::new(html! { p { (Text::new("corpo")) } }));
    let s = page.markup().as_str();
    let config = s.find("name=\"htmx-config\"").expect("config");
    let css = s.find("rel=\"stylesheet\"").expect("css");
    let js = s.find("type=\"module\"").expect("js");
    assert!(config < css && css < js, "{s}");
    assert!(s.contains("allowEval&quot;:false"));
    assert!(s.contains("includeIndicatorStyles&quot;:false"));
    assert!(s.contains("selfRequestsOnly&quot;:true"));
}
