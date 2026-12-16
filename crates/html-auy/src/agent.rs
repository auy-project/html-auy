//! Superfície de agente: atributos `WebMCP` tipados, semântica da conversa e região viva.
//!
//! O crate emite markup; não implementa o protocolo `WebMCP`, não decide origem exposta e não
//! transporta eventos. Saída de modelo entra como [`Text`] ou dado tipado, nunca como
//! [`crate::TrustedMarkup`].

use crate::escape;
use crate::markup::Markup;
use crate::msg::Text;
use crate::semantic::{
    SemanticError, SemanticNature, SemanticNode, SemanticNodeInput, SemanticStatus,
};
use crate::value::Id;
use alloc::format;
use alloc::string::String;

/// Id de ferramenta exposta, derivado do id da operação.
///
/// O adaptador é quem compara com o registro de operações; este tipo só impede que um `&str`
/// arbitrário vire `toolname`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ToolId<'a>(Id<'a>);

impl<'a> ToolId<'a> {
    /// Aceita somente um id já canônico (`[A-Za-z0-9_-]`, até 64 bytes).
    #[must_use]
    pub fn try_new(value: &'a str) -> Option<Self> {
        Id::try_new(value).map(Self)
    }

    /// Deriva do id de uma operação já validada.
    #[must_use]
    pub const fn from_operation_id(id: Id<'a>) -> Self {
        Self(id)
    }

    /// O nome emitido em `toolname`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// Descrição de domínio da ferramenta, não repetição do rótulo acessível.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ToolDescription<'a>(&'a str);

impl<'a> ToolDescription<'a> {
    /// `Some` para texto não vazio, até 256 bytes, sem caractere de controle.
    #[must_use]
    pub fn new(value: &'a str) -> Option<Self> {
        valid_description(value).then_some(Self(value))
    }

    /// O texto emitido em `tooldescription`.
    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.0
    }
}

/// Descrição do parâmetro de ferramenta ligada ao controle do formulário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ToolParamDescription<'a>(&'a str);

impl<'a> ToolParamDescription<'a> {
    /// `Some` para texto não vazio, até 256 bytes, sem caractere de controle.
    #[must_use]
    pub fn new(value: &'a str) -> Option<Self> {
        valid_description(value).then_some(Self(value))
    }

    /// O texto emitido em `toolparamdescription`.
    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.0
    }
}

fn valid_description(value: &str) -> bool {
    !value.is_empty() && value.len() <= 256 && !value.chars().any(char::is_control)
}

/// Quem produziu a mensagem na transcrição.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentSpeaker {
    /// O agente.
    Agent,
    /// A pessoa.
    User,
}

impl AgentSpeaker {
    /// O nome semântico do nó.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Agent => "mensagem do agente",
            Self::User => "mensagem do usuário",
        }
    }
}

/// Estado de domínio de um cartão de ferramenta, projetado em [`SemanticStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentToolState {
    /// Proposta ainda não executada.
    Proposed,
    /// Execução em curso.
    Running,
    /// Aguardando decisão humana.
    AwaitingConfirmation,
    /// Resultado disponível.
    Succeeded,
    /// Falha com motivo no cartão.
    Failed,
}

impl AgentToolState {
    /// O token estável do estado de domínio.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Running => "running",
            Self::AwaitingConfirmation => "awaiting-confirmation",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
        }
    }

    /// Projeção no enum fechado de status; não cria um enum paralelo na saída.
    #[must_use]
    pub const fn status(self) -> SemanticStatus {
        match self {
            Self::Proposed => SemanticStatus::Idle,
            Self::Running => SemanticStatus::Saving,
            Self::AwaitingConfirmation => SemanticStatus::Expiring,
            Self::Succeeded => SemanticStatus::Saved,
            Self::Failed => SemanticStatus::Error,
        }
    }
}

