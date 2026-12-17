//! Shell da página: o que pertence ao documento, não ao fragmento.
//!
//! Aqui vivem os únicos elementos que `html!` recusa: `<html>`, `<head>`, `<title>`, `<link>`,
//! `<script>`, `<h1>` e `<main>` (invariante `shell_only_elements`). O `Page` os emite numa ordem
//! fixa — é essa ordem que mantém o prefixo do `<head>` pequeno; assets seguem a ordem declarada.

use crate::hint::CrossOrigin;
use crate::value::{AttrValue, Integrity};
use alloc::vec::Vec;

/// Espécie de asset declarado pelo consumidor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AssetKind {
    /// `link rel="stylesheet"`.
    Style,
    /// `script` (módulo ou clássico).
    Script,
}

/// Asset declarado: caminho validado e ordem de emissão preservada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Asset {
    kind: AssetKind,
    href: &'static str,
    media: Option<crate::value::Media<'static>>,
    module: bool,
    integrity: Option<Integrity<'static>>,
    crossorigin: Option<CrossOrigin>,
}

impl Asset {
    /// Folha de estilo do próprio site (`/assets/app.css`).
    #[must_use]
    pub fn style(href: &'static str) -> Option<Self> {
        Self::internal(AssetKind::Style, href, None, false)
    }

    /// Folha de estilo condicionada por `media` (por exemplo `print`), sem bloquear a tela.
    #[must_use]
    pub fn style_media(href: &'static str, media: crate::value::Media<'static>) -> Option<Self> {
        if media.is_empty() {
            return None;
        }
        Self::internal(AssetKind::Style, href, Some(media), false)
    }

    /// Módulo JavaScript do próprio site (`/assets/app.js`).
    #[must_use]
    pub fn script(href: &'static str) -> Option<Self> {
        Self::internal(AssetKind::Script, href, None, true)
    }

    /// Script clássico do próprio site (sem `type="module"`).
    #[must_use]
    pub fn classic_script(href: &'static str) -> Option<Self> {
        Self::internal(AssetKind::Script, href, None, false)
    }

    /// Folha de estilo externa (`https://cdn.example/...`), com SRI e CORS obrigatórios.
    #[must_use]
    pub fn external_style(
        href: &'static str,
        integrity: Integrity<'static>,
        crossorigin: CrossOrigin,
    ) -> Option<Self> {
        Self::external(AssetKind::Style, href, false, integrity, crossorigin)
    }

    /// Módulo JavaScript externo, com SRI e CORS obrigatórios.
    #[must_use]
    pub fn external_script(
        href: &'static str,
        integrity: Integrity<'static>,
        crossorigin: CrossOrigin,
    ) -> Option<Self> {
        Self::external(AssetKind::Script, href, true, integrity, crossorigin)
    }

    /// Script clássico externo, com SRI e CORS obrigatórios.
    #[must_use]
    pub fn external_classic_script(
        href: &'static str,
        integrity: Integrity<'static>,
        crossorigin: CrossOrigin,
    ) -> Option<Self> {
        Self::external(AssetKind::Script, href, false, integrity, crossorigin)
    }

    fn internal(
        kind: AssetKind,
        href: &'static str,
        media: Option<crate::value::Media<'static>>,
        module: bool,
    ) -> Option<Self> {
        if crate::value::valid_path(href) {
            Some(Self {
                kind,
                href,
                media,
                module,
                integrity: None,
                crossorigin: None,
            })
        } else {
            None
        }
    }

    fn external(
        kind: AssetKind,
        href: &'static str,
        module: bool,
        integrity: Integrity<'static>,
        crossorigin: CrossOrigin,
    ) -> Option<Self> {
        crate::value::ExternalUrl::parse(href)?;
        Some(Self {
            kind,
            href,
            media: None,
            module,
            integrity: Some(integrity),
            crossorigin: Some(crossorigin),
        })
    }

    /// A espécie.
    #[must_use]
    pub const fn kind(&self) -> AssetKind {
        self.kind
    }

