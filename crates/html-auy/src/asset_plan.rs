//! Plano de assets: política tipada, ordem canônica e emissão estrita.
//!
//! `Asset`/`Assets` permanecem como estão ([`crate::shell`]); este módulo só decide **como** e
//! **em que ordem** os assets chegam ao shell. A chave é um nome dot-separated fechado, a ordem
//! canônica é `(AssetOrder, AssetKey)` e a emissão é sempre [`Assets`] — nunca um tipo paralelo.
//!
//! O tipo carrega o estado: [`AssetPlan<StrictPlan>`] começa em `Strict`, uma política abre
//! [`AssetPlan<OpenPlan>`] e `strict()` só existe no primeiro. `resolve()` existe nos dois e reduz
//! política/dynamic a uma lista estrita antes da emissão. Nada aqui lê ambiente, relógio, sessão ou
//! aleatoriedade: a política é dado, não autoridade.

use crate::hint::FetchPriority;
use crate::shell::{Asset, Assets};
use crate::value::{Media, valid_path};
use alloc::vec::Vec;
use core::fmt;
use core::marker::PhantomData;

/// Comando de reprodução de todo erro deste módulo: existe e é o sinal de pronto do módulo.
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
    /// Usa a mídia já declarada no próprio [`Asset`].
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
    pub fn new(name: &'static str, owner: &'static str) -> Option<Self> {
        Self::build(name, owner, AssetMode::Policy)
    }

    /// Política `Dynamic` com nome e dono validados.
    #[must_use]
    pub fn dynamic(name: &'static str, owner: &'static str) -> Option<Self> {
        Self::build(name, owner, AssetMode::Dynamic)
    }

    fn build(name: &'static str, owner: &'static str, mode: AssetMode) -> Option<Self> {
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

    const fn duplicate_key() -> Self {
        Self::new(
            "asset.plan.duplicate_key",
            "A chave já existe no plano com outro asset.",
            "Reutilize a chave com o mesmo asset ou escolha outra chave.",
        )
    }

    const fn mode_mismatch() -> Self {
        Self::new(
            "asset.plan.mode_mismatch",
            "O modo da política não corresponde à operação.",
            "Use AssetPolicy::new para insert_policy e AssetPolicy::dynamic para insert_dynamic.",
        )
    }

    const fn sri_required() -> Self {
        Self::new(
            "asset.plan.sri_required",
            "A política exige SRI e o asset não tem integridade.",
            "Use Asset::external_* ou with_integrity, ou SriMode::Optional.",
        )
    }

    const fn crossorigin_required() -> Self {
        Self::new(
            "asset.plan.crossorigin_required",
            "A política exige CORS e o asset não tem crossorigin.",
            "Use Asset::external_*, with_integrity ou CrossOriginMode::Optional.",
        )
    }

    const fn not_strict() -> Self {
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

/// Entrada interna do plano; a política é a única fonte de modo, ordem, prioridade e mídia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Entry<'a> {
    key: AssetKey<'a>,
    asset: Asset,
    policy: Option<AssetPolicy<'a>>,
}

/// Estado estrito: `strict()` existe somente aqui.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StrictPlan {
    _sealed: (),
}

/// Estado aberto: contém ao menos uma política e não expõe `strict()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OpenPlan {
    _sealed: (),
}

/// Plano de assets com estado no tipo.
///
/// `strict()` só compila em `AssetPlan<StrictPlan>`; `resolve()` compila nos dois e devolve a
/// mesma forma estrita de emissão. O tipo padrão é [`StrictPlan`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetPlan<S = StrictPlan> {
    entries: Vec<Entry<'static>>,
    state: PhantomData<S>,
}

