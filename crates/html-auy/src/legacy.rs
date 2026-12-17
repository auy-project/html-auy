//! Camada explícita para HTML legado: inline `<style>`, `<script>` e `style="…"`.
//!
//! Nada aqui é permitido por padrão. Cada uso exige uma [`LegacyPolicy`] com dono, motivo e
//! remediação, e produz um [`LegacyWarning`] no [`LegacyReport`]. O hash CSP é calculado por
//! quem tem criptografia (o consumidor); este crate só valida a forma.

use core::fmt;

use alloc::{format, string::String, vec::Vec};

use crate::{escape, markup::Markup};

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

/// Elemento inline legado localizado na fonte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InlineElement<'a> {
    kind: LegacyKind,
    opening: &'a str,
    content: &'a str,
    start: usize,
    end: usize,
}

impl<'a> InlineElement<'a> {
    /// Tipo do bloco.
    #[must_use]
    pub const fn kind(&self) -> LegacyKind {
        self.kind
    }

    /// Tag de abertura completa, de `<` a `>`.
    #[must_use]
    pub const fn opening(&self) -> &'a str {
        self.opening
    }

    /// Conteúdo entre a abertura e o fechamento.
    #[must_use]
    pub const fn content(&self) -> &'a str {
        self.content
    }

    /// Início do bloco na fonte.
    #[must_use]
    pub const fn start(&self) -> usize {
        self.start
    }

    /// Fim do bloco na fonte, depois da tag de fechamento.
    #[must_use]
    pub const fn end(&self) -> usize {
        self.end
    }
}

/// Blocos `<script>` e `<style>` na ordem da fonte.
///
/// # Errors
/// [`LegacyError::code`] `legacy.scan.unterminated` quando um bloco aberto não fecha.
pub fn scan_inline(source: &str) -> Result<Vec<InlineElement<'_>>, LegacyError> {
    let mut blocks = Vec::new();
    scan_tag(
        source,
        "<script",
        "</script>",
        LegacyKind::Script,
        &mut blocks,
    )?;
    scan_tag(source, "<style", "</style>", LegacyKind::Style, &mut blocks)?;
    blocks.sort_by_key(|block| block.start);
    Ok(blocks)
}

fn scan_tag<'a>(
    source: &'a str,
    opener: &str,
    closer: &str,
    kind: LegacyKind,
    blocks: &mut Vec<InlineElement<'a>>,
) -> Result<(), LegacyError> {
    let mut search = 0usize;
    while let Some(tail) = source.get(search..) {
        let Some(relative) = find_ci(tail, opener) else {
            break;
        };
        let start = search.saturating_add(relative);
        let after_open = start.saturating_add(opener.len());
        if !tag_boundary(source, after_open) {
            search = after_open;
            continue;
        }
        let Some(gt_relative) = source.get(after_open..).and_then(|text| text.find('>')) else {
            return Err(LegacyError::unterminated());
        };
        let gt = after_open.saturating_add(gt_relative);
        let content_start = gt.saturating_add(1);
        let Some(close_relative) = source
            .get(content_start..)
            .and_then(|text| find_ci(text, closer))
        else {
            return Err(LegacyError::unterminated());
        };
        let close = content_start.saturating_add(close_relative);
        let end = close.saturating_add(closer.len());
        let (Some(opening), Some(content)) = (
            source.get(start..content_start),
            source.get(content_start..close),
        ) else {
            return Err(LegacyError::unterminated());
        };
        blocks.push(InlineElement {
            kind,
            opening,
            content,
            start,
            end,
        });
        search = end;
    }
    Ok(())
}

fn tag_boundary(source: &str, index: usize) -> bool {
    source
        .as_bytes()
        .get(index)
        .is_none_or(|byte| byte.is_ascii_whitespace() || matches!(*byte, b'>' | b'/'))
}

fn find_ci(haystack: &str, needle: &str) -> Option<usize> {
    let haystack = haystack.as_bytes();
    let needle = needle.as_bytes();
    if needle.is_empty() {
        return Some(0);
    }
    let last = haystack.len().checked_sub(needle.len())?;
    (0..=last).find(|&index| {
        let Some(end) = index.checked_add(needle.len()) else {
            return false;
        };
        haystack
            .get(index..end)
            .is_some_and(|window| window.eq_ignore_ascii_case(needle))
    })
}

