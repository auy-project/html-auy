//! Política, chave e erro do plano de assets.

use crate::hint::FetchPriority;
use crate::value::Media;
use core::fmt;

const REPRODUCE: &str = "repo verify module=html-auy --strict";

/// Chave dot-separated de um asset (`app.entry`), com alfabeto fechado.
///
/// Cada segmento começa com letra minúscula e continua com `[a-z0-9_-]`; segmentos vazios,
/// maiúsculas e outros separadores são recusados. A ordem derivada é lexicográfica sobre a chave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetKey<'a>(&'a str);

impl AssetKey<'static> {
    /// `Some` só para chave dot-separated válida; nunca normaliza e nunca guarda o inválido.
    #[must_use]
    pub const fn new(key: &'static str) -> Option<Self> {
        if valid_key(key) {
            Some(Self(key))
        } else {
            None
        }
    }
}

impl<'a> AssetKey<'a> {
    /// A chave exatamente como foi validada.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.0
    }

    /// `true` quando a chave satisfaz a gramática de [`AssetKey`].
    #[must_use]
    pub const fn is_valid(key: &str) -> bool {
        valid_key(key)
    }
}

/// Posição canônico de emissão; a ordem derivada segue a declaração (`First` < `Normal` < `Last`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AssetOrder {
    /// Antes dos demais: reset, tema, polyfill.
    First,
    /// Ordem padrão.
    #[default]
    Normal,
    /// Depois dos demais: utilities, analytics.
    Last,
}

impl AssetOrder {
    /// Nome estável do valor, para diagnóstico e golden.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Normal => "normal",
            Self::Last => "last",
        }
    }
}

/// Presença obrigatória de SRI na política.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum SriMode {
    /// O asset da política precisa ter `integrity`; é o padrão.
    #[default]
    Required,
    /// SRI é opcional; o resolvedor não exige `integrity`.
    Optional,
}

/// Presença obrigatória de CORS na política.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum CrossOriginMode {
    /// O asset da política precisa ter `crossorigin`; é o padrão.
    #[default]
    Required,
    /// CORS é opcional; o resolvedor não exige `crossorigin`.
    Optional,
}

/// Consulta de mídia efetiva de um asset resolvido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaMode<'a> {
    /// Usa a mídia já declarada no próprio [`Asset`](crate::shell::Asset).
    Inherit,
    /// Substitui a mídia do asset por esta consulta.
    Only(Media<'a>),
}

/// Origem da entrada no plano: estrita, política ou dinâmica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AssetMode {
    /// Asset declarado diretamente, sem política.
    Strict,
    /// Asset com política nomeada e dono.
    Policy,
    /// Asset com política nomeada e dono, marcado como dinâmico pelo chamador.
    Dynamic,
}

impl AssetMode {
    /// Nome estável do valor, para diagnóstico e golden.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Strict => "strict",
            Self::Policy => "policy",
            Self::Dynamic => "dynamic",
        }
    }
}

/// Política de asset: nome, dono e requisitos fechados.
///
/// Os campos são privados; leitura por acessores e mutação só pelos builders. `new` produz uma
/// política `Policy` e `dynamic` uma política `Dynamic`; ambas começam com SRI e CORS obrigatórios,
/// prioridade ausente, mídia herdada e ordem `Normal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetPolicy<'a> {
    name: &'a str,
    owner: &'a str,
    mode: AssetMode,
    sri: SriMode,
    crossorigin: CrossOriginMode,
    priority: Option<FetchPriority>,
    media: MediaMode<'a>,
    order: AssetOrder,
}

impl AssetPolicy<'static> {
    /// Política `Policy` com nome e dono validados.
    #[must_use]
    pub const fn new(name: &'static str, owner: &'static str) -> Option<Self> {
        Self::build(name, owner, AssetMode::Policy)
    }

    /// Política `Dynamic` com nome e dono validados.
    #[must_use]
    pub const fn dynamic(name: &'static str, owner: &'static str) -> Option<Self> {
        Self::build(name, owner, AssetMode::Dynamic)
    }

    const fn build(name: &'static str, owner: &'static str, mode: AssetMode) -> Option<Self> {
        if !valid_token(name) || !valid_token(owner) {
            return None;
        }
        Some(Self {
            name,
            owner,
            mode,
            sri: SriMode::Required,
            crossorigin: CrossOriginMode::Required,
            priority: None,
            media: MediaMode::Inherit,
            order: AssetOrder::Normal,
        })
    }
}

