//! Cabeçalho do shell: data-*, raiz, alternates, Open Graph, regiões e htmx.

use crate::value::AttrValue;
use alloc::vec::Vec;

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

    pub(super) fn write(&self, out: &mut alloc::string::String) {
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
/// A ordem de emissão é a do `Vec`, como em [`ShellData::schemas`](crate::shell::ShellData::schemas) — quem decide é o consumidor.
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
/// tem; só a imagem precisa ser declarada. Sem [`ShellData::open_graph`](crate::shell::ShellData::open_graph), nenhuma tag `og:*` é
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
    pub(super) header: Option<crate::Markup>,
    /// Conteúdo entre o header e o `<main>`: breadcrumb (`<nav>`), `<aside>`, avisos.
    pub(super) before_main: Option<crate::Markup>,
    /// Conteúdo entre o `<main>` e o footer: `<aside>`, navegação secundária.
    pub(super) after_main: Option<crate::Markup>,
    /// Rodapé do site (`<footer>`), emitido depois do `<main>`.
    pub(super) footer: Option<crate::Markup>,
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

    /// Cabeçalho já definido, para composição verificável.
    #[must_use]
    pub const fn get_header(&self) -> Option<&crate::Markup> {
        self.header.as_ref()
    }

    /// Conteúdo anterior ao `<main>` já definido.
    #[must_use]
    pub const fn get_before_main(&self) -> Option<&crate::Markup> {
        self.before_main.as_ref()
    }

    /// Conteúdo posterior ao `<main>` já definido.
    #[must_use]
    pub const fn get_after_main(&self) -> Option<&crate::Markup> {
        self.after_main.as_ref()
    }

    /// Rodapé já definido.
    #[must_use]
    pub const fn get_footer(&self) -> Option<&crate::Markup> {
        self.footer.as_ref()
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
