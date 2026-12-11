//! Traits fechados: implementação fora do crate não é superfície pública.
//!
//! O módulo é privado; os supertraits aparecem na documentação de cada trait fechado para que o
//! compilador aponte para a responsabilidade do crate quando alguém tentar implementá-los.

/// Supertrait privado de `Render` e `value::AttrValue`.
pub trait Sealed {}