impl<'a> AssetPolicy<'a> {
    /// Nome curto da política.
    #[must_use]
    pub const fn name(&self) -> &'a str {
        self.name
    }

    /// Dono da política; é dado de auditoria, não autorização de emissão.
    #[must_use]
    pub const fn owner(&self) -> &'a str {
        self.owner
    }

    /// Origem da entrada.
    #[must_use]
    pub const fn mode(&self) -> AssetMode {
        self.mode
    }

    /// Modo de SRI.
    #[must_use]
    pub const fn sri_mode(&self) -> SriMode {
        self.sri
    }

    /// Modo de CORS.
    #[must_use]
    pub const fn crossorigin_mode(&self) -> CrossOriginMode {
        self.crossorigin
    }

    /// Prioridade de download, quando declarada.
    #[must_use]
    pub const fn fetch_priority(&self) -> Option<FetchPriority> {
        self.priority
    }

    /// Mídia efetiva desejada.
    #[must_use]
    pub const fn media_mode(&self) -> MediaMode<'a> {
        self.media
    }

    /// Posição canônica.
    #[must_use]
    pub const fn asset_order(&self) -> AssetOrder {
        self.order
    }

    /// Ajusta SRI.
    #[must_use]
    pub const fn sri(mut self, mode: SriMode) -> Self {
        self.sri = mode;
        self
    }

    /// Ajusta CORS.
    #[must_use]
    pub const fn crossorigin(mut self, mode: CrossOriginMode) -> Self {
        self.crossorigin = mode;
        self
    }

    /// Declara prioridade.
    #[must_use]
    pub const fn priority(mut self, priority: FetchPriority) -> Self {
        self.priority = Some(priority);
        self
    }

    /// Declara mídia; consulta vazia equivale a herdar a mídia do asset.
    #[must_use]
    pub const fn media(mut self, media: MediaMode<'a>) -> Self {
        self.media = match media {
            MediaMode::Only(query) if query.is_empty() => MediaMode::Inherit,
            other => other,
        };
        self
    }

    /// Declara posição canônica.
    #[must_use]
    pub const fn order(mut self, order: AssetOrder) -> Self {
        self.order = order;
        self
    }
}

/// Erro estruturado do plano: código fechado, sem valor do chamador na mensagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct AssetPlanError {
    code: &'static str,
    message: &'static str,
    reproduce: &'static str,
    hint: &'static str,
    retryable: bool,
}

impl AssetPlanError {
    const fn new(code: &'static str, message: &'static str, hint: &'static str) -> Self {
        Self {
            code,
            message,
            reproduce: REPRODUCE,
            hint,
            retryable: false,
        }
    }

    pub(super) const fn duplicate_key() -> Self {
        Self::new(
            "asset.plan.duplicate_key",
            "A chave já existe no plano com outro asset.",
            "Reutilize a chave com o mesmo asset ou escolha outra chave.",
        )
    }

    pub(super) const fn mode_mismatch() -> Self {
        Self::new(
            "asset.plan.mode_mismatch",
            "O modo da política não corresponde à operação.",
            "Use AssetPolicy::new para insert_policy e AssetPolicy::dynamic para insert_dynamic.",
        )
    }

    pub(super) const fn sri_required() -> Self {
        Self::new(
            "asset.plan.sri_required",
            "A política exige SRI e o asset não tem integridade.",
            "Use Asset::external_* ou with_integrity, ou SriMode::Optional.",
        )
    }

    pub(super) const fn crossorigin_required() -> Self {
        Self::new(
            "asset.plan.crossorigin_required",
            "A política exige CORS e o asset não tem crossorigin.",
            "Use Asset::external_*, with_integrity ou CrossOriginMode::Optional.",
        )
    }

    pub(super) const fn not_strict() -> Self {
        Self::new(
            "asset.plan.not_strict",
            "O plano estrito contém uma entrada de política após merge.",
            "Use resolve() para emitir ou reconstrua o plano sem políticas.",
        )
    }

    /// Código fechado do erro; nunca contém dado do chamador.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// Mensagem curta e estável.
    #[must_use]
    pub const fn message(&self) -> &'static str {
        self.message
    }

    /// Comando que reproduz a verificação do módulo.
    #[must_use]
    pub const fn reproduce(&self) -> &'static str {
        self.reproduce
    }

    /// Próximo passo determinístico, sem repetir valor sensível.
    #[must_use]
    pub const fn hint(&self) -> &'static str {
        self.hint
    }

    /// Sempre `false`: o chamador precisa mudar a entrada, não tentar de novo.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        self.retryable
    }
}

impl fmt::Display for AssetPlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message)
    }
}

#[expect(
    clippy::indexing_slicing,
    reason = "index == bytes.len() é verificado antes do acesso; o ramo curto-circuita"
)]
const fn valid_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 {
        return false;
    }
    let mut segments = 0usize;
    let mut start = 0usize;
    let mut index = 0usize;
    while index <= bytes.len() {
        if index == bytes.len() || bytes[index] == b'.' {
            segments = segments.saturating_add(1);
            if !valid_segment_bytes(bytes, start, index) {
                return false;
            }
            start = index.saturating_add(1);
        }
        index = index.saturating_add(1);
    }
    segments <= 8
}

const fn valid_segment(segment: &str) -> bool {
    let bytes = segment.as_bytes();
    valid_segment_bytes(bytes, 0, bytes.len())
}

#[expect(
    clippy::indexing_slicing,
    reason = "start e index estão limitados a end, derivado de bytes.len() pelo chamador"
)]
const fn valid_segment_bytes(bytes: &[u8], start: usize, end: usize) -> bool {
    let len = end.saturating_sub(start);
    if len == 0 || len > 32 {
        return false;
    }
    if !bytes[start].is_ascii_lowercase() {
        return false;
    }
    let mut index = start.saturating_add(1);
    while index < end {
        let byte = bytes[index];
        if !(byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')) {
            return false;
        }
        index = index.saturating_add(1);
    }
    true
}

const fn valid_token(token: &str) -> bool {
    valid_segment(token)
}
