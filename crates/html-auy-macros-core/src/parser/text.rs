//! Leitura de literais de texto do `html!` e do `Msg`.

use proc_macro2::Literal;

/// Desescapa um literal de string comum (`"…"`), sem sufixo e sem raw string.
pub(crate) fn literal_text(literal: &Literal) -> Option<String> {
    let raw = literal.to_string();
    if let Some(content) = raw_text(&raw) {
        return Some(String::from(content));
    }
    let inner = raw.strip_prefix('"')?.strip_suffix('"')?;
    unescape(inner)
}

/// Conteúdo de um literal `r"…"`/`r#"…"#` (a parte entre as aspas).
fn raw_text(raw: &str) -> Option<&str> {
    let rest = raw.strip_prefix('r')?;
    let hashes = rest.chars().take_while(|ch| *ch == '#').count();
    let body = rest[hashes..].strip_prefix('"')?;
    let close = hashes.checked_add(1)?;
    if body.len() < close {
        return None;
    }
    let (content, tail) = body.split_at(body.len().checked_sub(close)?);
    if tail.starts_with('"') && tail[1..].chars().all(|ch| ch == '#') {
        Some(content)
    } else {
        None
    }
}

/// Desescapa uma string normal do Rust (o tokenizador já garantiu a forma).
fn unescape(inner: &str) -> Option<String> {
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let escaped = chars.next()?;
        match escaped {
            '"' => out.push('"'),
            '\\' => out.push('\\'),
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            '0' => out.push('\0'),
            '\'' => out.push('\''),
            'x' => {
                let hi = chars.next()?.to_digit(16)?;
                let lo = chars.next()?.to_digit(16)?;
                out.push(char::from_u32(hi.saturating_mul(16).saturating_add(lo))?);
            }
            'u' => {
                if chars.next()? != '{' {
                    return None;
                }
                let mut hex = String::new();
                loop {
                    match chars.next()? {
                        '}' => break,
                        '_' => {}
                        digit => hex.push(digit),
                    }
                }
                out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
            }
            '\n' => {
                // Continuação de linha: o Rust remove o `\` + nova linha e o espaço seguinte.
                for next in chars.by_ref() {
                    if !next.is_whitespace() {
                        out.push(next);
                        break;
                    }
                }
            }
            _ => return None,
        }
    }
    Some(out)
}
