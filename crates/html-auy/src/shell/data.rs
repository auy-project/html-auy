//! `ShellData`: os dados que o Page precisa e nada que ele decide.

use alloc::vec::Vec;

use super::{
    Alternate, Assets, HtmxConfig, OpenGraph, Pwa, Regions, Robots, RootAttributes, SearchLink,
};

/// Dados do documento: tudo o que o `Page` precisa e nada que ele decida por você.
///
/// O `<h1>` é **aqui**, não na view: o shell é dono do documento e da hierarquia de títulos
/// (`single_h1`, `main_unique`). O `h1` é emitido aqui por padrão; uma view pode declarar o seu
/// quando o consumidor monta o shell, e o `audit` cobra a contagem final. A view começa no conteúdo
/// do `<main>`.
#[derive(Debug, Clone)]
pub struct ShellData<'a> {
    pub(crate) title: crate::msg::Text<'a>,
    pub(crate) heading: crate::msg::Text<'a>,
    pub(crate) main_id: crate::value::Id<'static>,
    pub(crate) status_id: crate::value::Id<'static>,
    pub(crate) lang: crate::value::Lang,
    pub(crate) description: Option<crate::msg::Text<'a>>,
    pub(crate) robots: Option<Robots>,
    pub(crate) canonical: Option<crate::value::ExternalUrl<'a>>,
    pub(crate) pwa: Option<Pwa<'a>>,
    pub(crate) manifest: Option<crate::value::LUrl<'a>>,
    pub(crate) icon: Option<crate::value::LUrl<'a>>,
    pub(crate) search: Option<SearchLink<'a>>,
    pub(crate) dir: Option<crate::value::Dir>,
    pub(crate) schemas: Vec<crate::value::JsonLd>,
    pub(crate) assets: Assets,
    pub(crate) body_assets: Assets,
    pub(crate) html_attributes: RootAttributes,
    pub(crate) body_attributes: RootAttributes,
    pub(crate) regions: Regions,
    pub(crate) skip: Option<crate::msg::Text<'a>>,
    pub(crate) help: Option<crate::Markup>,
    pub(crate) noscript: Option<crate::msg::Text<'a>>,
    pub(crate) alternates: Vec<Alternate<'a>>,
    pub(crate) open_graph: Option<OpenGraph<'a>>,
    pub(crate) htmx_config: Option<HtmxConfig>,
    pub(crate) hints: Vec<crate::hint::Hint<'a>>,
}

impl<'a> ShellData<'a> {
    /// Documento mínimo: título, `h1` e idioma.
    #[must_use]
    pub fn new(
        title: crate::msg::Text<'a>,
        heading: crate::msg::Text<'a>,
        lang: crate::value::Lang,
    ) -> Self {
        Self {
            title,
            heading,
            main_id: crate::value::Id::new("main"),
            status_id: crate::value::Id::new("status"),
            lang,
            description: None,
            robots: None,
            pwa: None,
            canonical: None,
            manifest: None,
            icon: None,
            search: None,
            dir: None,
            schemas: Vec::new(),
            assets: Assets::new(),
            body_assets: Assets::new(),
            html_attributes: RootAttributes::new(),
            body_attributes: RootAttributes::new(),
            regions: Regions::new(),
            skip: None,
            help: None,
            noscript: None,
            alternates: Vec::new(),
            open_graph: None,
            htmx_config: None,
            hints: Vec::new(),
        }
    }

    /// Texto do skip link (o crate não conhece locale: sem texto, o link não é emitido).
    ///
    /// O link é o **primeiro focável** do documento e aponta para o `<main id="main">` (SC 2.4.1).
    #[must_use]
    pub const fn skip(mut self, text: crate::msg::Text<'a>) -> Self {
        self.skip = Some(text);
        self
    }