    /// O caminho emitido.
    #[must_use]
    pub const fn href(&self) -> &'static str {
        self.href
    }

    /// O `media` (só faz sentido em folha de estilo).
    #[must_use]
    pub const fn media(&self) -> Option<crate::value::Media<'static>> {
        self.media
    }

    /// `true` para script com `type="module"`.
    #[must_use]
    pub const fn is_module(&self) -> bool {
        self.module
    }

    /// Anexa SRI e modo CORS a um asset da própria origem.
    #[must_use]
    pub const fn with_integrity(
        mut self,
        integrity: Integrity<'static>,
        crossorigin: CrossOrigin,
    ) -> Self {
        self.integrity = Some(integrity);
        self.crossorigin = Some(crossorigin);
        self
    }

    /// O SRI, quando presente.
    #[must_use]
    pub const fn integrity(&self) -> Option<Integrity<'static>> {
        self.integrity
    }

    /// O modo CORS, quando presente.
    #[must_use]
    pub const fn crossorigin(&self) -> Option<CrossOrigin> {
        self.crossorigin
    }
}

/// Assets declarados, sem repetição e **na ordem em que foram definidos**.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Assets {
    items: Vec<Asset>,
}

impl Assets {
    /// Conjunto vazio.
    #[must_use]
    pub const fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Adiciona no fim; repetido não muda a ordem.
    pub fn insert(&mut self, asset: Asset) {
        if !self.items.contains(&asset) {
            self.items.push(asset);
        }
    }

    /// Acrescenta os assets de outro conjunto, preservando a ordem.
    pub fn extend(&mut self, assets: impl IntoIterator<Item = Asset>) {
        for asset in assets {
            self.insert(asset);
        }
    }

    /// Acrescenta assets já validados, ignorando os que falharam na construção.
    ///
    /// É o caminho para `[Asset::style(…), Asset::script(…)]` sem `flatten` manual; o `Option`
    /// continua visível na construção, só não vira ruído no ponto de composição.
    pub fn extend_options(&mut self, assets: impl IntoIterator<Item = Option<Asset>>) {
        for asset in assets.into_iter().flatten() {
            self.insert(asset);
        }
    }

    /// Itera na ordem declarada.
    pub fn iter(&self) -> core::slice::Iter<'_, Asset> {
        self.items.iter()
    }

    /// Quantidade.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.items.len()
    }

    /// `true` se vazio.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// `true` se o asset já foi declarado.
    #[must_use]
    pub fn contains(&self, asset: &Asset) -> bool {
        self.items.contains(asset)
    }
}

impl FromIterator<Asset> for Assets {
    fn from_iter<T: IntoIterator<Item = Asset>>(iter: T) -> Self {
        let mut assets = Self::new();
        assets.extend(iter);
        assets
    }
}

impl FromIterator<Option<Asset>> for Assets {
    fn from_iter<T: IntoIterator<Item = Option<Asset>>>(iter: T) -> Self {
        let mut assets = Self::new();
        assets.extend_options(iter);
        assets
    }
}

impl<'a> IntoIterator for &'a Assets {
    type Item = &'a Asset;
    type IntoIter = core::slice::Iter<'a, Asset>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl IntoIterator for Assets {
    type Item = Asset;
    type IntoIter = alloc::vec::IntoIter<Asset>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

/// Atributo `data-*` de configuração global do documento.
///
/// O nome é validado porque o shell não passa pelo `html!`; o valor é escapado na emissão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataAttr {
    name: &'static str,
    value: &'static str,
}

impl DataAttr {
    /// Cria `data-…`; o nome precisa ser `data-` + segmentos `[a-z0-9]` separados por `-`.
    #[must_use]
    pub fn new(name: &'static str, value: &'static str) -> Option<Self> {
        let rest = name.strip_prefix("data-")?;
        if rest.is_empty()
            || !rest.split('-').all(|segment| {
                !segment.is_empty()
                    && segment
                        .chars()
                        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())
            })
        {
            return None;
        }
        Some(Self { name, value })
    }

    /// O nome completo (`data-…`).
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

/// Atributos globais de `<html>` ou `<body>`: classe e `data-*`.
///
/// A ordem é a de declaração: primeira a classe, depois os `data-*` na ordem em que entraram.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RootAttributes {
    class: crate::value::Class,
    data: Vec<DataAttr>,
}

impl RootAttributes {
    /// Sem atributos.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Classe global (ex.: `dark` do Tailwind).
    #[must_use]
    pub fn class(mut self, class: crate::value::Class) -> Self {
        self.class = class;
        self
    }

    /// Um `data-*`; repetir o mesmo nome substitui o valor.
    #[must_use]
    pub fn data(mut self, attr: DataAttr) -> Self {
        if let Some(existing) = self.data.iter_mut().find(|item| item.name == attr.name) {
            *existing = attr;
        } else {
            self.data.push(attr);
        }
        self
    }

