//! Nó semântico e projeções canônicas: uma verdade, oito saídas derivadas.
//!
//! O nó é a fronteira de redação: toda validação acontece em [`SemanticNode::try_new`] e nenhuma
//! projeção consulta fonte externa. `id`, `name`, `nature`, `value` e `lang` são obrigatórios;
//! `status` e `alternative` viajam no mesmo nó. `value` é dado — nunca verbo, destino ou permissão.
//!
//! O módulo é `no_std` + `alloc`. O registro de projeções é o `match` exaustivo em
//! [`SemanticNode::project`]: acrescentar uma variante de [`ProjectionKind`] sem projetor é erro de
//! compilação, não uma superfície divergente em tempo de execução.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::{self, Write as _};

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

/// Campos que selam um [`SemanticNode`]: obrigatórios, estado e alternativas.
///
/// O agrupamento substitui sete argumentos posicionais; a validação continua apenas em
/// [`SemanticNode::try_new`], e a ordem dos campos é a mesma das projeções.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticNodeInput {
    id: String,
    name: String,
    nature: SemanticNature,
    value: String,
    lang: String,
    status: Option<SemanticStatus>,
    alternative: Vec<SemanticAlternative>,
}

impl SemanticNodeInput {
    /// Campos obrigatórios; `status` e `alternative` entram pelos builders.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        nature: SemanticNature,
        value: impl Into<String>,
        lang: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            nature,
            value: value.into(),
            lang: lang.into(),
            status: None,
            alternative: Vec::new(),
        }
    }

    /// Estado observável.
    #[must_use]
    pub const fn status(mut self, status: SemanticStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Alternativas por mídia, na ordem de declaração.
    #[must_use]
    pub fn alternative(
        mut self,
        alternatives: impl IntoIterator<Item = SemanticAlternative>,
    ) -> Self {
        self.alternative = alternatives.into_iter().collect();
        self
    }
}

/// Nó de significado imutável, selado na construção e lido por um único projetor por saída.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticNode {
    id: String,
    name: String,
    nature: SemanticNature,
    value: String,
    lang: String,
    status: Option<SemanticStatus>,
    alternative: Vec<SemanticAlternative>,
}

impl SemanticNode {
    /// Selo único: valida os campos obrigatórios, o enum fechado e a alternativa de mídia.
    ///
    /// `status` e `alternative` são opcionais; `SemanticNature::Media` exige ao menos uma alternativa.
    /// Os textos devem chegar redigidos: nenhuma projeção lê fonte fora do nó.
    ///
    /// # Errors
    ///
    /// Devolve `semantic.contract` quando `id`, `name`, `value` ou `lang` falham, quando `id`
    /// sai do alfabeto de token canônico ou quando uma natureza `media` não traz alternativa.
    pub fn try_new(input: SemanticNodeInput) -> Result<Self, SemanticError> {
        let SemanticNodeInput {
            id,
            name,
            nature,
            value,
            lang,
            status,
            alternative,
        } = input;
        validate_id(&id)?;
        required("name", &name)?;
        required("value", &value)?;
        validate_lang(&lang)?;
        if nature == SemanticNature::Media && alternative.is_empty() {
            return Err(SemanticError::contract(String::from(
                "SemanticNode com nature media exige pelo menos uma alternative",
            )));
        }

        Ok(Self {
            id,
            name,
            nature,
            value,
            lang,
            status,
            alternative,
        })
    }

    /// O token canônico compartilhado com AST, contrato, tabela, teste e CLI.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// O nome legível: o que é, não como se parece.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// O papel determinável por programa.
    #[must_use]
    pub const fn nature(&self) -> SemanticNature {
        self.nature
    }

    /// O equivalente textual já redigido do valor.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// O idioma BCP 47 do nome e do valor.
    #[must_use]
    pub fn lang(&self) -> &str {
        &self.lang
    }

    /// O estado observável, quando declarado.
    #[must_use]
    pub const fn status(&self) -> Option<SemanticStatus> {
        self.status
    }

    /// As alternativas por mídia, na ordem de declaração.
    #[must_use]
    pub fn alternatives(&self) -> &[SemanticAlternative] {
        &self.alternative
    }

    /// Projeção-base: todos os campos em ordem fixa, com escape de atributo.
    #[must_use]
    pub fn semantic(&self) -> String {
        let mut out = String::from("semantic");
        push_attr(&mut out, "id", &self.id);
        push_attr(&mut out, "name", &self.name);
        push_attr(&mut out, "nature", self.nature.as_str());
        push_attr(&mut out, "value", &self.value);
        push_attr(&mut out, "lang", &self.lang);
        if let Some(status) = self.status {
            push_attr(&mut out, "status", status.as_str());
        }
        for (index, alternative) in self.alternative.iter().enumerate() {
            let media = format!("alternative[{index}].media");
            let kind = format!("alternative[{index}].kind");
            let text = format!("alternative[{index}].text");
            let lang = format!("alternative[{index}].lang");
            push_attr(&mut out, &media, alternative.media());
            push_attr(&mut out, &kind, alternative.kind());
            push_attr(&mut out, &text, alternative.text());
            push_attr(&mut out, &lang, alternative.lang());
        }
        out
    }

