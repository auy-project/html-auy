//! Locale, catálogo de mensagens e chaves de texto do portal.

#![expect(
    clippy::redundant_pub_crate,
    reason = "módulo privado do exemplo compartilha tipos e funções com o módulo raiz"
)]

use html_auy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Locale {
    PtBr,
    En,
    Es,
    Fr,
}

impl Locale {
    pub(super) const ALL: [Self; 4] = [Self::PtBr, Self::En, Self::Es, Self::Fr];

    const fn tag(self) -> &'static str {
        match self {
            Self::PtBr => "pt-BR",
            Self::En => "en",
            Self::Es => "es",
            Self::Fr => "fr",
        }
    }

    pub(super) fn from_arg(value: &str) -> Option<Self> {
        match value {
            "pt" | "pt-BR" | "pt-br" => Some(Self::PtBr),
            "en" => Some(Self::En),
            "es" => Some(Self::Es),
            "fr" => Some(Self::Fr),
            _ => None,
        }
    }

    pub(super) fn lang(self) -> Lang {
        Lang::parse(self.tag()).expect("etiqueta BCP-47 fixa")
    }

    pub(super) const fn dir(self) -> Dir {
        // Todos os locales atuais são LTR; um locale RTL entraria aqui.
        match self {
            Self::PtBr | Self::En | Self::Es | Self::Fr => Dir::Ltr,
        }
    }

    pub(super) const fn canonical(self) -> &'static str {
        match self {
            Self::PtBr => "https://prefeitura.exemplo.gov.br/",
            Self::En => "https://prefeitura.exemplo.gov.br/en/",
            Self::Es => "https://prefeitura.exemplo.gov.br/es/",
            Self::Fr => "https://prefeitura.exemplo.gov.br/fr/",
        }
    }

    pub(super) const fn path(self) -> &'static str {
        match self {
            Self::PtBr => "/",
            Self::En => "/en/",
            Self::Es => "/es/",
            Self::Fr => "/fr/",
        }
    }

    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::PtBr => "Português",
            Self::En => "English",
            Self::Es => "Español",
            Self::Fr => "Français",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Key {
    Skip,
    Title,
    Description,
    GovernmentName,
    MainNav,
    FooterNav,
    LanguageNav,
    Home,
    Services,
    News,
    Transparency,
    Contact,
    NoticeLabel,
    NoticeStrong,
    NoticeBody,
    ServicesHeading,
    Health,
    HealthDescription,
    Education,
    EducationDescription,
    Transport,
    TransportDescription,
    Environment,
    EnvironmentDescription,
    NewsHeading,
    NewsDateOne,
    NewsOneTitle,
    NewsOneBody,
    NewsDateTwo,
    NewsTwoTitle,
    NewsTwoBody,
    Address,
    Hours,
    Accessibility,
    Privacy,
    Sitemap,
    HeroEyebrow,
    HeroTitle,
    HeroBody,
    HeroButton,
}

/// Mensagem resolvida para um locale: o crate continua sem saber o que é locale.
#[derive(Clone, Copy)]
pub(super) struct Message {
    locale: Locale,
    key: Key,
}

