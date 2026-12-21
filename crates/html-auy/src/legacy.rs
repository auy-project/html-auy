//! Camada explícita para HTML legado: inline `<style>`, `<script>` e `style="…"`.
//!
//! Nada aqui é permitido por padrão. Cada uso exige uma [`LegacyPolicy`] com dono, motivo e
//! remediação, e produz um [`LegacyWarning`] no [`LegacyReport`]. O hash CSP é calculado por
//! quem tem criptografia (o consumidor); este crate só valida a forma.

mod policy;
mod render;
mod scan;

pub use policy::*;
pub use render::*;
pub use scan::*;