/// Anúncio estável para a região viva única.
///
/// Não existe variante de token/delta: anunciar cada token é inexprimível por tipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentAnnouncement<'a> {
    /// Frase concluída.
    Phrase(Text<'a>),
    /// Bloco concluído.
    Block(Text<'a>),
    /// Mudança de estado nomeada.
    State(Text<'a>),
    /// Erro, na mesma região dos demais anúncios.
    Error(Text<'a>),
}

impl<'a> AgentAnnouncement<'a> {
    /// O texto já redigido.
    #[must_use]
    pub const fn text(self) -> Text<'a> {
        match self {
            Self::Phrase(text) | Self::Block(text) | Self::State(text) | Self::Error(text) => text,
        }
    }
}

/// A região viva persistente da tela do agente.
///
/// Uma instância representa uma região; erro e conteúdo usam a mesma instância, nunca uma
/// segunda. `aria-atomic="false"` limita o anúncio ao que mudou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentLiveRegion<'a> {
    id: Id<'a>,
}

impl<'a> AgentLiveRegion<'a> {
    /// Região com id estável entre atualizações.
    #[must_use]
    pub const fn new(id: Id<'a>) -> Self {
        Self { id }
    }

    /// O id da região.
    #[must_use]
    pub fn id(&self) -> &str {
        self.id.as_str()
    }

    /// Renderiza um anúncio estável na mesma região.
    #[must_use]
    pub fn announce(&self, announcement: AgentAnnouncement<'_>) -> Markup {
        let text = announcement.text().as_str();
        let mut out = String::with_capacity(text.len().saturating_add(96));
        out.push_str("<div id=\"");
        escape::attr(&mut out, self.id.as_str());
        out.push_str("\" role=\"status\" aria-live=\"polite\" aria-atomic=\"false\">");
        escape::text(&mut out, text);
        out.push_str("</div>");
        Markup(out)
    }
}

/// Mensagem de agente ou pessoa como nó de texto.
///
/// # Errors
///
/// Devolve `semantic.contract` quando `id`, `name`, `value` ou `lang` falham.
pub fn message(
    id: impl Into<String>,
    speaker: AgentSpeaker,
    text: Text<'_>,
    lang: impl Into<String>,
) -> Result<SemanticNode, SemanticError> {
    SemanticNode::try_new(SemanticNodeInput::new(
        id,
        speaker.name(),
        SemanticNature::Text,
        text.as_str(),
        lang,
    ))
}

/// Cartão de ferramenta como agrupamento com estado de domínio.
///
/// # Errors
///
/// Devolve `semantic.contract` quando os campos do nó falham.
pub fn tool_card(
    id: impl Into<String>,
    operation: &ToolId<'_>,
    state: AgentToolState,
    summary: Text<'_>,
    lang: impl Into<String>,
) -> Result<SemanticNode, SemanticError> {
    let name = format!("ferramenta {}", operation.as_str());
    SemanticNode::try_new(
        SemanticNodeInput::new(id, name, SemanticNature::Group, summary.as_str(), lang)
            .status(state.status()),
    )
}

/// Citação legível por `source_ref`, sem abrir o payload.
///
/// # Errors
///
/// Devolve `semantic.contract` quando `source_ref`, `id` ou `lang` falham.
pub fn citation(
    id: impl Into<String>,
    source_ref: &str,
    label: Text<'_>,
    lang: impl Into<String>,
) -> Result<SemanticNode, SemanticError> {
    let name = format!("citação: {source_ref}");
    SemanticNode::try_new(SemanticNodeInput::new(
        id,
        name,
        SemanticNature::Link,
        label.as_str(),
        lang,
    ))
}

/// Confirmação pendente de efeito consequente.
///
/// Com prazo, o status é `expiring`; sem prazo, `idle`. A aceitação humana é do adaptador.
///
/// # Errors
///
/// Devolve `semantic.contract` quando `effect`, `id` ou `lang` falham.
pub fn confirmation(
    id: impl Into<String>,
    effect: Text<'_>,
    deadline: Option<Text<'_>>,
    lang: impl Into<String>,
) -> Result<SemanticNode, SemanticError> {
    let (value, status) = deadline.map_or_else(
        || (String::from(effect.as_str()), SemanticStatus::Idle),
        |deadline| {
            (
                format!("{}; prazo {}", effect.as_str(), deadline.as_str()),
                SemanticStatus::Expiring,
            )
        },
    );
    SemanticNode::try_new(
        SemanticNodeInput::new(
            id,
            "confirmação pendente",
            SemanticNature::Action,
            value,
            lang,
        )
        .status(status),
    )
}

/// Erro do agente com motivo e próxima ação no próprio nó.
///
/// # Errors
///
/// Devolve `semantic.contract` quando os campos do nó falham.
pub fn error(
    id: impl Into<String>,
    reason: Text<'_>,
    next_action: Text<'_>,
    lang: impl Into<String>,
) -> Result<SemanticNode, SemanticError> {
    let value = format!(
        "{}; próxima ação: {}",
        reason.as_str(),
        next_action.as_str()
    );
    SemanticNode::try_new(
        SemanticNodeInput::new(id, "erro do agente", SemanticNature::Status, value, lang)
            .status(SemanticStatus::Error),
    )
}

/// Custo ou orçamento em unidades menores inteiras, sem `float`.
///
/// A moeda é o código ISO de três letras maiúsculas; o expoente assumido é 2 (centavos).
///
/// # Errors
///
/// Devolve `semantic.contract` para moeda fora de `AAA` ou campos inválidos do nó.
pub fn budget(
    id: impl Into<String>,
    minor_units: u64,
    currency: &str,
    lang: impl Into<String>,
) -> Result<SemanticNode, SemanticError> {
    if currency.len() != 3 || !currency.bytes().all(|byte| byte.is_ascii_uppercase()) {
        return Err(SemanticError::contract(format!(
            "moeda '{currency}' fora do código ISO de três letras"
        )));
    }
    let value = format!("{}.{:02} {currency}", minor_units / 100, minor_units % 100);
    SemanticNode::try_new(SemanticNodeInput::new(
        id,
        "orçamento",
        SemanticNature::Money,
        value,
        lang,
    ))
}
