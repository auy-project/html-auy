//! Tipos fechados do nó semântico, erro e projeções.

use alloc::format;
use alloc::string::String;
use core::fmt;

use super::{required, validate_lang};

/// Natureza do valor, do conjunto fechado normativo.
///
/// `amount` não é valor válido: grandeza monetária é [`SemanticNature::Money`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticNature {
    /// Texto livre já redigido.
    Text,
    /// Grandeza monetária.
    Money,
    /// Data.
    Date,
    /// Hora.
    Time,
    /// Duração.
    Duration,
    /// Percentual.
    Percentage,
    /// Identificador estável.
    Identifier,
    /// Quantidade.
    Quantity,
    /// Verdadeiro ou falso.
    Boolean,
    /// Escolha de um conjunto declarado.
    Enum,
    /// Estado observável.
    Status,
    /// Ação nomeada.
    Action,
    /// Ligação.
    Link,
    /// Mídia com alternativa obrigatória.
    Media,
    /// Agrupamento de nós.
    Group,
}

impl SemanticNature {
    /// Todas as naturezas, na ordem canônica.
    pub const ALL: [Self; 15] = [
        Self::Text,
        Self::Money,
        Self::Date,
        Self::Time,
        Self::Duration,
        Self::Percentage,
        Self::Identifier,
        Self::Quantity,
        Self::Boolean,
        Self::Enum,
        Self::Status,
        Self::Action,
        Self::Link,
        Self::Media,
        Self::Group,
    ];

    /// O token estável do contrato.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Money => "money",
            Self::Date => "date",
            Self::Time => "time",
            Self::Duration => "duration",
            Self::Percentage => "percentage",
            Self::Identifier => "identifier",
            Self::Quantity => "quantity",
            Self::Boolean => "boolean",
            Self::Enum => "enum",
            Self::Status => "status",
            Self::Action => "action",
            Self::Link => "link",
            Self::Media => "media",
            Self::Group => "group",
        }
    }

    /// Analisa um token externo; fora do enum falha com `semantic.contract`.
    ///
    /// # Errors
    ///
    /// Devolve `semantic.contract` quando o token não pertence ao enum fechado.
    pub fn parse(input: &str) -> Result<Self, SemanticError> {
        Ok(match input {
            "text" => Self::Text,
            "money" => Self::Money,
            "date" => Self::Date,
            "time" => Self::Time,
            "duration" => Self::Duration,
            "percentage" => Self::Percentage,
            "identifier" => Self::Identifier,
            "quantity" => Self::Quantity,
            "boolean" => Self::Boolean,
            "enum" => Self::Enum,
            "status" => Self::Status,
            "action" => Self::Action,
            "link" => Self::Link,
            "media" => Self::Media,
            "group" => Self::Group,
            other => {
                return Err(SemanticError::contract(format!(
                    "nature '{other}' fora do enum fechado"
                )));
            }
        })
    }
}

impl TryFrom<&str> for SemanticNature {
    type Error = SemanticError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

/// Estado observável do nó, do conjunto fechado normativo.
///
/// Estados de domínio (`issued`, `cancelled`) e de AST (`sealed`, `draft`) não pertencem aqui.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticStatus {
    /// Sem mudança em curso.
    Idle,
    /// Gravação em curso.
    Saving,
    /// Gravação concluída.
    Saved,
    /// Indisponível para operação.
    Disabled,
    /// Falha operacional com próxima ação no nó.
    Error,
    /// Acesso bloqueado por política de destino.
    Locked,
    /// Expiração iminente.
    Expiring,
    /// Expirado.
    Expired,
    /// Recuperação disponível.
    RecoveryAvailable,
    /// Sessão encerrada.
    LoggedOut,
}

impl SemanticStatus {
    /// Todos os estados, na ordem canônica.
    pub const ALL: [Self; 10] = [
        Self::Idle,
        Self::Saving,
        Self::Saved,
        Self::Disabled,
        Self::Error,
        Self::Locked,
        Self::Expiring,
        Self::Expired,
        Self::RecoveryAvailable,
        Self::LoggedOut,
    ];

    /// O token estável do contrato.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Saving => "saving",
            Self::Saved => "saved",
            Self::Disabled => "disabled",
            Self::Error => "error",
            Self::Locked => "locked",
            Self::Expiring => "expiring",
            Self::Expired => "expired",
            Self::RecoveryAvailable => "recovery-available",
            Self::LoggedOut => "logged-out",
        }
    }

    /// Analisa um token externo; fora do enum falha com `semantic.contract`.
    ///
    /// # Errors
    ///
    /// Devolve `semantic.contract` quando o token não pertence ao enum fechado.
    pub fn parse(input: &str) -> Result<Self, SemanticError> {
        Ok(match input {
            "idle" => Self::Idle,
            "saving" => Self::Saving,
            "saved" => Self::Saved,
            "disabled" => Self::Disabled,
            "error" => Self::Error,
            "locked" => Self::Locked,
            "expiring" => Self::Expiring,
            "expired" => Self::Expired,
            "recovery-available" => Self::RecoveryAvailable,
            "logged-out" => Self::LoggedOut,
            other => {
                return Err(SemanticError::contract(format!(
                    "status '{other}' fora do enum fechado"
                )));
            }
        })
    }
}

impl TryFrom<&str> for SemanticStatus {
    type Error = SemanticError;

    fn try_from(value: &str) -> Result<Self, <Self as TryFrom<&str>>::Error> {
        Self::parse(value)
    }
}