impl Msg for Message {
    #[expect(
        clippy::too_many_lines,
        reason = "catálogo de quatro locales em um match exaustivo; dividir esconderia a tabela"
    )]
    fn as_str(self) -> &'static str {
        match self.locale {
            Locale::PtBr => match self.key {
                Key::Skip => "Pular para o conteúdo",
                Key::Title => "Portal da Prefeitura de Exemplo",
                Key::Description => {
                    "Serviços, notícias e canais de atendimento da Prefeitura de Exemplo."
                }
                Key::GovernmentName => "Prefeitura de Exemplo",
                Key::MainNav => "Navegação principal",
                Key::FooterNav => "Navegação do rodapé",
                Key::LanguageNav => "Idioma",
                Key::Home => "Início",
                Key::Services => "Serviços",
                Key::News => "Notícias",
                Key::Transparency => "Transparência",
                Key::Contact => "Contato",
                Key::NoticeLabel => "Aviso de atendimento",
                Key::NoticeStrong => "Atendimento presencial",
                Key::NoticeBody => ": de segunda a sexta, das 8h às 17h, no Paço Municipal.",
                Key::ServicesHeading => "Serviços para o cidadão",
                Key::Health => "Saúde",
                Key::HealthDescription => "Agende consultas, veja unidades e acompanhe campanhas.",
                Key::Education => "Educação",
                Key::EducationDescription => {
                    "Matrículas, escolas, calendário e transporte escolar."
                }
                Key::Transport => "Transporte",
                Key::TransportDescription => "Linhas, horários e cartão de mobilidade.",
                Key::Environment => "Meio ambiente",
                Key::EnvironmentDescription => "Coleta seletiva, denúncias e licenciamento.",
                Key::NewsHeading => "Últimas notícias",
                Key::NewsDateOne => "5 de novembro de 2026",
                Key::NewsOneTitle => "Prefeitura entrega nova frota de ônibus",
                Key::NewsOneBody => {
                    "Veículos começam a operar nas linhas municipais na próxima semana."
                }
                Key::NewsDateTwo => "4 de novembro de 2026",
                Key::NewsTwoTitle => "Feira de saúde atende neste sábado",
                Key::NewsTwoBody => "Atendimentos gratuitos, vacinação e orientação nutricional.",
                Key::Address => "Praça da República, 100 — Centro",
                Key::Hours => "Atendimento: segunda a sexta, 8h às 17h",
                Key::Accessibility => "Acessibilidade",
                Key::Privacy => "Privacidade",
                Key::Sitemap => "Mapa do site",
                Key::HeroEyebrow => "Portal do cidadão",
                Key::HeroTitle => "Serviços públicos, notícias e participação",
                Key::HeroBody => {
                    "Encontre o serviço que você precisa, acompanhe as ações da prefeitura e fale com a administração municipal."
                }
                Key::HeroButton => "Encontrar um serviço",
            },
            Locale::En => match self.key {
                Key::Skip => "Skip to content",
                Key::Title => "City Hall of Example Portal",
                Key::Description => {
                    "Services, news, and contact channels from the City Hall of Example."
                }
                Key::GovernmentName => "City Hall of Example",
                Key::MainNav => "Main navigation",
                Key::FooterNav => "Footer navigation",
                Key::LanguageNav => "Language",
                Key::Home => "Home",
                Key::Services => "Services",
                Key::News => "News",
                Key::Transparency => "Transparency",
                Key::Contact => "Contact",
                Key::NoticeLabel => "Service notice",
                Key::NoticeStrong => "In-person service",
                Key::NoticeBody => ": Monday to Friday, 8 a.m. to 5 p.m., at City Hall.",
                Key::ServicesHeading => "Services for residents",
                Key::Health => "Health",
                Key::HealthDescription => {
                    "Book appointments, find clinics, and follow health campaigns."
                }
                Key::Education => "Education",
                Key::EducationDescription => "Enrollment, schools, calendar, and school transport.",
                Key::Transport => "Transport",
                Key::TransportDescription => "Routes, schedules, and the mobility card.",
                Key::Environment => "Environment",
                Key::EnvironmentDescription => "Recycling, reports, and environmental licensing.",
                Key::NewsHeading => "Latest news",
                Key::NewsDateOne => "November 5, 2026",
                Key::NewsOneTitle => "City Hall delivers a new bus fleet",
                Key::NewsOneBody => {
                    "The vehicles will begin operating on municipal routes next week."
                }
                Key::NewsDateTwo => "November 4, 2026",
                Key::NewsTwoTitle => "Health fair takes place this Saturday",
                Key::NewsTwoBody => "Free consultations, vaccinations, and nutritional guidance.",
                Key::Address => "100 República Square — Downtown",
                Key::Hours => "Hours: Monday to Friday, 8 a.m. to 5 p.m.",
                Key::Accessibility => "Accessibility",
                Key::Privacy => "Privacy",
                Key::Sitemap => "Sitemap",
                Key::HeroEyebrow => "Citizen portal",
                Key::HeroTitle => "Public services, news, and participation",
                Key::HeroBody => {
                    "Find the service you need, follow the city government's work, and contact the municipal administration."
                }
                Key::HeroButton => "Find a service",
            },
            Locale::Es => match self.key {
                Key::Skip => "Saltar al contenido",
                Key::Title => "Portal del Ayuntamiento de Ejemplo",
                Key::Description => {
                    "Servicios, noticias y canales de atención del Ayuntamiento de Ejemplo."
                }
                Key::GovernmentName => "Ayuntamiento de Ejemplo",
                Key::MainNav => "Navegación principal",
                Key::FooterNav => "Navegación del pie de página",
                Key::LanguageNav => "Idioma",
                Key::Home => "Inicio",
                Key::Services => "Servicios",
                Key::News => "Noticias",
                Key::Transparency => "Transparencia",
                Key::Contact => "Contacto",
                Key::NoticeLabel => "Aviso de atención",
                Key::NoticeStrong => "Atención presencial",
                Key::NoticeBody => {
                    ": de lunes a viernes, de 8:00 a 17:00, en el Palacio Municipal."
                }
                Key::ServicesHeading => "Servicios para la ciudadanía",
                Key::Health => "Salud",
                Key::HealthDescription => "Programe citas, consulte centros y siga las campañas.",
                Key::Education => "Educación",
                Key::EducationDescription => {
                    "Matrículas, escuelas, calendario y transporte escolar."
                }
                Key::Transport => "Transporte",
                Key::TransportDescription => "Líneas, horarios y tarjeta de movilidad.",
                Key::Environment => "Medio ambiente",
                Key::EnvironmentDescription => {
                    "Recogida selectiva, denuncias y licencias ambientales."
                }
                Key::NewsHeading => "Últimas noticias",
                Key::NewsDateOne => "5 de noviembre de 2026",
                Key::NewsOneTitle => "El Ayuntamiento entrega una nueva flota de autobuses",
                Key::NewsOneBody => {
                    "Los vehículos comenzarán a operar en las líneas municipales la próxima semana."
                }
                Key::NewsDateTwo => "4 de noviembre de 2026",
                Key::NewsTwoTitle => "La feria de salud atiende este sábado",
                Key::NewsTwoBody => "Atenciones gratuitas, vacunación y orientación nutricional.",
                Key::Address => "Plaza de la República, 100 — Centro",
                Key::Hours => "Horario: de lunes a viernes, de 8:00 a 17:00",
                Key::Accessibility => "Accesibilidad",
                Key::Privacy => "Privacidad",
                Key::Sitemap => "Mapa del sitio",
                Key::HeroEyebrow => "Portal de la ciudadanía",
                Key::HeroTitle => "Servicios públicos, noticias y participación",
                Key::HeroBody => {
                    "Encuentre el servicio que necesita, siga las acciones del ayuntamiento y hable con la administración municipal."
                }
                Key::HeroButton => "Encontrar un servicio",
            },
            Locale::Fr => match self.key {
                Key::Skip => "Aller au contenu",
                Key::Title => "Portail de la Mairie d'Exemple",
                Key::Description => {
                    "Services, actualités et canaux de contact de la Mairie d'Exemple."
                }
                Key::GovernmentName => "Mairie d'Exemple",
                Key::MainNav => "Navigation principale",
                Key::FooterNav => "Navigation du pied de page",
                Key::LanguageNav => "Langue",
                Key::Home => "Accueil",
                Key::Services => "Services",
                Key::News => "Actualités",
                Key::Transparency => "Transparence",
                Key::Contact => "Contact",
                Key::NoticeLabel => "Avis d'accueil",
                Key::NoticeStrong => "Accueil en personne",
                Key::NoticeBody => " : du lundi au vendredi, de 8 h à 17 h, à l'hôtel de ville.",
                Key::ServicesHeading => "Services aux habitants",
                Key::Health => "Santé",
                Key::HealthDescription => {
                    "Prenez rendez-vous, trouvez des centres et suivez les campagnes."
                }
                Key::Education => "Éducation",
                Key::EducationDescription => {
                    "Inscriptions, écoles, calendrier et transport scolaire."
                }
                Key::Transport => "Transports",
                Key::TransportDescription => "Lignes, horaires et carte de mobilité.",
                Key::Environment => "Environnement",
                Key::EnvironmentDescription => {
                    "Collecte sélective, signalements et autorisations environnementales."
                }
                Key::NewsHeading => "Dernières actualités",
                Key::NewsDateOne => "5 novembre 2026",
                Key::NewsOneTitle => "La mairie livre une nouvelle flotte de bus",
                Key::NewsOneBody => {
                    "Les véhicules commenceront à circuler sur les lignes municipales la semaine prochaine."
                }
                Key::NewsDateTwo => "4 novembre 2026",
                Key::NewsTwoTitle => "La foire de la santé a lieu ce samedi",
                Key::NewsTwoBody => {
                    "Consultations gratuites, vaccination et conseils nutritionnels."
                }
                Key::Address => "100, place de la République — Centre-ville",
                Key::Hours => "Horaires : du lundi au vendredi, de 8 h à 17 h",
                Key::Accessibility => "Accessibilité",
                Key::Privacy => "Confidentialité",
                Key::Sitemap => "Plan du site",
                Key::HeroEyebrow => "Portail citoyen",
                Key::HeroTitle => "Services publics, actualités et participation",
                Key::HeroBody => {
                    "Trouvez le service dont vous avez besoin, suivez les actions de la mairie et contactez l'administration municipale."
                }
                Key::HeroButton => "Trouver un service",
            },
        }
    }
}

impl Message {
    pub(super) fn text(locale: Locale, key: Key) -> Text<'static> {
        Text::msg(Self { locale, key })
    }
}

pub(super) const fn msg(locale: Locale, key: Key) -> Message {
    Message { locale, key }
}