    /// Contrato de dados derivado da base, escapado por `crate::escape::json_script`.
    #[must_use]
    pub fn json(&self) -> String {
        let mut raw = String::from("{");
        push_json_str(&mut raw, "id");
        raw.push(':');
        push_json_str(&mut raw, &self.id);
        raw.push_str(",\"name\":");
        push_json_str(&mut raw, &self.name);
        raw.push_str(",\"nature\":");
        push_json_str(&mut raw, self.nature.as_str());
        raw.push_str(",\"value\":");
        push_json_str(&mut raw, &self.value);
        raw.push_str(",\"lang\":");
        push_json_str(&mut raw, &self.lang);
        raw.push_str(",\"status\":");
        match self.status {
            Some(status) => push_json_str(&mut raw, status.as_str()),
            None => raw.push_str("null"),
        }
        raw.push_str(",\"alternative\":[");
        for (index, alternative) in self.alternative.iter().enumerate() {
            if index > 0 {
                raw.push(',');
            }
            raw.push_str("{\"media\":");
            push_json_str(&mut raw, alternative.media());
            raw.push_str(",\"kind\":");
            push_json_str(&mut raw, alternative.kind());
            raw.push_str(",\"text\":");
            push_json_str(&mut raw, alternative.text());
            raw.push_str(",\"lang\":");
            push_json_str(&mut raw, alternative.lang());
            raw.push('}');
        }
        raw.push_str("]}");

        let mut out = String::with_capacity(raw.len());
        crate::escape::json_script(&mut out, &raw);
        out
    }

    /// Resumo determinístico: ordem fixa e contagem de alternativas, sem corte implícito.
    #[must_use]
    pub fn summary(&self) -> String {
        let mut out = String::from("summary");
        push_attr(&mut out, "id", &self.id);
        push_attr(&mut out, "nature", self.nature.as_str());
        push_attr(&mut out, "name", &self.name);
        push_attr(&mut out, "value", &self.value);
        push_attr(&mut out, "lang", &self.lang);
        if let Some(status) = self.status {
            push_attr(&mut out, "status", status.as_str());
        }
        push_attr(
            &mut out,
            "alternative_count",
            &self.alternative.len().to_string(),
        );
        out
    }

    /// Trilha reidratável: a base e cada alternativa em ordem fixa, com escape de atributo.
    #[must_use]
    pub fn trace(&self) -> String {
        let mut out = String::from("trace");
        push_attr(&mut out, "id", &self.id);
        push_attr(&mut out, "nature", self.nature.as_str());
        push_attr(&mut out, "lang", &self.lang);
        push_attr(&mut out, "name", &self.name);
        push_attr(&mut out, "value", &self.value);
        if let Some(status) = self.status {
            push_attr(&mut out, "status", status.as_str());
        }
        for (index, alternative) in self.alternative.iter().enumerate() {
            let key = format!("alternative[{index}]");
            let composite = format!(
                "{}/{}:{} [{}]",
                alternative.media(),
                alternative.kind(),
                alternative.text(),
                alternative.lang()
            );
            push_attr(&mut out, &key, &composite);
        }
        out
    }

    /// Superfície visual: HTML nativo, sem ARIA decorativo e sem cor como único estado.
    #[must_use]
    pub fn visual(&self) -> String {
        let mut out = String::from("<span id=\"");
        crate::escape::attr(&mut out, &self.id);
        out.push_str("\" lang=\"");
        crate::escape::attr(&mut out, &self.lang);
        out.push_str("\" data-nature=\"");
        crate::escape::attr(&mut out, self.nature.as_str());
        if let Some(status) = self.status {
            out.push_str("\" data-status=\"");
            crate::escape::attr(&mut out, status.as_str());
        }
        out.push_str("\">");
        push_text_span(&mut out, "semantic-name", &self.name);
        push_text_span(&mut out, "semantic-value", &self.value);
        if let Some(status) = self.status {
            push_text_span(&mut out, "semantic-status", status.as_str());
        }
        for alternative in &self.alternative {
            out.push_str("<span class=\"semantic-alternative\" lang=\"");
            crate::escape::attr(&mut out, alternative.lang());
            out.push_str("\" data-media=\"");
            crate::escape::attr(&mut out, alternative.media());
            out.push_str("\" data-kind=\"");
            crate::escape::attr(&mut out, alternative.kind());
            out.push_str("\">");
            crate::escape::text(&mut out, alternative.text());
            out.push_str("</span>");
        }
        out.push_str("</span>");
        out
    }