    /// Bloco de ajuda do documento, emitido **depois do header e antes do `<main>`**.
    ///
    /// O slot fixo é o que torna a ajuda consistente entre páginas (SC 3.2.6): o consumidor decide
    /// o conteúdo, o shell decide a posição. Sem chamada, nada é emitido.
    #[must_use]
    pub fn help(mut self, help: crate::Markup) -> Self {
        self.help = Some(help);
        self
    }

    /// `<meta name="description">`.
    #[must_use]
    pub const fn description(mut self, text: crate::msg::Text<'a>) -> Self {
        self.description = Some(text);
        self
    }

    /// `<meta name="robots">` com diretivas em ordem canônica, após `description`.
    #[must_use]
    pub const fn robots(mut self, robots: Robots) -> Self {
        self.robots = Some(robots);
        self
    }

    /// Metadados PWA tipados (dois `theme-color` e `apple-mobile-web-app-capable`).
    #[must_use]
    pub fn pwa(mut self, pwa: Pwa<'a>) -> Self {
        self.pwa = Some(pwa);
        self
    }

    /// `<link rel="canonical">`.
    #[must_use]
    pub const fn canonical(mut self, url: crate::value::ExternalUrl<'a>) -> Self {
        self.canonical = Some(url);
        self
    }

    /// `<link rel="manifest">`.
    #[must_use]
    pub fn manifest(mut self, manifest: crate::value::LUrl<'a>) -> Self {
        self.manifest = Some(manifest);
        self
    }

