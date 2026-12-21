//! Verificações de conformidade do HTML final (script inline, style inline, handler inline).

use super::{Emit, Snapshot, push};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

pub(super) fn check_conformance(elements: &[Snapshot], emits: &mut Vec<Emit>) {
    for (index, element) in elements.iter().enumerate() {
        if element.tag == "script" && !element.has("src") {
            let json_ld = element
                .attr("type")
                .is_some_and(|kind| kind == "application/ld+json");
            if !json_ld {
                push(
                    emits,
                    index,
                    "no_inline_script",
                    String::from("`<script>` sem `src` e sem `application/ld+json`"),
                );
            }
        }
        if element.has("style") {
            push(
                emits,
                index,
                "no_style_attribute",
                String::from("`style=` em elemento; estilo é token"),
            );
        }
        for (name, _) in &element.attrs {
            if is_event_handler(name) {
                push(
                    emits,
                    index,
                    "no_event_handler",
                    format!("handler inline `{name}`; comportamento é asset declarado"),
                );
            }
        }
    }
}

fn is_event_handler(name: &str) -> bool {
    name.len() > 2
        && name.starts_with("on")
        && name
            .bytes()
            .skip(2)
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}
