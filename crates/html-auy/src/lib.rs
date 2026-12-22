//! Geração de HTML tipada: tabela de vocabulário, escape único, saída canônica.
//!
//! Sem I/O, ambiente ou locale: recebe dados e devolve bytes determinísticos.
//!
//! - **tipo**: sem `Markup::from(String)`, `<form>` sem CSRF ou atributo fora do vocabulário; `style=` é escape hatch auditado ([`Markup`], [`form`]);
//! - **bloco**: `html!` valida contra [`spec`] com `compile_error!`;
//! - **página**: `audit` (feature) reprocessa o HTML final.
//!
//! ```
//! use html_auy::{html, Text};
//!
//! let markup = html! {
//!     p class="warning" { (Text::new("atenção <agora>")) }
//! };
//! assert_eq!(markup.as_str(), r#"<p class="warning">atenção &lt;agora&gt;</p>"#);
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs, unreachable_pub)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

#[cfg(test)]
extern crate std;

// Faz `::html_auy::…` resolver dentro do próprio crate (a expansão do macro usa caminho absoluto).
extern crate self as html_auy;

pub mod agent;
pub mod asset_plan;

#[cfg(feature = "audit")]
pub mod audit;

#[doc(hidden)]
pub mod __private;
pub mod escape;
pub mod field;
pub mod form;
pub mod hint;
pub mod legacy;
pub mod list;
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
pub mod table;
pub mod third_party;
pub mod value;
pub mod view;

pub use agent::{
    AgentAnnouncement, AgentLiveRegion, AgentSpeaker, AgentToolState, ToolDescription, ToolId,
    ToolParamDescription, budget, citation, confirmation, error, message, tool_card,
};
pub use asset_plan::{
    AssetKey, AssetMode, AssetOrder, AssetPlan, AssetPlanError, AssetPolicy, CrossOriginMode,
    MediaMode, OpenPlan, ResolvedAsset, ResolvedAssets, SriMode, StrictPlan,
};
pub use field::{
    Accept, Autocapitalize, Autocorrect, ChoiceOption, EnterKeyHint, Field, FieldState, InputMode,
    InputType, SelectOption,
};
pub use form::{Action, CsrfToken, Form, Method, SubmitKey, ToolForm, UploadMethod};
pub use hint::{
    CrossOrigin, FetchPriority, Hint, ImagePreload, LegacyReferrerPolicy, Preload, PreloadAs,
    ReferrerPolicy,
};
pub use html_auy_macros::{Msg, html};
pub use list::List;
pub use markup::{Markup, Render};
pub use media::{
    Audio, Controls, CustomControls, Decoding, Img, Loading, MediaPreload, MediaSource, Picture,
    Source, Track, TrackKind, Transcript, Video,
};
pub use msg::{Msg, Text};
pub use response::{MainSwap, Partial, RegionUpdate, RequestClass, Swap, Sync};
pub use semantic::{
    ProjectionKind, SemanticAlternative, SemanticError, SemanticNature, SemanticNode,
    SemanticNodeInput, SemanticStatus,
};
pub use shell::{
    Alternate, Asset, AssetKind, Assets, DataAttr, HtmxConfig, IconPurpose, IconSize, OpenGraph,
    OpenGraphKind, Page, Pwa, PwaIcon, Regions, Robots, RobotsDirective, RootAttributes,
    SearchLink, ServiceWorker, ShellData,
};
pub use table::{
    Caption, Cell, CellSpan, DataCell, HeaderCell, Headers, Phrasing, Row, Scope, Sort, Table,
    TableBody, TableFoot, TableHead,
};
pub use third_party::{
    ExternalFrame, ExternalHtml, RenderPolicy, RenderRegistry, Sandbox, SandboxToken,
    ThirdPartyError, TrustedMarkup,
};
pub use value::{
    Alt, AttrVal, AttrValue, AudioFormat, Autocomplete, Class, ClassList, ClassToken, ColorValue,
    Date, DateTimeValue, Dir, ExternalUrl, FieldName, Fragment, HeightPx, Href, Hreflang, Id,
    ImageFormat, Integrity, JsonForScript, JsonGraph, JsonGraphError, JsonLd, LUrl, Label, Lang,
    MailAddr, Media, MediaPath, Mime, MimeError, Offset, PhoneNumber, RangeValue, Rel, Sizes, Src,
    SrcSet, Target, Timestamp, TimestampParts, Tone, Variant, WidthPx,
};
pub use view::View;
