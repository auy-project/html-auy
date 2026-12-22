//! Imagem, `picture` e estados de carregamento.

use crate::hint::{CrossOrigin, FetchPriority, ReferrerPolicy};
use crate::value::{
    Alt, AttrValue, HeightPx, ImageFormat, Media, Mime, Sizes, Src, SrcSet, Variant, WidthPx,
};
use crate::{Markup, escape};
use alloc::string::String;
use alloc::vec::Vec;

/// Controles de mídia: nativos ou próprios, com requisitos explícitos.
///
/// `controls(false)` não existe: desligar os controles nativos sem declarar os próprios deixa
/// a mídia inoperável por teclado e sem nome acessível. [`CustomControls`] carrega essas
/// obrigações no tipo, para que o consumidor as torne visíveis e operáveis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Controls {
    /// Controles nativos do navegador (`controls`).
    Native,
    /// Controles próprios: o chamador declara os requisitos textuais e de teclado.
    Custom(CustomControls),
}

/// Requisitos para controles próprios de vídeo/áudio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustomControls {
    /// Nomes textuais dos botões (não só ícones).
    pub textual_labels: bool,
    /// Todos os controles operáveis por teclado, incluindo foco visível.
    pub keyboard_operable: bool,
}

impl CustomControls {
    /// Único estado acessível: nomes textuais e operação por teclado.
    pub const ACCESSIBLE: Self = Self {
        textual_labels: true,
        keyboard_operable: true,
    };

    /// Atalho para [`Self::ACCESSIBLE`]; não existe construtor com `false`.
    #[must_use]
    pub const fn accessible() -> Self {
        Self::ACCESSIBLE
    }
}

/// Estratégia de carregamento da imagem (`loading`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Loading {
    /// `loading="eager"`.
    Eager,
    /// `loading="lazy"`.
    Lazy,
}

impl Loading {
    /// O valor do atributo.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Eager => "eager",
            Self::Lazy => "lazy",
        }
    }
}

/// Estratégia de decodificação da imagem (`decoding`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Decoding {
    /// `decoding="sync"`.
    Sync,
    /// `decoding="async"`.
    Async,
    /// `decoding="auto"`.
    Auto,
}

impl Decoding {
    /// O valor do atributo.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sync => "sync",
            Self::Async => "async",
            Self::Auto => "auto",
        }
    }
}

/// Imagem com `alt` e dimensões intrínsecas obrigatórios.
///
/// A ordem de atributos segue `src`, `srcset`, `sizes`, `alt`, `width`, `height`; `srcset` só é
/// emitido com `sizes` (a mesma instância usada no hint, quando houver).
#[derive(Debug, Clone)]
pub struct Img<'a> {
    src: Src<'a>,
    alt: Alt<'a>,
    width: WidthPx,
    height: HeightPx,
    srcset: Option<SrcSet<'a>>,
    sizes: Option<Sizes<'a>>,
    loading: Option<Loading>,
    fetchpriority: Option<FetchPriority>,
    decoding: Option<Decoding>,
    crossorigin: Option<CrossOrigin>,
    referrerpolicy: Option<ReferrerPolicy>,
}

impl<'a> Img<'a> {
    /// Imagem obrigatoriamente descrita e dimensionada.
    #[must_use]
    pub const fn new(src: Src<'a>, alt: Alt<'a>, width: WidthPx, height: HeightPx) -> Self {
        Self {
            src,
            alt,
            width,
            height,
            srcset: None,
            sizes: None,
            loading: None,
            fetchpriority: None,
            decoding: None,
            crossorigin: None,
            referrerpolicy: None,
        }
    }

    /// `srcset` + `sizes`: só vale quando ambos têm conteúdo.
    #[must_use]
    pub fn responsive(mut self, srcset: SrcSet<'a>, sizes: Sizes<'a>) -> Self {
        if !srcset.is_empty() && !sizes.is_empty() {
            self.srcset = Some(srcset);
            self.sizes = Some(sizes);
        }
        self
    }

    /// `loading`.
    #[must_use]
    pub const fn loading(mut self, loading: Loading) -> Self {
        self.loading = Some(loading);
        self
    }

    /// `loading="lazy"` para imagens fora da dobra.
    #[must_use]
    pub const fn lazy(mut self) -> Self {
        self.loading = Some(Loading::Lazy);
        self
    }

    /// `fetchpriority`.
    #[must_use]
    pub const fn fetchpriority(mut self, priority: FetchPriority) -> Self {
        self.fetchpriority = Some(priority);
        self
    }

    /// `decoding`.
    #[must_use]
    pub const fn decoding(mut self, decoding: Decoding) -> Self {
        self.decoding = Some(decoding);
        self
    }

    /// `crossorigin` para imagem em outra origem (CDN de arquivos, storage público).
    #[must_use]
    pub const fn crossorigin(mut self, crossorigin: CrossOrigin) -> Self {
        self.crossorigin = Some(crossorigin);
        self
    }

    /// `referrerpolicy` restritiva; o padrão do navegador não é alterado sem chamada explícita.
    #[must_use]
    pub const fn referrerpolicy(mut self, policy: ReferrerPolicy) -> Self {
        self.referrerpolicy = Some(policy);
        self
    }