impl AssetPlan<StrictPlan> {
    /// Plano vazio em estado estrito.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            state: PhantomData,
        }
    }

    /// Insere um asset sem política; chave repetida com o mesmo asset é dedupe.
    ///
    /// # Errors
    /// [`AssetPlanError::code`] `asset.plan.duplicate_key` quando a chave já existe com outro asset.
    pub fn insert_strict(
        self,
        key: AssetKey<'static>,
        asset: Asset,
    ) -> Result<Self, AssetPlanError> {
        self.insert_plain(key, asset)
    }

    /// Insere uma política e transita para [`OpenPlan`].
    ///
    /// # Errors
    /// `asset.plan.mode_mismatch` se a política não for `Policy`, ou `asset.plan.duplicate_key`
    /// se a chave já existir com outro asset.
    pub fn insert_policy(
        self,
        key: AssetKey<'static>,
        asset: Asset,
        policy: AssetPolicy<'static>,
    ) -> Result<AssetPlan<OpenPlan>, AssetPlanError> {
        check_mode(policy, AssetMode::Policy)?;
        let opened = AssetPlan::<OpenPlan> {
            entries: self.entries,
            state: PhantomData,
        };
        opened.insert_with_policy(key, asset, policy)
    }

    /// Junta dois planos, preservando o estado estrito deste.
    ///
    /// # Errors
    /// `asset.plan.duplicate_key` se uma chave aparece com assets diferentes. Políticas vindas de
    /// `other` continuam no plano e fazem [`AssetPlan::strict`] falhar em tempo de execução.
    pub fn merge<P>(self, other: AssetPlan<P>) -> Result<Self, AssetPlanError> {
        Ok(Self {
            entries: merge_entries(self.entries, other.entries)?,
            state: PhantomData,
        })
    }

    /// Assets estritos na ordem canônica.
    ///
    /// # Errors
    /// `asset.plan.not_strict` se um `merge` trouxe política para este plano; qualquer erro de
    /// validação de [`AssetPlan::resolve`] também é propagado.
    pub fn strict(&self) -> Result<Assets, AssetPlanError> {
        if self.entries.iter().any(|entry| entry.policy.is_some()) {
            return Err(AssetPlanError::not_strict());
        }
        Ok(self.resolve()?.assets())
    }
}

impl AssetPlan<OpenPlan> {
    /// Insere um asset sem política em plano aberto.
    ///
    /// # Errors
    /// `asset.plan.duplicate_key` quando a chave já existe com outro asset.
    pub fn insert_strict(
        self,
        key: AssetKey<'static>,
        asset: Asset,
    ) -> Result<Self, AssetPlanError> {
        self.insert_plain(key, asset)
    }

    /// Insere uma política em plano aberto.
    ///
    /// # Errors
    /// `asset.plan.mode_mismatch` se a política não for `Policy`, ou `asset.plan.duplicate_key`
    /// se a chave já existir com outro asset.
    pub fn insert_policy(
        self,
        key: AssetKey<'static>,
        asset: Asset,
        policy: AssetPolicy<'static>,
    ) -> Result<Self, AssetPlanError> {
        check_mode(policy, AssetMode::Policy)?;
        self.insert_with_policy(key, asset, policy)
    }

    /// Insere uma política dinâmica em plano aberto.
    ///
    /// # Errors
    /// `asset.plan.mode_mismatch` se a política não for `Dynamic`, ou `asset.plan.duplicate_key`
    /// se a chave já existir com outro asset.
    pub fn insert_dynamic(
        self,
        key: AssetKey<'static>,
        asset: Asset,
        policy: AssetPolicy<'static>,
    ) -> Result<Self, AssetPlanError> {
        check_mode(policy, AssetMode::Dynamic)?;
        self.insert_with_policy(key, asset, policy)
    }

    /// Junta outro plano qualquer, mantendo o estado aberto.
    ///
    /// # Errors
    /// `asset.plan.duplicate_key` se uma chave aparece com assets diferentes.
    pub fn merge<P>(self, other: AssetPlan<P>) -> Result<Self, AssetPlanError> {
        Ok(Self {
            entries: merge_entries(self.entries, other.entries)?,
            state: PhantomData,
        })
    }
}

