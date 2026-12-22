//! MIME tipado: allowlist de tipos aceitos em `type=` de `<source>` e `preload`.

use core::fmt;

/// Tipo MIME de um recurso, da allowlist fechada: `image/*`, `audio/*`, `video/mp4`,
/// `video/webm` e `font/woff2`.
///
/// A allowlist impede que um valor livre vire `text/html` em `<source>` — o navegador nunca
/// deve ser levado a tratar mídia como documento. A comparação é case-insensitive e o valor
/// emitido é sempre minúsculo, em bytes canônicos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mime {
    kind: &'static str,
}

impl Mime {
    /// Tipos de imagem aceitos.
    pub const IMAGE: [Self; 5] = [Self::AVIF, Self::PNG, Self::JPEG, Self::WEBP, Self::SVG];
    /// `image/avif`.
    pub const AVIF: Self = Self { kind: "image/avif" };
    /// `image/png`.
    pub const PNG: Self = Self { kind: "image/png" };
    /// `image/jpeg`.
    pub const JPEG: Self = Self { kind: "image/jpeg" };
    /// `image/webp`.
    pub const WEBP: Self = Self { kind: "image/webp" };
    /// `image/svg+xml`.
    pub const SVG: Self = Self {
        kind: "image/svg+xml",
    };
    /// `font/woff2`.
    pub const WOFF2: Self = Self { kind: "font/woff2" };
    /// `audio/opus`.
    pub const OPUS: Self = Self { kind: "audio/opus" };
    /// `audio/mp4` (AAC em container MP4).
    pub const MP4_AAC: Self = Self { kind: "audio/mp4" };
    /// `audio/mpeg` (MP3).
    pub const AUDIO_MPEG: Self = Self { kind: "audio/mpeg" };
    /// `audio/ogg`.
    pub const AUDIO_OGG: Self = Self { kind: "audio/ogg" };
    /// `video/mp4`.
    pub const VIDEO_MP4: Self = Self { kind: "video/mp4" };
    /// `video/webm`.
    pub const VIDEO_WEBM: Self = Self { kind: "video/webm" };

    /// Constrói a partir de uma string; o valor deve estar na allowlist.
    ///
    /// ```
    /// use html_auy::Mime;
    /// assert_eq!(Mime::try_from("image/AVIF").unwrap().as_str(), "image/avif");
    /// assert!(Mime::try_from("text/html").is_err());
    /// ```
    #[must_use]
    pub fn new(input: &str) -> Option<Self> {
        let lower = lower_ascii(input);
        let len = input.len().min(lower.len());
        match lower.get(..len) {
            Some(b"image/avif") => Some(Self::AVIF),
            Some(b"image/png") => Some(Self::PNG),
            Some(b"image/jpeg") => Some(Self::JPEG),
            Some(b"image/webp") => Some(Self::WEBP),
            Some(b"image/svg+xml") => Some(Self::SVG),
            Some(b"audio/opus") => Some(Self::OPUS),
            Some(b"audio/mp4") => Some(Self::MP4_AAC),
            Some(b"audio/mpeg") => Some(Self::AUDIO_MPEG),
            Some(b"audio/ogg") => Some(Self::AUDIO_OGG),
            Some(b"video/mp4") => Some(Self::VIDEO_MP4),
            Some(b"video/webm") => Some(Self::VIDEO_WEBM),
            Some(b"font/woff2") => Some(Self::WOFF2),
            _ => None,
        }
    }

    /// O valor emitido (minúsculo).
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.kind
    }
}

/// Formatos de imagem aceitos em `type=` de `<source>` e em variantes tipadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ImageFormat {
    /// `image/avif`.
    Avif,
    /// `image/webp`.
    WebP,
    /// `image/jpeg`.
    Jpeg,
}

impl ImageFormat {
    /// Todos os formatos, na ordem canônica de preferência.
    pub const ALL: [Self; 3] = [Self::Avif, Self::WebP, Self::Jpeg];

    /// O token estável do formato.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Avif => "avif",
            Self::WebP => "webp",
            Self::Jpeg => "jpeg",
        }
    }

    /// O MIME emitido em `type=`.
    #[must_use]
    pub const fn mime(self) -> Mime {
        match self {
            Self::Avif => Mime::AVIF,
            Self::WebP => Mime::WEBP,
            Self::Jpeg => Mime::JPEG,
        }
    }
}

/// Formatos de áudio aceitos em `type=` de `<source>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AudioFormat {
    /// `audio/opus`.
    Opus,
    /// `audio/mp4` (AAC).
    Mp4Aac,
}

impl AudioFormat {
    /// Ambos os formatos, na ordem canônica de preferência.
    pub const ALL: [Self; 2] = [Self::Opus, Self::Mp4Aac];

    /// O token estável do formato.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Opus => "opus",
            Self::Mp4Aac => "mp4-aac",
        }
    }

    /// O MIME emitido em `type=`.
    #[must_use]
    pub const fn mime(self) -> Mime {
        match self {
            Self::Opus => Mime::OPUS,
            Self::Mp4Aac => Mime::MP4_AAC,
        }
    }
}

/// String minúscula em buffer fixo: a allowlist tem no máximo 13 bytes.
fn lower_ascii(input: &str) -> [u8; 16] {
    let bytes = input.as_bytes();
    let mut out = [0u8; 16];
    let mut index = 0;
    while index < bytes.len() && index < out.len() {
        let (Some(byte), Some(slot)) = (bytes.get(index), out.get_mut(index)) else {
            return out;
        };
        *slot = byte.to_ascii_lowercase();
        index = index.saturating_add(1);
    }
    out
}

impl TryFrom<&str> for Mime {
    type Error = MimeError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value).ok_or(MimeError)
    }
}

/// O valor não pertence à allowlist de MIME do crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct MimeError;

impl MimeError {
    /// Código estável do erro.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        "mime.allowlist"
    }

    /// Reprodução mínima do erro.
    #[must_use]
    pub const fn reproduce(&self) -> &'static str {
        "html_auy::Mime::try_from"
    }

    /// Próximo passo para corrigir a entrada.
    #[must_use]
    pub const fn hint(&self) -> &'static str {
        "use um tipo da allowlist: image/avif, image/png, image/jpeg, image/webp, image/svg+xml, audio/opus, audio/mp4, audio/mpeg, audio/ogg, video/mp4, video/webm ou font/woff2"
    }

    /// Este erro não é recuperável sem alterar o dado.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        false
    }
}

impl fmt::Display for MimeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MIME fora da allowlist: use image/avif, image/png, image/jpeg, image/webp, image/svg+xml, audio/opus, audio/mp4, audio/mpeg, audio/ogg, video/mp4, video/webm ou font/woff2")
    }
}
