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
use core::marker::PhantomData;

mod policy;
pub use policy::*;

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
    /// `same_origin` é derivado de `asset.href()`; `immutable` só existe quando um
    /// `AssetVersion` canônico do router foi emitido na URL, o que este tipo não recebe. Sem
    /// `AssetVersion`, nenhum asset é imutável e o consumidor precisa revalidar.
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
            let immutable = false;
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

    /// `true` somente quando a URL carrega `AssetVersion` canônico gerado pelo router.
    ///
    /// Como `AssetPlan` recebe apenas o `Asset` declarado, hoje sempre devolve `false`; cache
    /// imutável não é inferido de nome de arquivo nem de segmento hex.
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
