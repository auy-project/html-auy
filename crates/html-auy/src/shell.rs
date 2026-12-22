//! Shell da página: o que pertence ao documento, não ao fragmento.
//!
//! Aqui vivem os únicos elementos que `html!` recusa: `<html>`, `<head>`, `<title>`, `<link>`,
//! `<script>`, `<h1>` e `<main>` (invariante `shell_only_elements`). O `Page` os emite numa ordem
//! fixa — é essa ordem que mantém o prefixo do `<head>` pequeno; assets seguem a ordem declarada.

use crate::value::AttrValue;

mod assets;
mod data;
mod head;
mod pwa;

pub use assets::*;
pub use data::*;
pub use head::*;
pub use pwa::*;

/// Documento completo: shell + `View`, em bytes na ordem fixa.
///
/// O `Page` não carrega status HTTP nem cabeçalhos: ele é o `<html>` e nada além.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    markup: crate::Markup,
}

impl Page {
    /// Monta o documento.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "contrato: o `Page` consome a `View`"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "a ordem do documento é a garantia; dividir esconde a sequência"
    )]
    #[must_use]
    pub fn new(data: &ShellData<'_>, view: crate::view::View) -> Self {
        use crate::markup::Render;

        let mut out = alloc::string::String::with_capacity(
            1_024usize
                .saturating_add(data.title.as_str().len())
                .saturating_add(view.main().len())
                .saturating_add(
                    data.schemas
                        .iter()
                        .map(|schema| schema.as_str().len())
                        .sum::<usize>(),
                )
                .saturating_add(data.assets.len().saturating_mul(64))
                .saturating_add(data.body_assets.len().saturating_mul(64))
                .saturating_add(view.assets().len().saturating_mul(64))
                .saturating_add(data.alternates.len().saturating_mul(64))
                .saturating_add(data.icon.as_ref().map_or(0, |icon| icon.as_str().len()))
                .saturating_add(data.search.as_ref().map_or(0, |search| {
                    search
                        .href()
                        .as_str()
                        .len()
                        .saturating_add(search.title().as_str().len())
                }))
                .saturating_add(data.hints.len().saturating_mul(64)),
        );

        out.push_str("<!DOCTYPE html><html lang=\"");
        crate::escape::attr(&mut out, data.lang.as_str());
        out.push('"');
        if let Some(dir) = data.dir {
            out.push_str(" dir=\"");
            crate::escape::attr(&mut out, dir.as_str());
            out.push('"');
        }
        data.html_attributes.write(&mut out);
        out.push_str("><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>");
        crate::escape::text(&mut out, data.title.as_str());
        out.push_str("</title>");
        if let Some(description) = &data.description {
            out.push_str("<meta name=\"description\" content=\"");
            crate::escape::attr(&mut out, description.as_str());
            out.push_str("\">");
        }
        if let Some(robots) = data.robots
            && !robots.is_empty()
        {
            out.push_str("<meta name=\"robots\" content=\"");
            robots.write(&mut out);
            out.push_str("\">");
        }
        if let Some(pwa) = &data.pwa {
            out.push_str("<meta name=\"theme-color\" content=\"");
            crate::escape::attr(&mut out, pwa.light().as_str());
            out.push_str("\" media=\"(prefers-color-scheme: light)\">");
            out.push_str("<meta name=\"theme-color\" content=\"");
            crate::escape::attr(&mut out, pwa.dark().as_str());
            out.push_str("\" media=\"(prefers-color-scheme: dark)\">");
            out.push_str("<meta name=\"apple-mobile-web-app-capable\" content=\"yes\">");
        }
        write_open_graph(&mut out, data);
        if let Some(canonical) = &data.canonical {
            out.push_str("<link rel=\"canonical\" href=\"");
            canonical.write_attr(&mut out);
            out.push_str("\">");
        }
        if let Some(manifest) = &data.manifest {
            out.push_str("<link rel=\"manifest\" href=\"");
            crate::escape::attr(&mut out, manifest.as_str());
            out.push_str("\">");
        }
        if let Some(icon) = &data.icon {
            out.push_str("<link rel=\"icon\" href=\"");
            crate::escape::attr(&mut out, icon.as_str());
            out.push_str("\">");
        }
        if let Some(search) = &data.search {
            out.push_str(
                "<link rel=\"search\" type=\"application/opensearchdescription+xml\" href=\"",
            );
            crate::escape::attr(&mut out, search.href().as_str());
            out.push_str("\" title=\"");
            crate::escape::attr(&mut out, search.title().as_str());
            out.push_str("\">");
        }
        write_alternates(&mut out, &data.alternates);
        crate::hint::write(&mut out, &data.hints);
        if let Some(config) = data.htmx_config {
            out.push_str("<meta name=\"htmx-config\" content=\"");
            crate::escape::attr(&mut out, config.json());
            out.push_str("\">");
        }

        for asset in data.assets.iter().copied().chain(
            view.assets()
                .iter()
                .copied()
                .filter(|asset| !data.assets.contains(asset)),
        ) {
            write_asset(&mut out, asset);
        }
        for schema in &data.schemas {
            schema.render_to(&mut out);
        }

        out.push_str("</head><body");
        data.body_attributes.write(&mut out);
        out.push('>');
        if let Some(skip) = &data.skip {
            out.push_str("<a class=\"skip-link\" href=\"#");
            crate::escape::attr(&mut out, data.main_id.as_str());
            out.push_str("\">");
            crate::escape::text(&mut out, skip.as_str());
            out.push_str("</a>");
        }
        // Região viva persistente (SC 4.1.3): vazia no primeiro render, preenchida por swap.
        out.push_str("<div id=\"");
        crate::escape::attr(&mut out, data.status_id.as_str());
        out.push_str("\" role=\"status\" aria-atomic=\"true\"></div>");
        if let Some(noscript) = &data.noscript {
            out.push_str("<noscript>");
            crate::escape::text(&mut out, noscript.as_str());
            out.push_str("</noscript>");
        }
        if let Some(header) = &data.regions.header {
            out.push_str(header.as_str());
        }
        if let Some(help) = &data.help {
            out.push_str(help.as_str());
        }
        if let Some(before_main) = &data.regions.before_main {
            out.push_str(before_main.as_str());
        }
        out.push_str("<main id=\"");
        crate::escape::attr(&mut out, data.main_id.as_str());
        out.push_str("\" tabindex=\"-1\">");
        if !view.owns_heading() {
            out.push_str("<h1>");
            crate::escape::text(&mut out, data.heading.as_str());
            out.push_str("</h1>");
        }
        out.push_str(view.main().as_str());
        out.push_str("</main>");
        if let Some(after_main) = &data.regions.after_main {
            out.push_str(after_main.as_str());
        }
        if let Some(footer) = &data.regions.footer {
            out.push_str(footer.as_str());
        }
        for modal in view.modals() {
            out.push_str(modal.as_str());
        }
        for asset in data.body_assets.iter().copied() {
            write_asset(&mut out, asset);
        }
        out.push_str("</body></html>");

        Self {
            markup: crate::Markup(out),
        }
    }

    /// O HTML do documento.
    #[must_use]
    pub const fn markup(&self) -> &crate::Markup {
        &self.markup
    }

    /// O HTML do documento, consumindo o `Page`.
    #[must_use]
    pub fn into_markup(self) -> crate::Markup {
        self.markup
    }
}

