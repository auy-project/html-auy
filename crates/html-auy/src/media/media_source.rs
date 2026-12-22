//! `<source>` de áudio/vídeo: `src` + `type` tipados e `media` opcional.

use crate::value::{AttrValue, Media, Mime, Src};
use crate::{Markup, escape};
use alloc::string::String;

/// Fonte de `<video>`/`<audio>` (elemento `source` no conteúdo de mídia).
///
/// `src` e `type` são obrigatórios na spec; `Mime` só nasce da allowlist fechada, então
/// `text/html` não entra como tipo de mídia. Use vários `MediaSource` em ordem de preferência
/// via [`Video::from_sources`](super::Video::from_sources) ou
/// [`Audio::from_sources`](super::Audio::from_sources).
#[derive(Debug, Clone)]
pub struct MediaSource<'a> {
    src: Src<'a>,
    mime: Mime,
    media: Option<Media<'a>>,
}

impl<'a> MediaSource<'a> {
    /// Fonte com `src` validado e `type` da allowlist de MIME.
    #[must_use]
    pub const fn new(src: Src<'a>, mime: Mime) -> Self {
        Self {
            src,
            mime,
            media: None,
        }
    }

    /// Condição `media`; consulta vazia não emite atributo.
    #[must_use]
    pub const fn media(mut self, media: Media<'a>) -> Self {
        self.media = Some(media);
        self
    }

    /// O HTML do `<source>`.
    #[must_use]
    pub fn render(&self) -> Markup {
        let mut out = String::with_capacity(96);
        out.push_str("<source src=\"");
        self.src.write_attr(&mut out);
        out.push_str("\" type=\"");
        escape::attr(&mut out, self.mime.as_str());
        out.push('"');
        if let Some(media) = self.media
            && !media.is_empty()
        {
            out.push_str(" media=\"");
            media.write_attr(&mut out);
            out.push('"');
        }
        out.push('>');
        Markup(out)
    }
}