    /// `true` se não há classe nem `data-*`.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.class.is_empty() && self.data.is_empty()
    }

    fn write(&self, out: &mut alloc::string::String) {
        if !self.class.is_empty() {
            out.push_str(" class=\"");
            self.class.write_attr(out);
            out.push('"');
        }
        for attr in &self.data {
            out.push(' ');
            out.push_str(attr.name);
            out.push_str("=\"");
            crate::escape::attr(out, attr.value);
            out.push('"');
        }
    }
}

/// Versão do documento em outro idioma (`<link rel="alternate" hreflang="…">`).
///
/// O `href` é uma URL absoluta (`http`/`https`): o Google exige `hreflang` totalmente qualificado.
/// A ordem de emissão é a do `Vec`, como em [`ShellData::schemas`] — quem decide é o consumidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alternate<'a> {
    hreflang: crate::value::Hreflang,
    href: crate::value::ExternalUrl<'a>,
}

impl<'a> Alternate<'a> {
    /// Versão no idioma `lang`.
    #[must_use]
    pub const fn new(lang: crate::value::Lang, href: crate::value::ExternalUrl<'a>) -> Self {
        Self {
            hreflang: crate::value::Hreflang::Lang(lang),
            href,
        }
    }

    /// Versão de fallback (`x-default`).
    #[must_use]
    pub const fn x_default(href: crate::value::ExternalUrl<'a>) -> Self {
        Self {
            hreflang: crate::value::Hreflang::XDefault,
            href,
        }
    }

    /// O `hreflang` emitido.
    #[must_use]
    pub const fn hreflang(&self) -> crate::value::Hreflang {
        self.hreflang
    }

    /// O `href` emitido.
    #[must_use]
    pub const fn href(&self) -> &crate::value::ExternalUrl<'a> {
        &self.href
    }
}

/// `og:type` aceito pelo crate.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum OpenGraphKind {
    /// `website` (padrão).
    #[default]
    Website,
    /// `article`.
    Article,
    /// `product`.
    Product,
}

impl OpenGraphKind {
    /// O valor emitido em `og:type`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Website => "website",
            Self::Article => "article",
            Self::Product => "product",
        }
    }
}

/// Metadados Open Graph derivados do documento.
///
/// `og:type`, `og:title`, `og:description`, `og:url` e `og:image` saem dos dados que o shell já
/// tem; só a imagem precisa ser declarada. Sem [`ShellData::open_graph`], nenhuma tag `og:*` é
/// emitida.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenGraph<'a> {
    kind: OpenGraphKind,
    image: Option<crate::value::ExternalUrl<'a>>,
}

impl<'a> OpenGraph<'a> {
    /// Sem imagem (`og:image` não é emitido); `og:type` é `website`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            kind: OpenGraphKind::Website,
            image: None,
        }
    }

    /// `og:type`.
    #[must_use]
    pub const fn kind(mut self, kind: OpenGraphKind) -> Self {
        self.kind = kind;
        self
    }

    /// `og:image`.
    #[must_use]
    pub const fn image(mut self, image: crate::value::ExternalUrl<'a>) -> Self {
        self.image = Some(image);
        self
    }

    /// O `og:type` declarado.
    #[must_use]
    pub const fn get_kind(&self) -> OpenGraphKind {
        self.kind
    }

    /// A imagem declarada.
    #[must_use]
    pub const fn get_image(&self) -> Option<&crate::value::ExternalUrl<'a>> {
        self.image.as_ref()
    }
}

/// Regiões fixas do shell.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Regions {
    /// Cabeçalho do site (`<header>`), emitido antes do `<main>`.
    header: Option<crate::Markup>,
    /// Conteúdo entre o header e o `<main>`: breadcrumb (`<nav>`), `<aside>`, avisos.
    before_main: Option<crate::Markup>,
    /// Conteúdo entre o `<main>` e o footer: `<aside>`, navegação secundária.
    after_main: Option<crate::Markup>,
    /// Rodapé do site (`<footer>`), emitido depois do `<main>`.
    footer: Option<crate::Markup>,
}

impl Regions {
    /// Construtor vazio (o mesmo que `Default`).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Cabeçalho do site.
    #[must_use]
    pub fn header(mut self, header: crate::Markup) -> Self {
        self.header = Some(header);
        self
    }

