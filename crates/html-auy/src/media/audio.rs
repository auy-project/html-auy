//! Áudio, faixas e transcrição.

use super::image::Controls;
use super::media_source::MediaSource;
use super::video::{MediaPreload, Track, Transcript, with_transcript};
use crate::Markup;
use crate::hint::CrossOrigin;
use crate::msg::Text;
use crate::value::{AttrValue, Src};
use alloc::string::String;
use alloc::vec::Vec;

/// Áudio com controles e faixas opcionais.
#[derive(Debug, Clone)]
pub struct Audio<'a> {
    src: Option<Src<'a>>,
    sources: Vec<MediaSource<'a>>,
    tracks: Vec<Track<'a>>,
    controls: Controls,
    preload: Option<MediaPreload>,
    looping: bool,
    crossorigin: Option<CrossOrigin>,
    transcript: Transcript<'a>,
    fallback: Option<Text<'a>>,
}

impl<'a> Audio<'a> {
    /// Áudio falado: a transcrição é obrigatória na construção (WCAG 1.2.1).
    #[must_use]
    pub const fn new(src: Src<'a>, transcript: Transcript<'a>) -> Self {
        Self {
            src: Some(src),
            sources: Vec::new(),
            tracks: Vec::new(),
            controls: Controls::Native,
            preload: None,
            looping: false,
            crossorigin: None,
            transcript,
            fallback: None,
        }
    }

    /// Áudio com várias fontes (`<source type=…>`) em ordem de preferência.
    ///
    /// Devolve `None` sem fontes: um player sem `src` nem `source` não é representável.
    #[must_use]
    pub fn from_sources(sources: Vec<MediaSource<'a>>, transcript: Transcript<'a>) -> Option<Self> {
        if sources.is_empty() {
            return None;
        }
        Some(Self {
            src: None,
            sources,
            tracks: Vec::new(),
            controls: Controls::Native,
            preload: None,
            looping: false,
            crossorigin: None,
            transcript,
            fallback: None,
        })
    }

    /// Áudio sem fala (música, efeito): use somente quando não há conteúdo falado para transcrever.
    ///
    /// Se o áudio contém fala, [`Self::new`] com [`Transcript`] é a única porta correta.
    #[must_use]
    pub const fn silence(src: Src<'a>, transcript: Transcript<'a>) -> Self {
        Self::new(src, transcript)
    }

    /// Faixa de texto (legendas, descrições, capítulos).
    #[must_use]
    pub fn track(mut self, track: Track<'a>) -> Self {
        self.tracks.push(track);
        self
    }

    /// Modo de controle: nativo (padrão) ou próprio com requisitos declarados.
    #[must_use]
    pub const fn controls(mut self, controls: Controls) -> Self {
        self.controls = controls;
        self
    }

    /// `preload`.
    #[must_use]
    pub const fn preload(mut self, preload: MediaPreload) -> Self {
        self.preload = Some(preload);
        self
    }

    /// `loop`.
    #[must_use]
    pub const fn looping(mut self, yes: bool) -> Self {
        self.looping = yes;
        self
    }

    /// `crossorigin` para mídia em outra origem (CDN de arquivos, storage público).
    #[must_use]
    pub const fn crossorigin(mut self, crossorigin: CrossOrigin) -> Self {
        self.crossorigin = Some(crossorigin);
        self
    }

    /// A transcrição já foi exigida em [`Self::new`]; este builder permite substituí-la.
    #[must_use]
    pub fn transcript(mut self, transcript: Transcript<'a>) -> Self {
        self.transcript = transcript;
        self
    }

    /// Texto de fallback.
    #[must_use]
    pub const fn fallback(mut self, text: Text<'a>) -> Self {
        self.fallback = Some(text);
        self
    }

    /// O HTML do `<audio>` (ou do `<figure>` quando há transcrição).
    #[must_use]
    pub fn render(&self) -> Markup {
        let mut out = String::with_capacity(192);
        out.push_str("<audio");
        if let Some(src) = self.src {
            out.push_str(" src=\"");
            src.write_attr(&mut out);
            out.push('"');
        }
        if matches!(self.controls, Controls::Native) {
            out.push_str(" controls");
        }
        if let Some(preload) = self.preload {
            out.push_str(" preload=\"");
            out.push_str(preload.as_str());
            out.push('"');
        }
        if self.looping {
            out.push_str(" loop");
        }
        if let Some(crossorigin) = self.crossorigin {
            out.push_str(" crossorigin=\"");
            out.push_str(crossorigin.as_str());
            out.push('"');
        }
        out.push('>');
        for source in &self.sources {
            out.push_str(source.render().as_str());
        }
        for track in &self.tracks {
            out.push_str(track.render().as_str());
        }
        if let Some(text) = &self.fallback {
            crate::escape::text(&mut out, text.as_str());
        }
        out.push_str("</audio>");
        with_transcript(&Markup(out), &self.transcript)
    }
}