impl Default for AssetPlan<StrictPlan> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S> AssetPlan<S> {
    fn insert_plain(
        mut self,
        key: AssetKey<'static>,
        asset: Asset,
    ) -> Result<Self, AssetPlanError> {
        insert_entry(&mut self.entries, key, asset, None)?;
        Ok(self)
    }

    fn insert_with_policy(
        mut self,
        key: AssetKey<'static>,
        asset: Asset,
        policy: AssetPolicy<'static>,
    ) -> Result<Self, AssetPlanError> {
        insert_entry(&mut self.entries, key, asset, Some(policy))?;
        Ok(self)
    }

    /// Quantidade de entradas antes da deduplicação de emissão.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    /// `true` se o plano não tem entradas.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Reduz o plano a assets estritos, na ordem canônica `(ordem, chave)`.
    ///
    /// Política/dynamic não viram tipo nem markup: viram metadado validado e depois [`Assets`].
    /// `same_origin` e `immutable` são derivados de `asset.href()`; nunca são declarados.
    ///
    /// # Errors
    /// `asset.plan.sri_required`, `asset.plan.crossorigin_required` ou
    /// `asset.plan.duplicate_key` quando a entrada não satisfaz a política.
    pub fn resolve(&self) -> Result<ResolvedAssets<'static>, AssetPlanError> {
        let mut items = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            let (order, priority, media) = match entry.policy {
                None => (AssetOrder::Normal, None, entry.asset.media()),
                Some(policy) => {
                    if matches!(policy.sri_mode(), SriMode::Required)
                        && entry.asset.integrity().is_none()
                    {
                        return Err(AssetPlanError::sri_required());
                    }
                    if matches!(policy.crossorigin_mode(), CrossOriginMode::Required)
                        && entry.asset.crossorigin().is_none()
                    {
                        return Err(AssetPlanError::crossorigin_required());
                    }
                    let media = match policy.media_mode() {
                        MediaMode::Inherit => entry.asset.media(),
                        MediaMode::Only(query) => Some(query),
                    };
                    (policy.asset_order(), policy.fetch_priority(), media)
                }
            };
            let same_origin = valid_path(entry.asset.href());
            let immutable = same_origin && entry.asset.href().split('/').any(has_content_hash);
            items.push(ResolvedAsset {
                key: entry.key,
                asset: entry.asset,
                order,
                same_origin,
                immutable,
                priority,
                media,
            });
        }
        items.sort_by(|left, right| {
            left.order
                .cmp(&right.order)
                .then_with(|| left.key.as_str().cmp(right.key.as_str()))
        });
        let mut unique = Vec::with_capacity(items.len());
        for item in items {
            if unique.iter().any(|kept: &ResolvedAsset<'static>| {
                kept.key == item.key || kept.asset == item.asset
            }) {
                continue;
            }
            unique.push(item);
        }
        Ok(ResolvedAssets { items: unique })
    }
}

/// Assets resolvidos em ordem canônica, sem duplicatas por chave nem por asset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedAssets<'a> {
    items: Vec<ResolvedAsset<'a>>,
}

impl<'a> ResolvedAssets<'a> {
    /// Itera na ordem canônica de emissão.
    pub fn iter(&self) -> core::slice::Iter<'_, ResolvedAsset<'a>> {
        self.items.iter()
    }

    /// Quantidade de assets emitidos.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.items.len()
    }

    /// `true` se nada será emitido.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Os assets no formato que o shell já consome; repetir não muda a ordem.
    #[must_use]
    pub fn assets(&self) -> Assets {
        let mut assets = Assets::new();
        for item in &self.items {
            assets.insert(item.asset);
        }
        assets
    }
}