    /// Conteúdo entre o header e o `<main>` (breadcrumb, aviso, `<aside>`).
    #[must_use]
    pub fn before_main(mut self, content: crate::Markup) -> Self {
        self.before_main = Some(content);
        self
    }

    /// Conteúdo entre o `<main>` e o footer.
    #[must_use]
    pub fn after_main(mut self, content: crate::Markup) -> Self {
        self.after_main = Some(content);
        self
    }

    /// Rodapé do site.
    #[must_use]
    pub fn footer(mut self, footer: crate::Markup) -> Self {
        self.footer = Some(footer);
        self
    }
}

/// Configuração segura do htmx, emitida como `<meta name="htmx-config">`.
///
/// O crate não emite `hx-*`; este tipo só fixa as opções que impedem eval, scripts injetados,
/// `<style>` inline e requests cross-origin. Quem não vendoriza htmx não chama o builder.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct HtmxConfig;

impl HtmxConfig {
    /// Configuração fixa e segura.
    #[must_use]
    pub const fn safe() -> Self {
        Self
    }

    /// O JSON emitido no `content`.
    #[must_use]
    pub const fn json(&self) -> &'static str {
        r#"{"allowEval":false,"allowScriptTags":false,"includeIndicatorStyles":false,"selfRequestsOnly":true,"withCredentials":false,"historyCacheSize":0,"timeout":10000}"#
    }
}

/// Diretiva aceita em `<meta name="robots">`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RobotsDirective {
    /// `index`.
    Index,
    /// `noindex`.
    NoIndex,
    /// `follow`.
    Follow,
    /// `nofollow`.
    NoFollow,
    /// `noarchive`.
    NoArchive,
}

impl RobotsDirective {
    /// Todas as diretivas, na ordem canônica de emissão.
    pub const ALL: [Self; 5] = [
        Self::Index,
        Self::NoIndex,
        Self::Follow,
        Self::NoFollow,
        Self::NoArchive,
    ];

    /// O token canônico.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Index => "index",
            Self::NoIndex => "noindex",
            Self::Follow => "follow",
            Self::NoFollow => "nofollow",
            Self::NoArchive => "noarchive",
        }
    }

    /// Analisa um token canônico; qualquer outro texto falha.
    #[must_use]
    pub fn parse(input: &str) -> Option<Self> {
        let token = input.trim();
        Self::ALL
            .into_iter()
            .find(|directive| directive.as_str() == token)
    }
}

/// Conjunto canônico de diretivas `robots`: sem duplicatas e sem contradição.
///
/// `index`/`noindex` e `follow`/`nofollow` são mutuamente exclusivos: a última diretiva
/// declarada no par vence. A emissão segue [`RobotsDirective::ALL`], não a ordem de entrada.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Robots(u8);

impl Robots {
    const INDEX: u8 = 1;
    const NO_INDEX: u8 = 2;
    const FOLLOW: u8 = 4;
    const NO_FOLLOW: u8 = 8;
    const NO_ARCHIVE: u8 = 16;

    /// Conjunto vazio: nenhum `meta name="robots"` é emitido.
    #[must_use]
    pub const fn new() -> Self {
        Self(0)
    }

    /// Acrescenta uma diretiva, substituindo a oposta no mesmo par.
    #[must_use]
    pub const fn with(mut self, directive: RobotsDirective) -> Self {
        match directive {
            RobotsDirective::Index => {
                self.0 &= !Self::NO_INDEX;
                self.0 |= Self::INDEX;
            }
            RobotsDirective::NoIndex => {
                self.0 &= !Self::INDEX;
                self.0 |= Self::NO_INDEX;
            }
            RobotsDirective::Follow => {
                self.0 &= !Self::NO_FOLLOW;
                self.0 |= Self::FOLLOW;
            }
            RobotsDirective::NoFollow => {
                self.0 &= !Self::FOLLOW;
                self.0 |= Self::NO_FOLLOW;
            }
            RobotsDirective::NoArchive => self.0 |= Self::NO_ARCHIVE,
        }
        self
    }

    /// Analisa uma lista separada por vírgula; diretiva desconhecida falha inteira.
    #[must_use]
    pub fn parse(input: &str) -> Option<Self> {
        if input.trim().is_empty() {
            return None;
        }
        let mut robots = Self::new();
        for token in input.split(',') {
            robots = robots.with(RobotsDirective::parse(token)?);
        }
        Some(robots)
    }