/// Alternativa por mídia: descrição, transcrição ou legenda no mesmo idioma da superfície.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticAlternative {
    media: String,
    kind: String,
    text: String,
    lang: String,
}

impl SemanticAlternative {
    /// Constrói uma alternativa redigida; todos os quatro campos são obrigatórios.
    ///
    /// # Errors
    ///
    /// Devolve `semantic.contract` quando um campo obrigatório está vazio ou `lang` não é uma
    /// etiqueta BCP 47.
    pub fn try_new(
        media: impl Into<String>,
        kind: impl Into<String>,
        text: impl Into<String>,
        lang: impl Into<String>,
    ) -> Result<Self, SemanticError> {
        let media = media.into();
        let kind = kind.into();
        let text = text.into();
        let lang = lang.into();
        required("alternative.media", &media)?;
        required("alternative.kind", &kind)?;
        required("alternative.text", &text)?;
        validate_lang(&lang)?;
        Ok(Self {
            media,
            kind,
            text,
            lang,
        })
    }

    /// A mídia atendida (`image`, `audio`, `video`, ...).
    #[must_use]
    pub fn media(&self) -> &str {
        &self.media
    }

    /// O papel da alternativa (`description`, `transcript`, `caption`, ...).
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// O texto já redigido da alternativa.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// O idioma BCP 47 da alternativa.
    #[must_use]
    pub fn lang(&self) -> &str {
        &self.lang
    }
}

/// Saída registrada do mesmo nó; a ordem de `ALL` é a ordem canônica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProjectionKind {
    /// Base obrigatória: nome, natureza, valor, idioma, estado e alternativas.
    Semantic,
    /// Contrato de dados estável para integradores.
    Json,
    /// Resumo determinístico para `ctx` e operador.
    Summary,
    /// Evidência reidratável derivada da base.
    Trace,
    /// Superfície visual.
    Visual,
    /// Superfície por voz.
    Voice,
    /// Superfície de operador, legível sem cor e sem terminal moderno.
    Cli,
    /// Escalar estrutural ou `null`, sem PII.
    Telemetry,
}

impl ProjectionKind {
    /// Todas as saídas registradas; novo `kind` exige entrar aqui e no `match` do projetor.
    pub const ALL: [Self; 8] = [
        Self::Semantic,
        Self::Json,
        Self::Summary,
        Self::Trace,
        Self::Visual,
        Self::Voice,
        Self::Cli,
        Self::Telemetry,
    ];

    /// O token estável da projeção.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Semantic => "semantic",
            Self::Json => "json",
            Self::Summary => "summary",
            Self::Trace => "trace",
            Self::Visual => "visual",
            Self::Voice => "voice",
            Self::Cli => "cli",
            Self::Telemetry => "telemetry",
        }
    }

    /// Analisa o token de uma porta externa; kind desconhecido falha `semantic.exhaustive`.
    ///
    /// # Errors
    ///
    /// Devolve `semantic.exhaustive` quando não há projetor registrado para o token.
    pub fn parse(input: &str) -> Result<Self, SemanticError> {
        Ok(match input {
            "semantic" => Self::Semantic,
            "json" => Self::Json,
            "summary" => Self::Summary,
            "trace" => Self::Trace,
            "visual" => Self::Visual,
            "voice" => Self::Voice,
            "cli" => Self::Cli,
            "telemetry" => Self::Telemetry,
            other => {
                return Err(SemanticError::exhaustive(format!(
                    "kind '{other}' sem projetor no registro de funções"
                )));
            }
        })
    }
}

impl TryFrom<&str> for ProjectionKind {
    type Error = SemanticError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

/// Erro estruturado no formato do envelope AIOA (`code`, `message`, `reproduce`, `hint`, `retryable`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SemanticError {
    code: &'static str,
    message: String,
    reproduce: &'static str,
    hint: &'static str,
    retryable: bool,
}

impl SemanticError {
    const CONTRACT_REPRODUCE: &'static str = "repo verify module=html-auy --strict";
    const CONTRACT_HINT: &'static str =
        "declare id, name, nature, value e lang no SemanticNode; mídia exige alternative";
    const EXHAUSTIVE_REPRODUCE: &'static str = "repo test module=html-auy --test semantic";
    const EXHAUSTIVE_HINT: &'static str =
        "kinds válidos: semantic, json, summary, trace, visual, voice, cli, telemetry";

    pub(crate) const fn contract(message: String) -> Self {
        Self {
            code: "semantic.contract",
            message,
            reproduce: Self::CONTRACT_REPRODUCE,
            hint: Self::CONTRACT_HINT,
            retryable: false,
        }
    }

    const fn exhaustive(message: String) -> Self {
        Self {
            code: "semantic.exhaustive",
            message,
            reproduce: Self::EXHAUSTIVE_REPRODUCE,
            hint: Self::EXHAUSTIVE_HINT,
            retryable: false,
        }
    }

    /// O nome do gate violado.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// A falha em uma linha.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// O comando que reproduz a falha.
    #[must_use]
    pub const fn reproduce(&self) -> &'static str {
        self.reproduce
    }

    /// A próxima ação, sem repetir o valor recebido.
    #[must_use]
    pub const fn hint(&self) -> &'static str {
        self.hint
    }

    /// `false`: a entrada inválida não muda com nova tentativa cega.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        self.retryable
    }
}

impl fmt::Display for SemanticError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

impl core::error::Error for SemanticError {}