/// Escreve um asset na forma canônica; a posição (head/body) é decidida por quem chama.
fn write_asset(out: &mut alloc::string::String, asset: Asset) {
    match asset.kind() {
        AssetKind::Style => {
            out.push_str("<link rel=\"stylesheet\" href=\"");
            crate::escape::attr(out, asset.href());
            out.push('"');
            if let Some(integrity) = asset.integrity() {
                out.push_str(" integrity=\"");
                integrity.write_attr(out);
                out.push('"');
            }
            if let Some(mode) = asset.crossorigin() {
                out.push_str(" crossorigin=\"");
                out.push_str(mode.as_str());
                out.push('"');
            }
            if let Some(media) = asset.media() {
                out.push_str(" media=\"");
                media.write_attr(out);
                out.push('"');
            }
            out.push('>');
        }
        AssetKind::Script => {
            out.push_str("<script");
            if asset.is_module() {
                out.push_str(" type=\"module\"");
            }
            out.push_str(" defer src=\"");
            crate::escape::attr(out, asset.href());
            out.push('"');
            if let Some(integrity) = asset.integrity() {
                out.push_str(" integrity=\"");
                integrity.write_attr(out);
                out.push('"');
            }
            if let Some(mode) = asset.crossorigin() {
                out.push_str(" crossorigin=\"");
                out.push_str(mode.as_str());
                out.push('"');
            }
            out.push_str("></script>");
        }
    }
}

/// `og:*` derivado do documento; só a imagem é dado próprio do [`OpenGraph`].
fn write_open_graph(out: &mut alloc::string::String, data: &ShellData<'_>) {
    let Some(open_graph) = &data.open_graph else {
        return;
    };
    out.push_str("<meta property=\"og:type\" content=\"");
    out.push_str(open_graph.get_kind().as_str());
    out.push_str("\"><meta property=\"og:title\" content=\"");
    crate::escape::attr(out, data.title.as_str());
    out.push_str("\">");
    if let Some(description) = &data.description {
        out.push_str("<meta property=\"og:description\" content=\"");
        crate::escape::attr(out, description.as_str());
        out.push_str("\">");
    }
    if let Some(canonical) = &data.canonical {
        out.push_str("<meta property=\"og:url\" content=\"");
        canonical.write_attr(out);
        out.push_str("\">");
    }
    if let Some(image) = open_graph.get_image() {
        out.push_str("<meta property=\"og:image\" content=\"");
        image.write_attr(out);
        out.push_str("\">");
    }
}

/// `link rel="alternate"` na ordem do consumidor.
fn write_alternates(out: &mut alloc::string::String, alternates: &[Alternate<'_>]) {
    for alternate in alternates {
        let hreflang = alternate.hreflang();
        out.push_str("<link rel=\"alternate\" hreflang=\"");
        crate::escape::attr(out, hreflang.as_str());
        out.push_str("\" href=\"");
        alternate.href().write_attr(out);
        out.push_str("\">");
    }
}