    /// `<link rel="icon">`.
    #[must_use]
    pub fn icon(mut self, icon: crate::value::LUrl<'a>) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `<link rel="search">` para um descritor `OpenSearch`.
    #[must_use]
    pub fn search(mut self, search: SearchLink<'a>) -> Self {
        self.search = Some(search);
        self
    }

    /// Soma hints ao documento, deduplicando por igualdade.
    ///
    /// Para substituir a lista, use [`ShellData::replace_hints`].
    #[must_use]
    pub fn hints(mut self, hints: impl IntoIterator<Item = crate::hint::Hint<'a>>) -> Self {
        for hint in hints {
            self.push_hint(hint);
        }
        self
    }

    /// Um hint, para encadear casos isolados.
    #[must_use]
    pub fn hint(mut self, hint: crate::hint::Hint<'a>) -> Self {
        self.push_hint(hint);
        self
    }

    /// Substitui todos os hints, explicitamente, mantendo a deduplicação.
    #[must_use]
    pub fn replace_hints(mut self, hints: impl IntoIterator<Item = crate::hint::Hint<'a>>) -> Self {
        self.hints.clear();
        for hint in hints {
            self.push_hint(hint);
        }
        self
    }

    fn push_hint(&mut self, hint: crate::hint::Hint<'a>) {
        if !self.hints.contains(&hint) {
            self.hints.push(hint);
        }
    }

    /// Conteúdo de fallback em `<noscript>`, emitido no início do `<body>`.
    ///
    /// O texto é escapado na emissão; use uma mensagem simples, não markup. O `<noscript>` fica
    /// depois do skip link e da região viva, preservando o skip link como primeiro focável.
    #[must_use]
    pub const fn noscript(mut self, text: crate::msg::Text<'a>) -> Self {
        self.noscript = Some(text);
        self
    }

    /// `dir` do `<html>`.
    #[must_use]
    pub const fn dir(mut self, dir: crate::value::Dir) -> Self {
        self.dir = Some(dir);
        self
    }

    /// Soma blocos JSON-LD ao grafo da página, na ordem recebida.
    ///
    /// O merge de grafo (site + página, `@id`) é do root; aqui não há substituição
    /// silenciosa: para trocar o grafo, use [`ShellData::replace_schemas`].
    #[must_use]
    pub fn schemas(mut self, schemas: impl IntoIterator<Item = crate::value::JsonLd>) -> Self {
        self.schemas.extend(schemas);
        self
    }

    /// Um bloco JSON-LD a mais no grafo da página.
    #[must_use]
    pub fn schema(mut self, schema: crate::value::JsonLd) -> Self {
        self.schemas.push(schema);
        self
    }

    /// Substitui o grafo JSON-LD da página, explicitamente.
    #[must_use]
    pub fn replace_schemas(
        mut self,
        schemas: impl IntoIterator<Item = crate::value::JsonLd>,
    ) -> Self {
        self.schemas = schemas.into_iter().collect();
        self
    }

    /// Soma versões do documento em outros idiomas, após o `canonical`.
    ///
    /// Sem chamada, nenhum `link rel="alternate"` é emitido: i18n é opcional.
    /// Para substituir a lista, use [`ShellData::replace_alternates`].
    #[must_use]
    pub fn alternates(mut self, alternates: impl IntoIterator<Item = Alternate<'a>>) -> Self {
        self.alternates.extend(alternates);
        self
    }

    /// Substitui as versões alternativas, explicitamente.
    #[must_use]
    pub fn replace_alternates(
        mut self,
        alternates: impl IntoIterator<Item = Alternate<'a>>,
    ) -> Self {
        self.alternates = alternates.into_iter().collect();
        self
    }

    /// Metadados Open Graph derivados do documento.
    #[must_use]
    pub const fn open_graph(mut self, open_graph: OpenGraph<'a>) -> Self {
        self.open_graph = Some(open_graph);
        self
    }

    /// Configuração segura do htmx, emitida antes de qualquer asset.
    #[must_use]
    pub const fn htmx_config(mut self, config: HtmxConfig) -> Self {
        self.htmx_config = Some(config);
        self
    }

    /// Soma assets ao documento (a view soma os dela), sem duplicar.
    ///
    /// Para substituir o conjunto, use [`ShellData::replace_assets`].
    #[must_use]
    pub fn assets(mut self, assets: Assets) -> Self {
        self.assets.extend(assets);
        self
    }

    /// Substitui os assets do documento, explicitamente.
    #[must_use]
    pub fn replace_assets(mut self, assets: Assets) -> Self {
        self.assets = assets;
        self
    }

    /// Atributos globais de `<html>` (classe e `data-*`).
    #[must_use]
    pub fn html_attributes(mut self, attributes: RootAttributes) -> Self {
        self.html_attributes = attributes;
        self
    }

    /// Atributos globais de `<body>` (classe e `data-*`).
    #[must_use]
    pub fn body_attributes(mut self, attributes: RootAttributes) -> Self {
        self.body_attributes = attributes;
        self
    }

    /// `<main id="…" tabindex="-1">` e o destino do skip link.
    ///
    /// O padrão é `main`; alterar o id move o link de salto junto, sem segundo alvo manual.
    #[must_use]
    pub fn main_id(mut self, id: crate::value::Id<'static>) -> Self {
        self.main_id = id;
        self
    }

    /// `id` da região viva persistente (`role="status"`), alvo de `PartialResponse::live_region`.
    ///
    /// O padrão é `status`; alterar move o alvo do anúncio sem criar uma segunda região viva.
    #[must_use]
    pub fn status_id(mut self, id: crate::value::Id<'static>) -> Self {
        self.status_id = id;
        self
    }

    /// Assets emitidos no fim do `<body>`, depois de modais, na ordem declarada.
    ///
    /// Diferente de [`ShellData::assets`], que emite no `<head>`; repetir um asset já
    /// declarado no head não é deduplicado entre posições — cada posição é explícita.
    #[must_use]
    pub fn body_assets(mut self, assets: Assets) -> Self {
        self.body_assets.extend(assets);
        self
    }

    /// Substitui os assets de fim de corpo, explicitamente.
    #[must_use]
    pub fn replace_body_assets(mut self, assets: Assets) -> Self {
        self.body_assets = assets;
        self
    }

    /// Regiões já configuradas no shell.
    #[must_use]
    pub const fn get_regions(&self) -> &Regions {
        &self.regions
    }

    /// Regiões do shell.
    #[must_use]
    pub fn regions(mut self, regions: Regions) -> Self {
        self.regions = regions;
        self
    }
}
