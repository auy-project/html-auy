//! MIME tipado: allowlist de tipos aceitos em `type=` de `<source>` e `preload`.

use core::fmt;

/// Tipo MIME de um recurso (somente `image/*`, `audio/*`, `video/*` e `font/woff2`).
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
        match &lower[..] {
            b"image/avif" => Some(Self::AVIF),
            b"image/png" => Some(Self::PNG),
            b"image/jpeg" => Some(Self::JPEG),
            b"image/webp" => Some(Self::WEBP),
            b"image/svg+xml" => Some(Self::SVG),
            b"font/woff2" => Some(Self::WOFF2),
            _ => None,
        }
    }

    /// O valor emitido (minúsculo).
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.kind
    }
}

/// String minúscula em buffer fixo: a allowlist tem no máximo 15 bytes.
const fn lower_ascii(input: &str) -> [u8; 16] {
    let bytes = input.as_bytes();
    let mut out = [0u8; 16];
    let mut index = 0;
    while index < bytes.len() && index < out.len() {
        out[index] = bytes[index].to_ascii_lowercase();
        index += 1;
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
pub struct MimeError;

impl fmt::Display for MimeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MIME fora da allowlist: use image/avif, image/png, image/jpeg, image/webp, image/svg+xml ou font/woff2")
    }
}
