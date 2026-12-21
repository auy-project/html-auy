//! PWA e metadados de buscador: robots, ícones, service worker, `OpenSearch` e Pwa.

use alloc::vec::Vec;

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

    pub(super) fn write(self, out: &mut alloc::string::String) {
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

/// Ícone tipado para o manifesto PWA; `<link rel="icon">` é declarado em [`ShellData::icon`](crate::shell::ShellData::icon).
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

/// Descritor `OpenSearch` anunciado por `<link rel="search">`.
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
