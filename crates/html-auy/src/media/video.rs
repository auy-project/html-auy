//! Vídeo, áudio, faixas e transcrições.

use crate::msg::Text;
use crate::value::{AttrValue, HeightPx, Href, Lang, Src, WidthPx};
use crate::{Markup, escape};
use alloc::string::String;
use alloc::vec::Vec;

use super::Controls;

/// `preload` de mídia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaPreload {
    /// `none`.
    None,
    /// `metadata`.
    Metadata,
    /// `auto`.
    Auto,
}

impl MediaPreload {
    /// O valor do atributo.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Metadata => "metadata",
            Self::Auto => "auto",
        }
    }
}

/// `kind` de `<track>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrackKind {
    /// `subtitles`.
    Subtitles,
    /// `captions`.
    Captions,
    /// `descriptions`.
    Descriptions,
    /// `chapters`.
    Chapters,
    /// `metadata`.
    Metadata,
}

impl TrackKind {
    /// O valor do atributo.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Subtitles => "subtitles",
            Self::Captions => "captions",
            Self::Descriptions => "descriptions",
            Self::Chapters => "chapters",
            Self::Metadata => "metadata",
        }
    }
}

/// Link para a transcrição textual de uma mídia falada.
///
/// A transcrição não é um `<track>`: ela é conteúdo alternativo, normalmente uma página ou uma
/// seção com `id`. O escape é o do link; a mídia continua sendo emitida no mesmo `figure`.
#[derive(Debug, Clone)]
pub struct Transcript<'a> {
    href: Href<'a>,
    label: Text<'a>,
}

impl<'a> Transcript<'a> {
    /// Link de transcrição para `href`, com nome acessível em `label`.
    #[must_use]
    pub const fn new(href: Href<'a>, label: Text<'a>) -> Self {
        Self { href, label }
    }

    /// O HTML do link.
    #[must_use]
    pub fn render(&self) -> Markup {
        let mut out = String::with_capacity(self.label.as_str().len().saturating_add(32));
        out.push_str("<a href=\"");
        self.href.write_attr(&mut out);
        out.push_str("\">");
        escape::text(&mut out, self.label.as_str());
        out.push_str("</a>");
        Markup(out)
    }
}

/// Faixa de texto (`<track>`), com `srclang` obrigatório em legendas.
#[derive(Debug, Clone)]
pub struct Track<'a> {
    src: Src<'a>,
    kind: TrackKind,
    label: Text<'a>,
    srclang: Option<Lang>,
    default: bool,
}

impl<'a> Track<'a> {
    /// Faixa sem `srclang` (interno: use `captions`, `subtitles`, `descriptions`, `chapters` ou `metadata`).
    pub(crate) const fn new(src: Src<'a>, kind: TrackKind, label: Text<'a>) -> Self {
        Self {
            src,
            kind,
            label,
            srclang: None,
            default: false,
        }
    }

    /// Legendas (`kind="captions"`).
    #[must_use]
    pub const fn captions(src: Src<'a>, label: Text<'a>) -> Self {
        Self::new(src, TrackKind::Captions, label)
    }

    /// Audiodescrição (`kind="descriptions"`).
    ///
    /// É o caminho tipado para WCAG 1.2.3/1.2.5 em vídeo; uma transcrição completa
    /// ([`Transcript`]) é a alternativa de 1.2.3 quando não há faixa descritiva.
    #[must_use]
    pub const fn descriptions(src: Src<'a>, label: Text<'a>) -> Self {
        Self::new(src, TrackKind::Descriptions, label)
    }

    /// Capítulos (`kind="chapters"`).
    #[must_use]
    pub const fn chapters(src: Src<'a>, label: Text<'a>) -> Self {
        Self::new(src, TrackKind::Chapters, label)
    }

    /// Metadados (`kind="metadata"`).
    #[must_use]
    pub const fn metadata(src: Src<'a>, label: Text<'a>) -> Self {
        Self::new(src, TrackKind::Metadata, label)
    }

    /// Tradução (`kind="subtitles"`), com o idioma de origem.
    #[must_use]
    pub const fn subtitles(src: Src<'a>, label: Text<'a>, lang: Lang) -> Self {
        Self {
            src,
            kind: TrackKind::Subtitles,
            label,
            srclang: Some(lang),
            default: false,
        }
    }

    /// `srclang` (obrigatório quando `kind="subtitles"`).
    #[must_use]
    pub const fn srclang(mut self, lang: Lang) -> Self {
        self.srclang = Some(lang);
        self
    }

    /// `default`.
    #[must_use]
    pub const fn is_default(mut self, yes: bool) -> Self {
        self.default = yes;
        self
    }

    /// O HTML do `<track>`.
    #[must_use]
    pub fn render(&self) -> Markup {
        let mut out = String::with_capacity(160);
        out.push_str("<track kind=\"");
        out.push_str(self.kind.as_str());
        out.push_str("\" src=\"");
        self.src.write_attr(&mut out);
        out.push('"');
        if let Some(lang) = self.srclang {
            out.push_str(" srclang=\"");
            lang.write_attr(&mut out);
            out.push('"');
        }
        out.push_str(" label=\"");
        escape::attr(&mut out, self.label.as_str());
        out.push('"');
        if self.default {
            out.push_str(" default");
        }
        out.push('>');
        Markup(out)
    }
}

