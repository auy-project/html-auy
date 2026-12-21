//! Varredura de blocos e atributos inline legados.

use super::policy::{LegacyError, LegacyKind};
use alloc::vec::Vec;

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