impl<'a> IntoIterator for &'a ResolvedAssets<'a> {
    type Item = &'a ResolvedAsset<'a>;
    type IntoIter = core::slice::Iter<'a, ResolvedAsset<'a>>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<'a> IntoIterator for ResolvedAssets<'a> {
    type Item = ResolvedAsset<'a>;
    type IntoIter = alloc::vec::IntoIter<ResolvedAsset<'a>>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

/// Asset resolvido: metadado derivado, pronto para virar [`Assets`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedAsset<'a> {
    key: AssetKey<'a>,
    asset: Asset,
    order: AssetOrder,
    same_origin: bool,
    immutable: bool,
    priority: Option<FetchPriority>,
    media: Option<Media<'a>>,
}

impl<'a> ResolvedAsset<'a> {
    /// Chave do asset.
    #[must_use]
    pub const fn key(&self) -> AssetKey<'a> {
        self.key
    }

    /// Asset emitido, sem alteração de forma.
    #[must_use]
    pub const fn asset(&self) -> Asset {
        self.asset
    }

    /// Posição canônica.
    #[must_use]
    pub const fn order(&self) -> AssetOrder {
        self.order
    }

    /// Derivado de `valid_path(asset.href())`, não de bool declarado.
    #[must_use]
    pub const fn same_origin(&self) -> bool {
        self.same_origin
    }

    /// Derivado de segmento de path com hash de conteúdo hex minúsculo de 6 a 64 dígitos.
    #[must_use]
    pub const fn immutable(&self) -> bool {
        self.immutable
    }

    /// Prioridade efetiva, da política quando presente.
    #[must_use]
    pub const fn priority(&self) -> Option<FetchPriority> {
        self.priority
    }

    /// Mídia efetiva, da política ou do próprio asset.
    #[must_use]
    pub const fn media(&self) -> Option<Media<'a>> {
        self.media
    }
}

fn insert_entry(
    entries: &mut Vec<Entry<'static>>,
    key: AssetKey<'static>,
    asset: Asset,
    policy: Option<AssetPolicy<'static>>,
) -> Result<(), AssetPlanError> {
    if let Some(existing) = entries.iter().find(|entry| entry.key == key) {
        return if existing.asset == asset {
            Ok(())
        } else {
            Err(AssetPlanError::duplicate_key())
        };
    }
    entries.push(Entry { key, asset, policy });
    Ok(())
}

fn check_mode(policy: AssetPolicy<'_>, expected: AssetMode) -> Result<(), AssetPlanError> {
    if policy.mode() == expected {
        Ok(())
    } else {
        Err(AssetPlanError::mode_mismatch())
    }
}

fn merge_entries(
    mut left: Vec<Entry<'static>>,
    right: Vec<Entry<'static>>,
) -> Result<Vec<Entry<'static>>, AssetPlanError> {
    for entry in right {
        insert_entry(&mut left, entry.key, entry.asset, entry.policy)?;
    }
    Ok(left)
}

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

const fn valid_segment_bytes(bytes: &[u8], start: usize, end: usize) -> bool {
    let len = end.saturating_sub(start);
    if len == 0 || len > 32 {
        return false;
    }
    if !matches!(bytes[start], b'a'..=b'z') {
        return false;
    }
    let mut index = start.saturating_add(1);
    while index < end {
        if !matches!(bytes[index], b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_') {
            return false;
        }
        index = index.saturating_add(1);
    }
    true
}

fn valid_token(token: &str) -> bool {
    valid_segment(token)
}

/// Hash de conteúdo: um token isolado de 6 a 64 hex minúsculos dentro de um segmento de path.
fn has_content_hash(segment: &str) -> bool {
    segment.split(['-', '.', '_']).any(is_hex_run)
}

fn is_hex_run(token: &str) -> bool {
    (6..=64).contains(&token.len())
        && token
            .bytes()
            .all(|ch| matches!(ch, b'0'..=b'9' | b'a'..=b'f'))
}