/// Vídeo com legendas obrigatórias na construção (WCAG 1.2.2).
#[derive(Debug, Clone)]
pub struct Video<'a> {
    src: Src<'a>,
    tracks: Vec<Track<'a>>,
    controls: Controls,
    preload: Option<MediaPreload>,
    poster: Option<Src<'a>>,
    muted: bool,
    looping: bool,
    playsinline: bool,
    width: Option<WidthPx>,
    height: Option<HeightPx>,
    transcript: Option<Transcript<'a>>,
    fallback: Option<Text<'a>>,
}

impl<'a> Video<'a> {
    /// Vídeo com a faixa de legendas obrigatória; outras faixas entram por [`Self::track`].
    #[must_use]
    pub fn new(src: Src<'a>, captions: Track<'a>) -> Self {
        let tracks = alloc::vec![captions];
        Self {
            src,
            tracks,
            controls: Controls::Native,
            preload: None,
            poster: None,
            muted: false,
            looping: false,
            playsinline: false,
            width: None,
            height: None,
            transcript: None,
            fallback: None,
        }
    }

    /// Faixa adicional (traduções, descrições, capítulos).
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

    /// `poster`.
    #[must_use]
    pub const fn poster(mut self, poster: Src<'a>) -> Self {
        self.poster = Some(poster);
        self
    }

    /// `muted`.
    #[must_use]
    pub const fn muted(mut self, yes: bool) -> Self {
        self.muted = yes;
        self
    }

    /// `loop`.
    #[must_use]
    pub const fn looping(mut self, yes: bool) -> Self {
        self.looping = yes;
        self
    }

    /// `playsinline`.
    #[must_use]
    pub const fn playsinline(mut self, yes: bool) -> Self {
        self.playsinline = yes;
        self
    }

    /// Dimensões intrínsecas (as duas, para evitar layout shift).
    #[must_use]
    pub const fn dimensions(mut self, width: WidthPx, height: HeightPx) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    /// Transcrição completa; quando presente, o `<video>` é envolvido em `<figure>` com um link.
    ///
    /// Use como alternativa de 1.2.3 quando o vídeo não tem faixa `descriptions`; para 1.2.5,
    /// prefira [`Track::descriptions`].
    #[must_use]
    pub fn transcript(mut self, transcript: Transcript<'a>) -> Self {
        self.transcript = Some(transcript);
        self
    }

    /// Texto de fallback para navegador sem suporte.
    #[must_use]
    pub const fn fallback(mut self, text: Text<'a>) -> Self {
        self.fallback = Some(text);
        self
    }

    /// O HTML do `<video>` (ou do `<figure>` quando há transcrição).
    #[must_use]
    pub fn render(&self) -> Markup {
        let mut out = String::with_capacity(256);
        out.push_str("<video src=\"");
        self.src.write_attr(&mut out);
        out.push('"');
        if matches!(self.controls, Controls::Native) {
            out.push_str(" controls");
        }
        if let Some(preload) = self.preload {
            out.push_str(" preload=\"");
            out.push_str(preload.as_str());
            out.push('"');
        }
        if let Some(poster) = self.poster {
            out.push_str(" poster=\"");
            poster.write_attr(&mut out);
            out.push('"');
        }
        if self.muted {
            out.push_str(" muted");
        }
        if self.looping {
            out.push_str(" loop");
        }
        if self.playsinline {
            out.push_str(" playsinline");
        }
        if let (Some(width), Some(height)) = (self.width, self.height) {
            out.push_str(" width=\"");
            width.write_attr(&mut out);
            out.push_str("\" height=\"");
            height.write_attr(&mut out);
            out.push('"');
        }
        out.push('>');
        for track in &self.tracks {
            out.push_str(track.render().as_str());
        }
        if let Some(text) = &self.fallback {
            escape::text(&mut out, text.as_str());
        }
        out.push_str("</video>");
        if let Some(transcript) = &self.transcript {
            return with_transcript(&Markup(out), transcript);
        }
        Markup(out)
    }
}

/// Áudio com controles e faixas opcionais.
#[derive(Debug, Clone)]
pub struct Audio<'a> {
    src: Src<'a>,
    tracks: Vec<Track<'a>>,
    controls: Controls,
    preload: Option<MediaPreload>,
    looping: bool,
    transcript: Transcript<'a>,
    fallback: Option<Text<'a>>,
}

impl<'a> Audio<'a> {
    /// Áudio falado: a transcrição é obrigatória na construção (WCAG 1.2.1).
    #[must_use]
    pub const fn new(src: Src<'a>, transcript: Transcript<'a>) -> Self {
        Self {
            src,
            tracks: Vec::new(),
            controls: Controls::Native,
            preload: None,
            looping: false,
            transcript,
            fallback: None,
        }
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
        out.push_str("<audio src=\"");
        self.src.write_attr(&mut out);
        out.push('"');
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
        out.push('>');
        for track in &self.tracks {
            out.push_str(track.render().as_str());
        }
        if let Some(text) = &self.fallback {
            escape::text(&mut out, text.as_str());
        }
        out.push_str("</audio>");
        with_transcript(&Markup(out), &self.transcript)
    }
}

/// Envolve a mídia em `<figure>` com o link de transcrição.
fn with_transcript(media: &Markup, transcript: &Transcript<'_>) -> Markup {
    let link = transcript.render();
    let mut out = String::with_capacity(
        media
            .as_str()
            .len()
            .saturating_add(link.as_str().len())
            .saturating_add(48),
    );
    out.push_str("<figure>");
    out.push_str(media.as_str());
    out.push_str("<figcaption>");
    out.push_str(link.as_str());
    out.push_str("</figcaption></figure>");
    Markup(out)
}