/// Atributo `style="…"` localizado em uma tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StyleAttributeElement<'a> {
    value: &'a str,
    start: usize,
    end: usize,
}

impl<'a> StyleAttributeElement<'a> {
    /// Valor entre as aspas.
    #[must_use]
    pub const fn value(&self) -> &'a str {
        self.value
    }

    /// Início do atributo na fonte, incluindo o espaço anterior.
    #[must_use]
    pub const fn start(&self) -> usize {
        self.start
    }

    /// Fim do atributo na fonte, depois da aspa de fechamento.
    #[must_use]
    pub const fn end(&self) -> usize {
        self.end
    }
}

/// Atributos `style="…"` dentro de tags, na ordem da fonte.
#[must_use]
pub fn scan_style_attributes(source: &str) -> Vec<StyleAttributeElement<'_>> {
    let mut attributes = Vec::new();
    let mut position = 0usize;
    while let Some(tag_relative) = source.get(position..).and_then(|text| text.find('<')) {
        let tag_start = position.saturating_add(tag_relative);
        let name_start = tag_start.saturating_add(1);
        let is_tag = source
            .as_bytes()
            .get(name_start)
            .is_some_and(u8::is_ascii_alphabetic);
        if !is_tag {
            position = name_start;
            continue;
        }
        let Some(end_relative) = source.get(name_start..).and_then(|text| text.find('>')) else {
            break;
        };
        let tag_end = name_start.saturating_add(end_relative);
        let Some(tag) = source.get(tag_start..=tag_end) else {
            break;
        };
        scan_tag_attributes(tag, tag_start, &mut attributes);
        position = tag_end.saturating_add(1);
    }
    attributes
}

