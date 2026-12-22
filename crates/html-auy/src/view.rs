//! A view: o conteúdo do `<main>` mais os modais e os assets que ele exige.

use crate::markup::Markup;
use crate::shell::{Asset, Assets};
use alloc::vec::Vec;

/// Conteúdo de uma página: `main`, modais (na ordem declarada) e assets.
///
/// `View::merge` compõe duas views somando modais e deduplicando assets; o `main` de `self` vence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    main: Markup,
    modals: Vec<Markup>,
    assets: Assets,
    owns_heading: bool,
}

impl Default for View {
    fn default() -> Self {
        Self {
            main: Markup(alloc::string::String::new()),
            modals: Vec::new(),
            assets: Assets::new(),
            owns_heading: false,
        }
    }
}

impl View {
    /// View com um `main`; o `Page` emite o `<h1>` do shell por padrão.
    #[must_use]
    pub fn new(main: impl Into<Markup>) -> Self {
        Self {
            main: main.into(),
            modals: Vec::new(),
            assets: Assets::new(),
            owns_heading: false,
        }
    }

    /// Declara que este `main` já contém o `<h1>` único do documento.
    ///
    /// O `Page` deixa de emitir o `h1` de `ShellData::heading`; o consumidor continua
    /// responsável por garantir que o markup tem exatamente um `h1` (o `audit` cobra no
    /// documento final). Sem esta chamada, o `Page` mantém o `h1` do shell.
    #[must_use]
    pub const fn with_own_heading(mut self) -> Self {
        self.owns_heading = true;
        self
    }

    /// `true` quando o `h1` do documento pertence a este `main`.
    #[must_use]
    pub const fn owns_heading(&self) -> bool {
        self.owns_heading
    }

    /// Acrescenta um modal, que o `Page` emite depois do rodapé.
    #[must_use]
    pub fn modal(mut self, modal: impl Into<Markup>) -> Self {
        self.modals.push(modal.into());
        self
    }

    /// Declara um asset exigido pela view.
    #[must_use]
    pub fn asset(mut self, asset: Asset) -> Self {
        self.assets.insert(asset);
        self
    }

    /// Funde `other` nesta view: soma modais, deduplica assets e mantém o `main` de `self`.
    #[must_use]
    pub fn merge(mut self, other: Self) -> Self {
        self.modals.extend(other.modals);
        self.assets.extend(other.assets);
        self
    }

    /// O conteúdo do `<main>`.
    #[must_use]
    pub const fn main(&self) -> &Markup {
        &self.main
    }

    /// Os modais, na ordem declarada.
    #[must_use]
    pub fn modals(&self) -> &[Markup] {
        &self.modals
    }

    /// Os assets exigidos pela view.
    #[must_use]
    pub const fn assets(&self) -> &Assets {
        &self.assets
    }
}
