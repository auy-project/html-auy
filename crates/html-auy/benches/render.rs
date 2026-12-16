//! A/B de render e escape do `html-auy`.
//!
//! `cargo bench -p html-auy --bench render`
#![expect(
    clippy::expect_used,
    reason = "bench: entradas fixas e válidas; o panic é diagnóstico"
)]

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use html_auy::{Href, LUrl, Text, escape, html};

const ARTICLES: [(&str, bool); 10] = [
    ("Primeiro", true),
    ("Segundo", false),
    ("Terceiro", true),
    ("Quarto", false),
    ("Quinto", true),
    ("Sexto", false),
    ("Sétimo", true),
    ("Oitavo", false),
    ("Nono", true),
    ("Décimo", false),
];

fn page() -> html_auy::Markup {
    html! {
        ul {
            for (title, show) in ARTICLES {
                li {
                    @if show {
                        a href=(Href::internal(LUrl::new("/a").expect("rota"))) { Text::new(title) }
                    } @else {
                        Text::new(title)
                    }
                }
            }
        }
    }
}

fn escape_text(c: &mut Criterion) {
    let plain = "texto simples sem caracteres especiais ".repeat(250);
    let special = "a < b & c > d \"e\" 'f' ".repeat(250);
    c.bench_function("escape_plain", |b| {
        b.iter(|| {
            let mut out = String::with_capacity(plain.len());
            escape::text(&mut out, black_box(&plain));
            black_box(out)
        });
    });
    c.bench_function("escape_special", |b| {
        b.iter(|| {
            let mut out = String::with_capacity(special.len());
            escape::text(&mut out, black_box(&special));
            black_box(out)
        });
    });
}

fn render(c: &mut Criterion) {
    c.bench_function("html_page", |b| b.iter(|| black_box(page())));
}

criterion_group!(benches, render, escape_text);
criterion_main!(benches);
