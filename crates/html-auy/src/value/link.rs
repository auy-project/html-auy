//! Alvo e relações de um link: valores de runtime validados.

use alloc::string::String;
use alloc::vec::Vec;

/// Contexto de navegação de `target`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    /// `_self`.
    Self_,
    /// `_blank`.
    Blank,
    /// `_parent`.
    Parent,
    /// `_top`.
    Top,
}

impl Target {
    /// Interpreta o valor de `target`.
    #[must_use]
    pub fn parse(input: &str) -> Option<Self> {
        match input {
            "_self" => Some(Self::Self_),
            "_blank" => Some(Self::Blank),
            "_parent" => Some(Self::Parent),
            "_top" => Some(Self::Top),
            _ => None,
        }
    }

    /// O valor emitido no atributo.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Self_ => "_self",
            Self::Blank => "_blank",
            Self::Parent => "_parent",
            Self::Top => "_top",
        }
    }
}

/// Conjunto de tokens de `rel`, ordenado e sem repetição.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rel<'a> {
    tokens: Vec<&'a str>,
}

impl<'a> Rel<'a> {
    /// Conjunto vazio.
    #[must_use]
    pub const fn empty() -> Self {
        Self { tokens: Vec::new() }
    }

    /// Interpreta a lista de tokens; `None` se vazia, com token inválido ou `opener`.
    ///
    /// Tokens são ASCII minúsculo, dígito ou hífen. `opener` é recusado porque anula o
    /// isolamento de `target="_blank"`.
    #[must_use]
    pub fn parse(input: &'a str) -> Option<Self> {
        let mut tokens: Vec<&'a str> = Vec::new();
        for token in input.split_whitespace() {
            if token == "opener" || !valid_token(token) {
                return None;
            }
            if !tokens.contains(&token) {
                tokens.push(token);
            }
        }
        if tokens.is_empty() {
            return None;
        }
        tokens.sort_unstable();
        Some(Self { tokens })
    }

    /// `true` quando o token está presente.
    #[must_use]
    pub fn contains(&self, token: &str) -> bool {
        self.tokens.contains(&token)
    }

    /// `true` quando não há token.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// Os tokens na ordem canônica.
    #[must_use]
    pub fn tokens(&self) -> &[&'a str] {
        &self.tokens
    }

    /// Acrescenta um token válido.
    pub fn push(&mut self, token: &'a str) {
        if !self.tokens.contains(&token) {
            self.tokens.push(token);
            self.tokens.sort_unstable();
        }
    }

    /// Garante `noopener` (e `noreferrer`) para `target="_blank"`.
    #[must_use]
    pub fn for_blank(mut self) -> Self {
        if !self.contains("noopener") {
            self.push("noopener");
            self.push("noreferrer");
        }
        self
    }

    /// Escreve os tokens escapados, separados por espaço.
    pub fn write_attr(&self, out: &mut String) {
        for (index, token) in self.tokens.iter().enumerate() {
            if index > 0 {
                out.push(' ');
            }
            crate::escape::attr(out, token);
        }
    }
}

fn valid_token(token: &str) -> bool {
    !token.is_empty()
        && token
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}
