//! Página completa de um portal governamental, renderizada com a API pública.
//!
//! O locale é resolvido pelo consumidor; este exemplo aceita `pt-BR`, `en`, `es` e `fr` como
//! primeiro argumento. O crate recebe o `Lang` e as mensagens já resolvidas.
//!
//! ```text
//! cargo run -p html-auy --example portal_governamental -- pt-BR
//! cargo run -p html-auy --example portal_governamental -- en
//! ```

#![expect(
    clippy::expect_used,
    reason = "exemplo autocontido: idioma e datas são constantes válidas; o panic é diagnóstico"
)]
use std::io::{self, Write};

use html_auy::Alternate;
use html_auy::prelude::*;

#[path = "portal_governamental/messages.rs"]
mod messages;

use messages::{Key, Locale, Message, msg};

struct GovernmentOrganization(Locale);

impl JsonGraph for GovernmentOrganization {
    fn write_json(&self, out: &mut String) -> Result<(), html_auy::JsonGraphError> {
        out.push_str(
            r#"{"@context":"https://schema.org","@type":"GovernmentOrganization","name":""#,
        );
        out.push_str(Message::text(self.0, Key::GovernmentName).as_str());
        out.push_str(r#"","url":""#);
        out.push_str(self.0.canonical());
        out.push_str(r#""}"#);
        Ok(())
    }
}

fn assets() -> Assets {
    [
        Asset::style("/assets/portal.css"),
        Asset::script("/assets/portal.js"),
    ]
    .into_iter()
    .collect()
}

fn alternates() -> Vec<Alternate<'static>> {
    let mut alternates: Vec<Alternate<'static>> = Locale::ALL
        .iter()
        .map(|candidate| {
            Alternate::new(
                candidate.lang(),
                ExternalUrl::parse(candidate.canonical()).expect("URL canônica"),
            )
        })
        .collect();
    alternates.push(Alternate::x_default(
        ExternalUrl::parse(Locale::PtBr.canonical()).expect("URL canônica"),
    ));
    alternates
}

fn language_switch(locale: Locale) -> Markup {
    html! {
        nav class=(Class::new("language-switch"))
            aria_label=(Label::text(msg(locale, Key::LanguageNav))) {
            ul {
                for candidate in Locale::ALL {
                    li {
                        @if candidate == locale {
                            a href=(Href::internal(LUrl::new(candidate.path()).expect("rota de locale")))
                                lang=(candidate.lang())
                                hreflang=(candidate.lang())
                                rel="alternate"
                                class=(Class::new("lang-link"))
                                aria_current="page" {
                                Text::new(candidate.label())
                            }
                        } @else {
                            a href=(Href::internal(LUrl::new(candidate.path()).expect("rota de locale")))
                                lang=(candidate.lang())
                                hreflang=(candidate.lang())
                                rel="alternate"
                                class=(Class::new("lang-link")) {
                                Text::new(candidate.label())
                            }
                        }
                    }
                }
            }
        }
    }
}

fn header(locale: Locale) -> Markup {
    html! {
        header class=(Class::new("site-header")) {
            div class=(Class::new("wrap header-inner")) {
                a class=(Class::new("brand")) href="/" {
                    span class=(Class::new("brand-mark")) aria_hidden="true" {
                        Text::new("P")
                    }
                    Message::text(locale, Key::GovernmentName)
                }
                nav aria_label=(Label::text(msg(locale, Key::MainNav))) {
                    ul class=(Class::new("main-nav")) {
                        li {
                            a href=(Href::internal(LUrl::new(locale.path()).expect("rota de locale"))) aria_current="page" {
                                Message::text(locale, Key::Home)
                            }
                        }
                        li { a href="/servicos" { Message::text(locale, Key::Services) } }
                        li { a href="/noticias" { Message::text(locale, Key::News) } }
                        li {
                            a href="/transparencia" {
                                Message::text(locale, Key::Transparency)
                            }
                        }
                        li { a href="/contato" { Message::text(locale, Key::Contact) } }
                    }
                }
                (language_switch(locale))
            }
        }
    }
}

fn notice(locale: Locale) -> Markup {
    html! {
        aside class=(Class::new("notice")) aria_label=(Label::text(msg(locale, Key::NoticeLabel))) {
            p {
                strong { Message::text(locale, Key::NoticeStrong) }
                Message::text(locale, Key::NoticeBody)
            }
        }
    }
}

fn services(locale: Locale) -> Markup {
    html! {
        section class=(Class::new("section")) {
            div class=(Class::new("wrap")) {
                h2 { Message::text(locale, Key::ServicesHeading) }
                ul class=(Class::new("card-grid")) {
                    li {
                        a class=(Class::new("card")) href="/servicos/saude" {
                            h3 { Message::text(locale, Key::Health) }
                            p { Message::text(locale, Key::HealthDescription) }
                        }
                    }
                    li {
                        a class=(Class::new("card")) href="/servicos/educacao" {
                            h3 { Message::text(locale, Key::Education) }
                            p { Message::text(locale, Key::EducationDescription) }
                        }
                    }
                    li {
                        a class=(Class::new("card")) href="/servicos/transporte" {
                            h3 { Message::text(locale, Key::Transport) }
                            p { Message::text(locale, Key::TransportDescription) }
                        }
                    }
                    li {
                        a class=(Class::new("card")) href="/servicos/meio-ambiente" {
                            h3 { Message::text(locale, Key::Environment) }
                            p { Message::text(locale, Key::EnvironmentDescription) }
                        }
                    }
                }
            }
        }
    }
}

fn news(locale: Locale) -> Markup {
    let first = Date::new(2026, 11, 5).expect("data fixa");
    let second = Date::new(2026, 11, 4).expect("data fixa");
    html! {
        section class=(Class::new("section section-alt")) {
            div class=(Class::new("wrap")) {
                h2 { Message::text(locale, Key::NewsHeading) }
                ul class=(Class::new("news-list")) {
                    li {
                        article {
                            p class=(Class::new("date")) {
                                time datetime=(first) {
                                    Message::text(locale, Key::NewsDateOne)
                                }
                            }
                            h3 {
                                a href="/noticias/nova-frota" {
                                    Message::text(locale, Key::NewsOneTitle)
                                }
                            }
                            p { Message::text(locale, Key::NewsOneBody) }
                        }
                    }
                    li {
                        article {
                            p class=(Class::new("date")) {
                                time datetime=(second) {
                                    Message::text(locale, Key::NewsDateTwo)
                                }
                            }
                            h3 {
                                a href="/noticias/feira-saude" {
                                    Message::text(locale, Key::NewsTwoTitle)
                                }
                            }
                            p { Message::text(locale, Key::NewsTwoBody) }
                        }
                    }
                }
            }
        }
    }
}

fn footer(locale: Locale) -> Markup {
    html! {
        footer class=(Class::new("site-footer")) {
            div class=(Class::new("wrap footer-grid")) {
                div {
                    h2 { Message::text(locale, Key::GovernmentName) }
                    p { Message::text(locale, Key::Address) }
                    p { Message::text(locale, Key::Hours) }
                }
                nav aria_label=(Label::text(msg(locale, Key::FooterNav))) {
                    ul {
                        li { a href="/acessibilidade" { Message::text(locale, Key::Accessibility) } }
                        li { a href="/privacidade" { Message::text(locale, Key::Privacy) } }
                        li { a href="/mapa-do-site" { Message::text(locale, Key::Sitemap) } }
                    }
                }
            }
        }
    }
}

fn page(locale: Locale) -> Page {
    let regions = Regions::new()
        .header(header(locale))
        .before_main(notice(locale))
        .footer(footer(locale));

    let data = ShellData::new(
        Message::text(locale, Key::Title),
        Message::text(locale, Key::GovernmentName),
        locale.lang(),
    )
    .description(Message::text(locale, Key::Description))
    .canonical(ExternalUrl::parse(locale.canonical()).expect("URL canônica"))
    .dir(locale.dir())
    .alternates(alternates())
    .skip(Message::text(locale, Key::Skip))
    .assets(assets())
    .schemas(vec![
        JsonLd::try_graph(&GovernmentOrganization(locale)).expect("JSON-LD válido"),
    ])
    .regions(regions);

    let main = html! {
        section class=(Class::new("hero")) {
            div class=(Class::new("wrap")) {
                p class=(Class::new("eyebrow")) { Message::text(locale, Key::HeroEyebrow) }
                h2 { Message::text(locale, Key::HeroTitle) }
                p { Message::text(locale, Key::HeroBody) }
                a class=(Class::new("button")) href="/servicos" {
                    Message::text(locale, Key::HeroButton)
                }
            }
        }
        (Markup::concat([services(locale), news(locale)]))
    };

    Page::new(&data, View::new(main))
}

fn main() -> io::Result<()> {
    let locale = match std::env::args().nth(1) {
        None => Locale::PtBr,
        Some(value) => Locale::from_arg(&value).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "locale inválido; use pt-BR, en, es ou fr",
            )
        })?,
    };
    let page = page(locale);
    let mut out = io::stdout().lock();
    out.write_all(page.markup().as_str().as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Locale, page};

    #[test]
    fn locales_change_lang_title_and_alternates() {
        for (locale, lang, title, services) in [
            (
                Locale::PtBr,
                "pt-BR",
                "Portal da Prefeitura de Exemplo",
                "Serviços para o cidadão",
            ),
            (
                Locale::En,
                "en",
                "City Hall of Example Portal",
                "Services for residents",
            ),
            (
                Locale::Es,
                "es",
                "Portal del Ayuntamiento de Ejemplo",
                "Servicios para la ciudadanía",
            ),
            (
                Locale::Fr,
                "fr",
                "Portail de la Mairie d&#x27;Exemple",
                "Services aux habitants",
            ),
        ] {
            let page = page(locale);
            let markup = page.markup().as_str();
            assert!(
                markup.contains(&format!("<html lang=\"{lang}\" dir=\"ltr\">")),
                "{lang}"
            );
            assert!(
                markup.contains(&format!("<title>{title}</title>")),
                "{lang}"
            );
            assert!(
                markup.contains(&format!(">{services}</h2>")),
                "catálogo de {lang}"
            );
            assert!(
                markup.contains(&format!(
                    "<link rel=\"canonical\" href=\"{}\">",
                    locale.canonical()
                )),
                "canonical de {lang}"
            );
            assert!(markup.contains("hreflang=\"fr\""), "{lang}");
            assert!(markup.contains("hreflang=\"x-default\""), "{lang}");
            assert!(markup.contains("class=\"language-switch\""), "{lang}");
            for candidate in Locale::ALL {
                assert!(
                    markup.contains(&format!("href=\"{}\"", candidate.path())),
                    "link {} em {lang}",
                    candidate.path()
                );
            }
            assert!(
                markup.contains(&format!("aria-current=\"page\" lang=\"{lang}\"")),
                "locale atual {lang}"
            );
        }
    }
}
