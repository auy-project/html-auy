//! Geração de HTML tipada: o vocabulário é uma tabela, o escape é único, a saída é canônica.
//!
//! O crate não faz I/O, não lê ambiente e não conhece locale: ele recebe **dados** já decididos e
//! devolve **bytes** determinísticos. As garantias são de três espécies, e cada uma mora num lugar
//! que pode ser testado:
//!
//! - **tipo** — não existe `Markup::from(String)`, nem `<form>` sem CSRF, nem atributo fora do
//!   vocabulário; `style=` só existe como escape hatch auditado. O que não compila não precisa
//!   ser revisado ([`Markup`], [`form`]);
//! - **bloco** — `html!` valida o fragmento contra [`spec`] e recusa com `compile_error!`;
//! - **página** — o módulo `audit` (feature homônima) reprocessa o HTML final quando o
//!   consumidor liga a feature.
//!
//! ```
//! use html_auy::{html, msg::Text};
//!
//! let markup = html! {
//!     p class="warning" { (Text::new("atenção <agora>")) }
//! };
//! assert_eq!(markup.as_str(), r#"<p class="warning">atenção &lt;agora&gt;</p>"#);
//! ```

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

#[cfg(test)]
extern crate std;

// Faz `::html_auy::…` resolver dentro do próprio crate (a expansão do macro usa caminho absoluto).
extern crate self as html_auy;

#[cfg(feature = "audit")]
pub mod audit;

#[doc(hidden)]
pub mod __private;
pub mod escape;
pub mod field;
pub mod form;
pub mod hint;
mod markup;
pub mod media;
mod msg;
pub(crate) mod numeric;
pub mod prelude;
pub mod response;
mod sealed;
pub mod semantic;
pub mod shell;
pub mod spec;
pub mod value;
pub mod view;

pub use field::{ChoiceOption, Field, FieldState, InputType, SelectOption};
pub use form::{Action, CsrfToken, Form, Method, SubmitKey};
pub use hint::{
    CrossOrigin, FetchPriority, Hint, ImagePreload, LegacyReferrerPolicy, Preload, PreloadAs,
    ReferrerPolicy,
};
pub use html_auy_macros::{Msg, html};
pub use markup::{Markup, Render};
pub use media::{
    Audio, Controls, CustomControls, Img, Loading, MediaPreload, Picture, Source, Track, TrackKind,
    Transcript, Video,
};
pub use msg::{Msg, Text};
pub use response::{MainSwap, Partial, RegionUpdate, RequestClass, Swap, Sync};
pub use semantic::{
    ProjectionKind, SemanticAlternative, SemanticError, SemanticNature, SemanticNode,
    SemanticStatus,
};
pub use shell::{
    Alternate, Asset, AssetKind, Assets, DataAttr, HtmxConfig, OpenGraph, OpenGraphKind, Page,
    Regions, RootAttributes, ShellData,
};
pub use value::{
    Alt, AttrVal, AttrValue, Autocomplete, Class, ClassList, ClassToken, ColorValue, Date,
    DateTimeValue, Dir, ExternalUrl, FieldName, Fragment, HeightPx, Href, Hreflang, Id, Integrity,
    JsonGraph, JsonGraphError, JsonLd, LUrl, Label, Lang, MailAddr, Media, MediaPath, Mime,
    MimeError, Offset, PhoneNumber, RangeValue, Sizes, Src, SrcSet, Timestamp, Tone, Variant,
    WidthPx,
};
pub use view::View;
