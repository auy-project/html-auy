//! Política, hash CSP, erro, aviso e relatório do legado.

use core::fmt;

use alloc::{format, string::String, vec::Vec};

/// Tipo de conteúdo legado aceito por esta camada.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LegacyKind {
    /// `<script>…</script>` inline.
    Script,
    /// `<style>…</style>` inline.
    Style,
    /// Atributo `style="…"`.
    StyleAttribute,
}

impl LegacyKind {
    /// Nome estável para relatório.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Script => "script",
            Self::Style => "style",
            Self::StyleAttribute => "style-attribute",
        }
    }
}

/// Hash CSP já calculado, sem as aspas externas: `sha256-…` ou `sha384-…`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CspHash(String);

impl CspHash {
    /// Aceita `sha256-` com 44 caracteres base64 ou `sha384-` com 64.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (algorithm, digest) = text.split_once('-')?;
        let expected = match algorithm {
            "sha256" => 44,
            "sha384" => 64,
            _ => return None,
        };
        if digest.len() != expected
            || !digest
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='))
        {
            return None;
        }
        Some(Self(String::from(text)))
    }

    /// O hash como veio.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// A fonte CSP entre aspas simples, pronta para o header.
    #[must_use]
    pub fn csp_source(&self) -> String {
        format!("'{}'", self.0)
    }
}

/// Como o inline é autorizado na CSP.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LegacyMode {
    /// Hash do conteúdo; o chamador monta o header com [`CspHash::csp_source`].
    Hash(CspHash),
    /// Nonce por resposta, repetido no atributo do elemento.
    Nonce(String),
}

/// Metadados que tornam o legado uma decisão, não um acidente.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegacyPolicy {
    owner: String,
    reason: String,
    remediation: String,
    mode: LegacyMode,
}

impl LegacyPolicy {
    fn base(
        owner: impl Into<String>,
        reason: impl Into<String>,
        remediation: impl Into<String>,
    ) -> Result<(String, String, String), LegacyError> {
        let owner = owner.into();
        let reason = reason.into();
        let remediation = remediation.into();
        if owner.trim().is_empty() {
            return Err(LegacyError::owner_empty());
        }
        if reason.trim().is_empty() {
            return Err(LegacyError::reason_empty());
        }
        if remediation.trim().is_empty() {
            return Err(LegacyError::remediation_empty());
        }
        Ok((owner, reason, remediation))
    }

    /// Política autorizada por hash.
    ///
    /// # Errors
    /// [`LegacyError::code`] quando dono, motivo ou remediação estão vazios.
    pub fn hash(
        owner: impl Into<String>,
        reason: impl Into<String>,
        remediation: impl Into<String>,
        hash: CspHash,
    ) -> Result<Self, LegacyError> {
        let (owner, reason, remediation) = Self::base(owner, reason, remediation)?;
        Ok(Self {
            owner,
            reason,
            remediation,
            mode: LegacyMode::Hash(hash),
        })
    }

    /// Política autorizada por nonce.
    ///
    /// # Errors
    /// [`LegacyError::code`] quando dono, motivo ou remediação estão vazios, ou o nonce não é
    /// um token base64 sem espaço, aspas ou controle.
    pub fn nonce(
        owner: impl Into<String>,
        reason: impl Into<String>,
        remediation: impl Into<String>,
        nonce: impl Into<String>,
    ) -> Result<Self, LegacyError> {
        let (owner, reason, remediation) = Self::base(owner, reason, remediation)?;
        let nonce = nonce.into();
        if nonce.is_empty()
            || !nonce
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '-' | '_' | '='))
        {
            return Err(LegacyError::nonce_invalid());
        }
        Ok(Self {
            owner,
            reason,
            remediation,
            mode: LegacyMode::Nonce(nonce),
        })
    }

    /// Dono declarado.
    #[must_use]
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// Motivo declarado.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// Remediação declarada.
    #[must_use]
    pub fn remediation(&self) -> &str {
        &self.remediation
    }

    /// Modo de autorização.
    #[must_use]
    pub const fn mode(&self) -> &LegacyMode {
        &self.mode
    }

    /// Fonte CSP quando o modo é hash.
    #[must_use]
    pub fn csp_source(&self) -> Option<String> {
        match &self.mode {
            LegacyMode::Hash(hash) => Some(hash.csp_source()),
            LegacyMode::Nonce(_) => None,
        }
    }

    /// Nonce quando o modo é nonce.
    #[must_use]
    pub fn nonce_value(&self) -> Option<&str> {
        match &self.mode {
            LegacyMode::Hash(_) => None,
            LegacyMode::Nonce(nonce) => Some(nonce),
        }
    }
}