fn scan_tag_attributes<'a>(
    tag: &'a str,
    offset: usize,
    attributes: &mut Vec<StyleAttributeElement<'a>>,
) {
    let mut index = 0usize;
    let mut quote: Option<u8> = None;
    while let Some(byte) = tag.as_bytes().get(index).copied() {
        if let Some(open) = quote {
            if byte == open {
                quote = None;
            }
            index = index.saturating_add(1);
            continue;
        }
        if matches!(byte, b'"' | b'\'') {
            quote = Some(byte);
            index = index.saturating_add(1);
            continue;
        }
        if !byte.is_ascii_whitespace() {
            index = index.saturating_add(1);
            continue;
        }
        let after_space = index.saturating_add(1);
        let Some(rest) = tag.get(after_space..) else {
            break;
        };
        if !rest.starts_with("style=\"") {
            index = after_space;
            continue;
        }
        let value_start = after_space.saturating_add("style=\"".len());
        let Some(value_end_relative) = tag.get(value_start..).and_then(|text| text.find('"'))
        else {
            break;
        };
        let value_end = value_start.saturating_add(value_end_relative);
        let end = value_end.saturating_add(1);
        let Some(value) = tag.get(value_start..value_end) else {
            break;
        };
        attributes.push(StyleAttributeElement {
            value,
            start: offset.saturating_add(index),
            end: offset.saturating_add(end),
        });
        index = end;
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
    const fn unterminated() -> Self {
        Self::new(
            "legacy.scan.unterminated",
            "Um bloco inline legado não foi fechado.",
            "Feche o elemento ou remova o trecho antes de montar.",
        )
    }

    const fn script_close() -> Self {
        Self::new(
            "legacy.inline.script_close",
            "O script inline contém `</script`.",
            "Escape ou remova a sequência: ela encerraria o elemento antes do fim.",
        )
    }

    const fn style_close() -> Self {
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
    fn from_policy(kind: LegacyKind, policy: &LegacyPolicy) -> Self {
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

    fn push(&mut self, warning: LegacyWarning) {
        self.warnings.push(warning);
    }
}

/// `<script>` inline explicitamente legado.
#[derive(Clone, Debug)]
pub struct InlineScript<'a> {
    code: &'a str,
    policy: LegacyPolicy,
}

impl<'a> InlineScript<'a> {
    /// Cria o script; a política é obrigatória.
    #[must_use]
    pub const fn new(code: &'a str, policy: LegacyPolicy) -> Self {
        Self { code, policy }
    }

    /// Renderiza e registra o aviso.
    ///
    /// # Errors
    /// [`LegacyError::code`] `legacy.inline.script_close` quando o código contém `</script`.
    pub fn render(&self, report: &mut LegacyReport) -> Result<Markup, LegacyError> {
        if contains_ascii_case_insensitive(self.code, "</script") {
            return Err(LegacyError::script_close());
        }
        let mut out = String::with_capacity(self.code.len().saturating_add(64));
        out.push_str("<script data-auy-legacy=\"inline\"");
        if let Some(nonce) = self.policy.nonce_value() {
            out.push_str(" nonce=\"");
            escape::attr(&mut out, nonce);
            out.push('"');
        }
        out.push('>');
        out.push_str(self.code);
        out.push_str("</script>");
        report.push(LegacyWarning::from_policy(LegacyKind::Script, &self.policy));
        Ok(Markup(out))
    }
}

/// `<style>` inline explicitamente legado.
#[derive(Clone, Debug)]
pub struct InlineStyle<'a> {
    css: &'a str,
    policy: LegacyPolicy,
}

impl<'a> InlineStyle<'a> {
    /// Cria o estilo; a política é obrigatória.
    #[must_use]
    pub const fn new(css: &'a str, policy: LegacyPolicy) -> Self {
        Self { css, policy }
    }

    /// Renderiza e registra o aviso.
    ///
    /// # Errors
    /// [`LegacyError::code`] `legacy.inline.style_close` quando o CSS contém `</style`.
    pub fn render(&self, report: &mut LegacyReport) -> Result<Markup, LegacyError> {
        if contains_ascii_case_insensitive(self.css, "</style") {
            return Err(LegacyError::style_close());
        }
        let mut out = String::with_capacity(self.css.len().saturating_add(48));
        out.push_str("<style data-auy-legacy=\"inline\"");
        if let Some(nonce) = self.policy.nonce_value() {
            out.push_str(" nonce=\"");
            escape::attr(&mut out, nonce);
            out.push('"');
        }
        out.push('>');
        out.push_str(self.css);
        out.push_str("</style>");
        report.push(LegacyWarning::from_policy(LegacyKind::Style, &self.policy));
        Ok(Markup(out))
    }
}

/// Atributo `style="…"` explicitamente legado, para adaptadores de shell.
#[derive(Clone, Debug)]
pub struct StyleAttribute<'a> {
    declarations: &'a str,
    policy: LegacyPolicy,
}

impl<'a> StyleAttribute<'a> {
    /// Cria o atributo; a política é obrigatória.
    #[must_use]
    pub const fn new(declarations: &'a str, policy: LegacyPolicy) -> Self {
        Self {
            declarations,
            policy,
        }
    }

    /// Política declarada, para o header CSP.
    #[must_use]
    pub const fn policy(&self) -> &LegacyPolicy {
        &self.policy
    }

    /// Renderiza `style="…"` escapado e registra o aviso.
    ///
    /// O retorno é um fragmento de atributo, não um elemento: use apenas no adaptador que
    /// monta o shell legado.
    #[must_use]
    pub fn render(&self, report: &mut LegacyReport) -> String {
        let mut out = String::from("style=\"");
        escape::attr(&mut out, self.declarations);
        out.push('"');
        report.push(LegacyWarning::from_policy(
            LegacyKind::StyleAttribute,
            &self.policy,
        ));
        out
    }
}

impl crate::sealed::Sealed for StyleAttribute<'_> {}
impl crate::value::AttrValue for StyleAttribute<'_> {
    fn write_attr(&self, out: &mut String) {
        escape::attr(out, self.declarations);
    }
}

fn contains_ascii_case_insensitive(haystack: &str, needle: &str) -> bool {
    let needle = needle.as_bytes();
    haystack
        .as_bytes()
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle))
}
