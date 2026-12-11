//! Valores de `input` que não podem vir de `AttrVal` livre.
//!
//! `color` exige uma cor CSS válida (hex ou `rgb()`), `range` exige limites coerentes.
//! O erro é acionável: diz qual valor falhou e o formato esperado.

use alloc::string::String;

/// Cor CSS para `<input type="color">`: `#rrggbb` ou `rgb(r, g, b)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorValue {
    raw: &'static str,
}

impl ColorValue {
    /// Constrói uma cor a partir de literais fixos validados.
    ///
    /// ```
    /// use html_auy::ColorValue;
    /// assert!(ColorValue::new("#3366cc").is_some());
    /// assert!(ColorValue::new("url(javascript:alert(1))").is_none());
    /// ```
    #[must_use]
    pub fn new(input: &'static str) -> Option<Self> {
        if valid_color(input) {
            Some(Self { raw: input })
        } else {
            None
        }
    }

    /// O valor como vai no atributo.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.raw
    }
}

fn valid_color(input: &str) -> bool {
    if let Some(hex) = input.strip_prefix('#') {
        return hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit());
    }
    let Some(inner) = input.strip_prefix("rgb(").and_then(|s| s.strip_suffix(')')) else {
        return false;
    };
    let mut parts = inner.split(',');
    for _ in 0..3 {
        let Some(part) = parts.next() else {
            return false;
        };
        let part = part.trim();
        let parsed = part.parse::<u16>();
        if part.is_empty()
            || part.len() > 3
            || !part.bytes().all(|byte| byte.is_ascii_digit())
            || !parsed.is_ok_and(|value| value <= 255)
        {
            return false;
        }
    }
    parts.next().is_none()
}

/// Limites e passo para `<input type="range">`: `min <= max` e `step > 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeValue {
    min: i64,
    max: i64,
    step: Option<u32>,
}

impl RangeValue {
    /// Intervalo fechado, sem passo explícito.
    #[must_use]
    pub const fn new(min: i64, max: i64) -> Option<Self> {
        if min > max {
            return None;
        }
        Some(Self {
            min,
            max,
            step: None,
        })
    }

    /// Intervalo com passo positivo.
    #[must_use]
    pub const fn stepped(min: i64, max: i64, step: u32) -> Option<Self> {
        if min > max || step == 0 {
            return None;
        }
        Some(Self {
            min,
            max,
            step: Some(step),
        })
    }

    /// Escreve os atributos `min`, `max` e `step` já no formato canônico.
    pub fn write_attrs(&self, out: &mut String) {
        out.push_str(" min=\"");
        write_i64(out, self.min);
        out.push_str("\" max=\"");
        write_i64(out, self.max);
        out.push('"');
        if let Some(step) = self.step {
            out.push_str(" step=\"");
            write_i64(out, i64::from(step));
            out.push('"');
        }
    }
}

fn write_i64(out: &mut String, value: i64) {
    crate::numeric::write_i64(out, value);
}
