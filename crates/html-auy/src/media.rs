//! Mídia: imagem, `picture`, vídeo, áudio e faixas.
//!
//! Os construtores recebem valores já validados pelo crate (`Src`, `Alt`, `SrcSet`, `Sizes`) e
//! devolvem `Markup` canônico. `srcset` e `sizes` andam juntos: [`Img::responsive`] só emite os
//! dois quando ambos têm conteúdo, tal como o hint `ImagePreload`.

mod audio;
mod image;
mod media_source;
mod video;

pub use audio::Audio;
pub use image::*;
pub use media_source::MediaSource;
pub use video::*;