/// Erro estruturado da camada legada: código fechado, sem conteúdo do chamador na mensagem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LegacyError {
    code: &'static str,
    message: &'static str,
    hint: &'static str,
}

impl LegacyError {
    const fn new(code: &'static str, message: &'static str, hint: &'static str) -> Self {
        Self {
            code,
            message,
            hint,
        }
    }

    const fn owner_empty() -> Self {
        Self::new(
            "legacy.policy.owner_empty",
            "O dono do legado não foi declarado.",
            "Informe quem responde pela manutenção do trecho.",
        )
    }

    const fn reason_empty() -> Self {
        Self::new(
            "legacy.policy.reason_empty",
            "O motivo do legado não foi declarado.",
            "Explique por que o inline ainda é necessário.",
        )
    }

    const fn remediation_empty() -> Self {
        Self::new(
            "legacy.policy.remediation_empty",
            "A remediação do legado não foi declarada.",
            "Diga o que precisa ser feito para remover o inline.",
        )
    }

    const fn nonce_invalid() -> Self {
        Self::new(
            "legacy.policy.nonce_invalid",
            "O nonce não é um token base64 válido.",
            "Use apenas letras, dígitos e +, /, -, _ ou =.",
        )
    }
    pub(super) const fn unterminated() -> Self {
        Self::new(
            "legacy.scan.unterminated",
            "Um bloco inline legado não foi fechado.",
            "Feche o elemento ou remova o trecho antes de montar.",
        )
    }

    pub(super) const fn script_close() -> Self {
        Self::new(
            "legacy.inline.script_close",
            "O script inline contém `</script`.",
            "Escape ou remova a sequência: ela encerraria o elemento antes do fim.",
        )
    }

    pub(super) const fn style_close() -> Self {
        Self::new(
            "legacy.inline.style_close",
            "O estilo inline contém `</style`.",
            "Escape ou remova a sequência: ela encerraria o elemento antes do fim.",
        )
    }

    /// Código fechado.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// Mensagem estável.
    #[must_use]
    pub const fn message(&self) -> &'static str {
        self.message
    }

    /// Próximo passo.
    #[must_use]
    pub const fn hint(&self) -> &'static str {
        self.hint
    }
}

impl fmt::Display for LegacyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

/// Aviso rico sobre um inline mantido.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegacyWarning {
    kind: LegacyKind,
    owner: String,
    reason: String,
    remediation: String,
    csp: Option<String>,
    nonce: Option<String>,
}

impl LegacyWarning {
    pub(super) fn from_policy(kind: LegacyKind, policy: &LegacyPolicy) -> Self {
        Self {
            kind,
            owner: String::from(policy.owner()),
            reason: String::from(policy.reason()),
            remediation: String::from(policy.remediation()),
            csp: policy.csp_source(),
            nonce: policy.nonce_value().map(String::from),
        }
    }

    /// Tipo do conteúdo.
    #[must_use]
    pub const fn kind(&self) -> LegacyKind {
        self.kind
    }

    /// Dono.
    #[must_use]
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// Motivo.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// Remediação.
    #[must_use]
    pub fn remediation(&self) -> &str {
        &self.remediation
    }

    /// Fonte CSP, quando o modo é hash.
    #[must_use]
    pub fn csp(&self) -> Option<&str> {
        self.csp.as_deref()
    }

    /// Nonce, quando o modo é nonce; não entra em `Display` para não vazar em log.
    #[must_use]
    pub fn nonce(&self) -> Option<&str> {
        self.nonce.as_deref()
    }
}

impl fmt::Display for LegacyWarning {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "legado inline ({}): dono={}; motivo={}; remediação={}",
            self.kind.as_str(),
            self.owner,
            self.reason,
            self.remediation
        )?;
        if let Some(csp) = &self.csp {
            write!(formatter, "; csp={csp}")?;
        }
        Ok(())
    }
}

/// Avisos acumulados por uma montagem.
#[derive(Debug, Default)]
pub struct LegacyReport {
    warnings: Vec<LegacyWarning>,
}

impl LegacyReport {
    /// Relatório vazio.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            warnings: Vec::new(),
        }
    }

    /// Avisos na ordem de uso.
    #[must_use]
    pub fn warnings(&self) -> &[LegacyWarning] {
        &self.warnings
    }

    /// `true` quando nenhum inline foi mantido.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.warnings.is_empty()
    }

    /// Fontes CSP dos hashes usados, na ordem de uso.
    pub fn csp_sources(&self) -> impl Iterator<Item = &str> + '_ {
        self.warnings
            .iter()
            .filter_map(|warning| warning.csp.as_deref())
    }

    pub(super) fn push(&mut self, warning: LegacyWarning) {
        self.warnings.push(warning);
    }
}
