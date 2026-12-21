//! Assets do shell: espécie, integridade, CORS e ordem canônica.

use crate::hint::CrossOrigin;
use crate::value::Integrity;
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