    /// `true` se nenhuma diretiva foi declarada.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0 == 0
    }

    fn write(self, out: &mut alloc::string::String) {
        let mut first = true;
        for directive in RobotsDirective::ALL {
            if self.has(directive) {
                if !first {
                    out.push_str(", ");
                }
                out.push_str(directive.as_str());
                first = false;
            }
        }
    }

    /// `true` se a diretiva está no conjunto.
    #[must_use]
    pub const fn has(self, directive: RobotsDirective) -> bool {
        let bit = match directive {
            RobotsDirective::Index => Self::INDEX,
            RobotsDirective::NoIndex => Self::NO_INDEX,
            RobotsDirective::Follow => Self::FOLLOW,
            RobotsDirective::NoFollow => Self::NO_FOLLOW,
            RobotsDirective::NoArchive => Self::NO_ARCHIVE,
        };
        self.0 & bit != 0
    }
}

impl FromIterator<RobotsDirective> for Robots {
    fn from_iter<T: IntoIterator<Item = RobotsDirective>>(iter: T) -> Self {
        let mut robots = Self::new();
        for directive in iter {
            robots = robots.with(directive);
        }
        robots
    }
}

/// Intenção de um ícone do manifesto PWA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IconPurpose {
    /// `any`: ícone normal.
    Any,
    /// `maskable`: área segura para máscara do sistema.
    Maskable,
    /// `monochrome`: ícone monocromático com máscara.
    Monochrome,
}

impl IconPurpose {
    /// Todas as intenções, na ordem canônica.
    pub const ALL: [Self; 3] = [Self::Any, Self::Maskable, Self::Monochrome];

    /// O token do manifesto.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::Maskable => "maskable",
            Self::Monochrome => "monochrome",
        }
    }
}

/// Dimensão quadrada de um ícone de manifesto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IconSize {
    width: u16,
    height: u16,
}

impl IconSize {
    /// Ícone de 192×192.
    pub const PX192: Self = Self {
        width: 192,
        height: 192,
    };
    /// Ícone de 512×512.
    pub const PX512: Self = Self {
        width: 512,
        height: 512,
    };

    /// Recusa dimensão zero.
    #[must_use]
    pub const fn new(width: u16, height: u16) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        Some(Self { width, height })
    }

    /// Largura em pixels.
    #[must_use]
    pub const fn width(&self) -> u16 {
        self.width
    }

    /// Altura em pixels.
    #[must_use]
    pub const fn height(&self) -> u16 {
        self.height
    }

    /// Escreve `LxL` no formato do manifesto.
    pub fn write(&self, out: &mut alloc::string::String) {
        use core::fmt::Write as _;
        let _written = write!(out, "{}x{}", self.width, self.height);
    }
}

/// Ícone tipado para o manifesto PWA; `<link rel="icon">` é declarado em [`ShellData::icon`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PwaIcon<'a> {
    src: crate::value::Src<'a>,
    size: IconSize,
    purpose: IconPurpose,
}

impl<'a> PwaIcon<'a> {
    /// Caminho validado, dimensão e intenção são obrigatórios.
    #[must_use]
    pub const fn new(src: crate::value::Src<'a>, size: IconSize, purpose: IconPurpose) -> Self {
        Self { src, size, purpose }
    }

    /// O `src` do manifesto.
    #[must_use]
    pub const fn src(&self) -> crate::value::Src<'a> {
        self.src
    }

    /// A dimensão do manifesto.
    #[must_use]
    pub const fn size(&self) -> IconSize {
        self.size
    }

    /// A intenção do manifesto.
    #[must_use]
    pub const fn purpose(&self) -> IconPurpose {
        self.purpose
    }
}

/// Service worker do site: caminho fixo, sem hash de build.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct ServiceWorker;

impl ServiceWorker {
    /// A única URL aceita. Cache e `no-cache` são decisão do consumidor.
    pub const PATH: &'static str = "/sw.js";

    /// Referência tipada ao service worker.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// O caminho emitido pelo consumidor.
    #[must_use]
    pub const fn path(self) -> &'static str {
        Self::PATH
    }
}

/// Descritor OpenSearch anunciado por `<link rel="search">`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchLink<'a> {
    href: crate::value::LUrl<'a>,
    title: crate::msg::Text<'a>,
}

impl<'a> SearchLink<'a> {
    /// Descritor com URL e título obrigatórios.
    #[must_use]
    pub const fn new(href: crate::value::LUrl<'a>, title: crate::msg::Text<'a>) -> Self {
        Self { href, title }
    }