    /// Superfície por voz: o mesmo `id`, os mesmos campos e o estado vocalizável.
    #[must_use]
    pub fn voice(&self) -> String {
        let mut out = String::from("voice");
        push_attr(&mut out, "id", &self.id);
        push_attr(&mut out, "lang", &self.lang);
        push_attr(&mut out, "nature", self.nature.as_str());
        push_attr(&mut out, "name", &self.name);
        push_attr(&mut out, "value", &self.value);
        if let Some(status) = self.status {
            push_attr(&mut out, "status", status.as_str());
        }
        for (index, alternative) in self.alternative.iter().enumerate() {
            let key = format!("alternative[{index}]");
            push_attr(&mut out, &key, alternative.text());
        }
        out
    }

    /// Superfície de operador: legível sem cor, sem terminal moderno e sem modo paralelo.
    #[must_use]
    pub fn cli(&self) -> String {
        let mut out = String::from("cli");
        push_attr(&mut out, "id", &self.id);
        push_attr(&mut out, "lang", &self.lang);
        push_attr(&mut out, "nature", self.nature.as_str());
        push_attr(&mut out, "name", &self.name);
        push_attr(&mut out, "value", &self.value);
        if let Some(status) = self.status {
            push_attr(&mut out, "status", status.as_str());
        }
        for (index, alternative) in self.alternative.iter().enumerate() {
            let key = format!("alternative[{index}].media");
            push_attr(&mut out, &key, alternative.media());
        }
        out
    }

    /// Escalar estrutural derivado da contagem de alternativas; `None` vira `null`.
    ///
    /// Nenhum texto do nó entra nesta saída: nome, valor e alternativas não vazam para telemetria.
    #[must_use]
    pub const fn telemetry_scalar(&self) -> Option<usize> {
        if self.alternative.is_empty() {
            None
        } else {
            Some(self.alternative.len())
        }
    }

    /// A projeção `telemetry`: `scalar|null`, sem PII.
    #[must_use]
    pub fn telemetry(&self) -> String {
        self.telemetry_scalar()
            .map_or_else(|| String::from("null"), |scalar| scalar.to_string())
    }

    /// O único despacho entre `kind` e projetor; novo `kind` sem braço aqui não compila.
    ///
    /// # Errors
    ///
    /// Nenhum `ProjectionKind` registrado falha hoje; a assinatura preserva a porta de erro para
    /// um kind sem projetor, que o `match` exaustivo recusa em compilação.
    pub fn project(&self, kind: ProjectionKind) -> Result<String, SemanticError> {
        Ok(match kind {
            ProjectionKind::Semantic => self.semantic(),
            ProjectionKind::Json => self.json(),
            ProjectionKind::Summary => self.summary(),
            ProjectionKind::Trace => self.trace(),
            ProjectionKind::Visual => self.visual(),
            ProjectionKind::Voice => self.voice(),
            ProjectionKind::Cli => self.cli(),
            ProjectionKind::Telemetry => self.telemetry(),
        })
    }

    /// Projeta um token externo: kind desconhecido falha `semantic.exhaustive`.
    ///
    /// # Errors
    ///
    /// Devolve `semantic.exhaustive` quando o token não tem projetor registrado.
    pub fn project_named(&self, kind: &str) -> Result<String, SemanticError> {
        self.project(ProjectionKind::parse(kind)?)
    }
}

fn required(field: &str, value: &str) -> Result<(), SemanticError> {
    if value.trim().is_empty() {
        return Err(SemanticError::contract(format!(
            "SemanticNode.{field} ausente ou vazio"
        )));
    }
    Ok(())
}

fn validate_id(value: &str) -> Result<(), SemanticError> {
    required("id", value)?;
    let valid = value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-' | ':'));
    if valid {
        Ok(())
    } else {
        Err(SemanticError::contract(String::from(
            "SemanticNode.id fora do alfabeto de token canônico",
        )))
    }
}

fn validate_lang(value: &str) -> Result<(), SemanticError> {
    required("lang", value)?;
    let valid = value
        .split('-')
        .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_alphanumeric()));
    if valid {
        Ok(())
    } else {
        Err(SemanticError::contract(String::from(
            "SemanticNode.lang não é uma etiqueta BCP 47",
        )))
    }
}

fn push_attr(out: &mut String, key: &str, value: &str) {
    out.push(' ');
    out.push_str(key);
    out.push_str("=\"");
    crate::escape::attr(out, value);
    out.push('"');
}

fn push_text_span(out: &mut String, class: &'static str, value: &str) {
    out.push_str("<span class=\"");
    out.push_str(class);
    out.push_str("\">");
    crate::escape::text(out, value);
    out.push_str("</span>");
}

fn push_json_str(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if other <= '\u{1f}' => {
                let _written = write!(out, "\\u{:04x}", u32::from(other));
            }
            other => out.push(other),
        }
    }
    out.push('"');
}
