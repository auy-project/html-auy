//! Import único para o uso cotidiano.
//!
//! O prelude não amplia garantias: ele só reúne os nomes que quase toda página usa. Quem precisa
//! de um tipo menos comum continua importando explicitamente.

pub use crate::{
    AgentAnnouncement, AgentLiveRegion, AgentSpeaker, Alt, Asset, Assets, Class, Date, Dir,
    ExternalUrl, HeightPx, Href, JsonForScript, JsonGraph, JsonLd, LUrl, Label, Lang, Markup, Msg,
    Offset, Page, Regions, Render, ShellData, Text, Timestamp, ToolDescription, ToolId,
    ToolParamDescription, View, WidthPx, html,
};