    /// URL do descritor.
    #[must_use]
    pub const fn href(&self) -> &crate::value::LUrl<'a> {
        &self.href
    }

    /// Título exibido pelo navegador.
    #[must_use]
    pub const fn title(&self) -> crate::msg::Text<'a> {
        self.title
    }
}

/// Metadados PWA tipados: duas cores de tema e ícones para o manifesto.
///
/// O crate emite os dois `<meta name="theme-color">` (light, dark) e
/// `<meta name="apple-mobile-web-app-capable">`. O manifesto, o service worker e o registro
/// deste último são artefatos do consumidor: `Pwa` só fornece os dados validados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pwa<'a> {
    light: crate::value::ColorValue,
    dark: crate::value::ColorValue,
    icons: Vec<PwaIcon<'a>>,
}

impl<'a> Pwa<'a> {
    /// As cores light/dark vêm do mesmo token de tema do documento.
    #[must_use]
    pub const fn new(light: crate::value::ColorValue, dark: crate::value::ColorValue) -> Self {
        Self {
            light,
            dark,
            icons: Vec::new(),
        }
    }

    /// Acrescenta um ícone ao manifesto, na ordem declarada.
    #[must_use]
    pub fn icon(mut self, icon: PwaIcon<'a>) -> Self {
        self.icons.push(icon);
        self
    }

    /// Cor light, também usada como `theme_color`/`background_color` do manifesto.
    #[must_use]
    pub const fn light(&self) -> crate::value::ColorValue {
        self.light
    }

    /// Cor dark, usada apenas no `<meta>` com `prefers-color-scheme: dark`.
    #[must_use]
    pub const fn dark(&self) -> crate::value::ColorValue {
        self.dark
    }

    /// `theme_color` do manifesto gerado pelo consumidor.
    #[must_use]
    pub const fn theme_color(&self) -> crate::value::ColorValue {
        self.light
    }

    /// `background_color` do manifesto gerado pelo consumidor.
    #[must_use]
    pub const fn background_color(&self) -> crate::value::ColorValue {
        self.light
    }

    /// Ícones na ordem de declaração.
    #[must_use]
    pub fn icons(&self) -> &[PwaIcon<'a>] {
        &self.icons
    }

    /// Referência tipada ao `/sw.js`, sem hash.
    #[must_use]
    pub const fn service_worker(&self) -> ServiceWorker {
        ServiceWorker
    }
}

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

    /// `<link rel="search">` para um descritor OpenSearch.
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

    /// Cabeçalho e rodapé.
    #[must_use]
    pub fn regions(mut self, regions: Regions) -> Self {
        self.regions = regions;
        self
    }
}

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
            match asset.kind() {
                AssetKind::Style => {
                    out.push_str("<link rel=\"stylesheet\" href=\"");
                    crate::escape::attr(&mut out, asset.href());
                    out.push('"');
                    if let Some(integrity) = asset.integrity() {
                        out.push_str(" integrity=\"");
                        integrity.write_attr(&mut out);
                        out.push('"');
                    }
                    if let Some(mode) = asset.crossorigin() {
                        out.push_str(" crossorigin=\"");
                        out.push_str(mode.as_str());
                        out.push('"');
                    }
                    if let Some(media) = asset.media() {
                        out.push_str(" media=\"");
                        media.write_attr(&mut out);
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
                    crate::escape::attr(&mut out, asset.href());
                    out.push('"');
                    if let Some(integrity) = asset.integrity() {
                        out.push_str(" integrity=\"");
                        integrity.write_attr(&mut out);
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
        for schema in &data.schemas {
            schema.render_to(&mut out);
        }

        out.push_str("</head><body");
        data.body_attributes.write(&mut out);
        out.push('>');
        if let Some(skip) = &data.skip {
            out.push_str("<a class=\"skip-link\" href=\"#main\">");
            crate::escape::text(&mut out, skip.as_str());
            out.push_str("</a>");
        }
        // Região viva persistente (SC 4.1.3): vazia no primeiro render, preenchida por swap.
        out.push_str("<div role=\"status\" aria-atomic=\"true\"></div>");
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
        out.push_str("<main id=\"main\" tabindex=\"-1\"><h1>");
        crate::escape::text(&mut out, data.heading.as_str());
        out.push_str("</h1>");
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