    /// O HTML do fallback, usado por [`Picture`].
    #[must_use]
    pub(crate) fn render(&self) -> Markup {
        let mut out = String::with_capacity(256);
        out.push_str("<img src=\"");
        self.src.write_attr(&mut out);
        out.push('"');
        if let (Some(srcset), Some(sizes)) = (&self.srcset, &self.sizes) {
            out.push_str(" srcset=\"");
            srcset.write_attr(&mut out);
            out.push_str("\" sizes=\"");
            sizes.write_attr(&mut out);
            out.push('"');
        }
        out.push_str(" alt=\"");
        self.alt.write_attr(&mut out);
        out.push_str("\" width=\"");
        self.width.write_attr(&mut out);
        out.push_str("\" height=\"");
        self.height.write_attr(&mut out);
        out.push('"');
        if let Some(loading) = self.loading {
            out.push_str(" loading=\"");
            out.push_str(loading.as_str());
            out.push('"');
        }
        if let Some(priority) = self.fetchpriority {
            out.push_str(" fetchpriority=\"");
            out.push_str(priority.as_str());
            out.push('"');
        }
        if let Some(decoding) = self.decoding {
            out.push_str(" decoding=\"");
            out.push_str(decoding.as_str());
            out.push('"');
        }
        if let Some(crossorigin) = self.crossorigin {
            out.push_str(" crossorigin=\"");
            out.push_str(crossorigin.as_str());
            out.push('"');
        }
        if let Some(policy) = self.referrerpolicy {
            out.push_str(" referrerpolicy=\"");
            out.push_str(policy.as_str());
            out.push('"');
        }
        out.push('>');
        Markup(out)
    }
}

/// `<source>` de `picture`: `srcset` e `sizes` obrigatórios.
#[derive(Debug, Clone)]
pub struct Source<'a> {
    srcset: SrcSet<'a>,
    sizes: Sizes<'a>,
    media: Option<Media<'a>>,
    mime: Option<Mime>,
}

impl<'a> Source<'a> {
    /// Só existe com `srcset` e `sizes` não vazios.
    #[must_use]
    pub fn new(srcset: SrcSet<'a>, sizes: Sizes<'a>) -> Option<Self> {
        if srcset.is_empty() || sizes.is_empty() {
            None
        } else {
            Some(Self {
                srcset,
                sizes,
                media: None,
                mime: None,
            })
        }
    }

    /// Condição `media`.
    #[must_use]
    pub const fn media(mut self, media: Media<'a>) -> Self {
        self.media = Some(media);
        self
    }

    /// Tipo MIME (`type="image/avif"`); a allowlist impede `text/html` em `<source>`.
    #[must_use]
    pub const fn mime(mut self, mime: Mime) -> Self {
        self.mime = Some(mime);
        self
    }

    /// `type=` a partir de um formato tipado, sem string solta.
    #[must_use]
    pub const fn format(self, format: ImageFormat) -> Self {
        self.mime(format.mime())
    }

    /// `type=` a partir do formato declarado pela variante, quando houver.
    #[must_use]
    pub fn variant_format<V: Variant>(self, variant: &V) -> Self {
        match variant.format() {
            Some(format) => self.mime(format.mime()),
            None => self,
        }
    }

    /// O HTML do `<source>`.
    #[must_use]
    pub fn render(&self) -> Markup {
        let mut out = String::with_capacity(192);
        out.push_str("<source srcset=\"");
        self.srcset.write_attr(&mut out);
        out.push_str("\" sizes=\"");
        self.sizes.write_attr(&mut out);
        out.push('"');
        if let Some(media) = self.media {
            out.push_str(" media=\"");
            media.write_attr(&mut out);
            out.push('"');
        }
        if let Some(mime) = self.mime {
            out.push_str(" type=\"");
            escape::attr(&mut out, mime.as_str());
            out.push('"');
        }
        out.push('>');
        Markup(out)
    }
}

/// `<picture>`: fontes na ordem declarada e um `<img>` obrigatório como fallback.
#[derive(Debug, Clone)]
pub struct Picture<'a> {
    sources: Vec<Source<'a>>,
    fallback: Img<'a>,
}

impl<'a> Picture<'a> {
    /// Fallback obrigatório (quem não escolher um `<source>` usa esta imagem).
    #[must_use]
    pub const fn new(fallback: Img<'a>) -> Self {
        Self {
            sources: Vec::new(),
            fallback,
        }
    }

    /// Acrescenta uma fonte, na ordem de avaliação.
    #[must_use]
    pub fn source(mut self, source: Source<'a>) -> Self {
        self.sources.push(source);
        self
    }

    /// O HTML do `<picture>`.
    #[must_use]
    pub fn render(&self) -> Markup {
        let fallback = self.fallback.render();
        let mut out = String::with_capacity(
            fallback
                .as_str()
                .len()
                .saturating_add(self.sources.len().saturating_mul(192))
                .saturating_add(24),
        );
        out.push_str("<picture>");
        for source in &self.sources {
            out.push_str(source.render().as_str());
        }
        out.push_str(fallback.as_str());
        out.push_str("</picture>");
        Markup(out)
    }
}
