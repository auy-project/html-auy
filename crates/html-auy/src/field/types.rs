//! Tipos de entrada, opções e `accept` de campos.

use super::{AttrVal, Text};

/// Tipo de `<input>` que o [`Field`](super::Field) sabe rotular.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputType {
    /// `type="text"`.
    Text,
    /// `type="email"`.
    Email,
    /// `type="tel"`.
    Tel,
    /// `type="url"`.
    Url,
    /// `type="search"`.
    Search,
    /// `type="password"`.
    Password,
    /// `type="number"`.
    Number,
    /// `type="date"`.
    Date,
    /// `type="time"`.
    Time,
    /// `type="datetime-local"`.
    DateTimeLocal,
    /// `type="month"`.
    Month,
    /// `type="week"`.
    Week,
}

impl InputType {
    /// O valor do atributo `type`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Tel => "tel",
            Self::Url => "url",
            Self::Search => "search",
            Self::Password => "password",
            Self::Number => "number",
            Self::Date => "date",
            Self::Time => "time",
            Self::DateTimeLocal => "datetime-local",
            Self::Month => "month",
            Self::Week => "week",
        }
    }
}

/// Opção de [`Field::select`](super::Field::select): valor, rótulo e estado próprio.
#[derive(Debug, Clone, Copy)]
pub struct SelectOption<'a> {
    pub(super) value: AttrVal<'a>,
    pub(super) label: Text<'a>,
    pub(super) selected: bool,
    pub(super) disabled: bool,
}

impl<'a> SelectOption<'a> {
    /// Opção com valor e rótulo; não selecionada e habilitada.
    #[must_use]
    pub const fn new(value: AttrVal<'a>, label: Text<'a>) -> Self {
        Self {
            value,
            label,
            selected: false,
            disabled: false,
        }
    }

    /// Marca a opção como `selected` (o consumidor decide qual, inclusive por dado).
    #[must_use]
    pub const fn selected(mut self, yes: bool) -> Self {
        self.selected = yes;
        self
    }

    /// Marca a opção como `disabled`.
    #[must_use]
    pub const fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
}

/// Opção de checkbox/radio em grupo.
#[derive(Debug, Clone, Copy)]
pub struct ChoiceOption<'a> {
    pub(super) value: AttrVal<'a>,
    pub(super) label: Text<'a>,
    pub(super) checked: bool,
    pub(super) disabled: bool,
}

impl<'a> ChoiceOption<'a> {
    /// Opção com valor e rótulo; desmarcada e habilitada.
    #[must_use]
    pub const fn new(value: AttrVal<'a>, label: Text<'a>) -> Self {
        Self {
            value,
            label,
            checked: false,
            disabled: false,
        }
    }

    /// Marca a opção como `checked`.
    #[must_use]
    pub const fn checked(mut self, yes: bool) -> Self {
        self.checked = yes;
        self
    }

    /// Marca a opção como `disabled`.
    #[must_use]
    pub const fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
}

/// Tipos aceitos em `<input type="file">`: allowlist fechada.
///
/// `accept` é dica para o seletor do navegador, nunca validação: o servidor decide pelo
/// conteúdo dos bytes. O valor é sempre um MIME type da allowlist, nunca string livre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Accept {
    value: &'static str,
}

impl Accept {
    /// Imagens raster que o servidor detecta pelos bytes.
    pub const IMAGES: Self = Self {
        value: "image/png,image/jpeg,image/webp,image/avif,image/gif",
    };
    /// Vídeo que o servidor detecta pelos bytes.
    pub const VIDEO: Self = Self {
        value: "video/mp4,video/webm",
    };
    /// Áudio que o servidor detecta pelos bytes.
    pub const AUDIO: Self = Self {
        value: "audio/mpeg,audio/ogg",
    };
    /// PDF.
    pub const PDF: Self = Self {
        value: "application/pdf",
    };
    /// Arquivo compactado (inclui ODF, DOCX e XLSX, que são containers zip).
    pub const ARCHIVE: Self = Self {
        value: "application/zip",
    };
    /// Imagens raster e PDF.
    pub const IMAGES_AND_PDF: Self = Self {
        value: "image/png,image/jpeg,image/webp,image/avif,image/gif,application/pdf",
    };
    /// Todos os MIME types da allowlist de conteúdo de usuário.
    ///
    /// A ordem é a das constantes acima: imagens, vídeo, áudio, PDF e arquivo compactado.
    pub const ALL: Self = Self {
        value: "image/png,image/jpeg,image/webp,image/avif,image/gif,video/mp4,video/webm,audio/mpeg,audio/ogg,application/pdf,application/zip",
    };

    /// O valor do atributo `accept`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.value
    }
}
