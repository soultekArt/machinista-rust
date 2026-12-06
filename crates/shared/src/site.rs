//! The application-owned registry and identity (ADR 0009). A new project replaces this file, its
//! pages/views, assets, manifest and measured browser ids; the template modules in `preview/` and
//! `manage/` must not name anything in here directly.
//!
//! The current application is Soultek.

use crate::content::{self, BackgroundOption, Content, Field, FieldKind, Section};

/// The pages the application registers. The key is stored with each content row, so a second page
/// is a row here plus its view and prototype, not a database migration.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Home,
    /// Test-only page proving a non-home route gets its own prototype/view. Never in `Page::ALL`.
    #[cfg(test)]
    Fixture,
}

impl Page {
    pub const ALL: [Page; 1] = [Page::Home];

    /// The page `/manage` selects when no page is given.
    pub const DEFAULT: Page = Page::Home;

    pub const fn key(self) -> &'static str {
        match self {
            Page::Home => "home",
            #[cfg(test)]
            Page::Fixture => "fixture",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "home" => Some(Page::Home),
            #[cfg(test)]
            "fixture" => Some(Page::Fixture),
            _ => None,
        }
    }

    /// The public route that renders this page.
    pub const fn path(self) -> &'static str {
        match self {
            Page::Home => "/",
            #[cfg(test)]
            Page::Fixture => "/fixture",
        }
    }

    /// The raw prototype the review shell shows for this page.
    pub const fn prototype(self) -> &'static str {
        match self {
            Page::Home => "index",
            #[cfg(test)]
            Page::Fixture => "fixture",
        }
    }

    /// The application route -> page map the review shell uses.
    pub fn from_path(path: &str) -> Option<Page> {
        match path {
            "/" => Some(Page::Home),
            #[cfg(test)]
            "/fixture" => Some(Page::Fixture),
            _ => None,
        }
    }

    /// The rail row's label.
    pub const fn label(self) -> &'static str {
        match self {
            Page::Home => "Home",
            #[cfg(test)]
            Page::Fixture => "Fixture",
        }
    }

    /// Where the rail row leads.
    pub fn href(self) -> String {
        format!("{MANAGE_PATH}?page={}", self.key())
    }
}

/// The page used when a route or request does not name one.
pub const DEFAULT_PAGE: Page = Page::DEFAULT;

/// `/manage` is the template's editor route, not a content page; it still has a prototype.
pub const MANAGE_PATH: &str = "/manage";
pub const MANAGE_PROTOTYPE: &str = "manage";

/// What the review shell needs for one route: the prototype file it offers, and the content page
/// the frame's fields belong to (none for the editor route).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedView {
    pub prototype: &'static str,
    pub page: Option<Page>,
}

/// Resolve a route to its page and prototype. A page's own `path`/`prototype` values are the only
/// mapping a content view needs; a new page is registered in `Page` and automatically gets its
/// own view here.
pub fn view_for_path(path: &str) -> Option<ResolvedView> {
    if path == MANAGE_PATH {
        return Some(ResolvedView {
            prototype: MANAGE_PROTOTYPE,
            page: None,
        });
    }
    Page::from_path(path).map(|page| ResolvedView {
        prototype: page.prototype(),
        page: Some(page),
    })
}

pub const SECTION_HERO: Section = Section {
    key: "hero",
    label: "Hero",
    summary: "The title over the card.",
    order: 0,
};

pub const SECTION_CARD: Section = Section {
    key: "card",
    label: "Tarot card",
    summary: "The artwork, what it says to a screen reader, and the video it opens.",
    order: 1,
};

pub const SECTION_LISTEN: Section = Section {
    key: "listen",
    label: "Listening",
    summary: "The four links in the footer.",
    order: 2,
};

pub const SECTION_SITE: Section = Section {
    key: "site",
    label: "Contact and newsletter",
    summary: "The header's address and the newsletter note.",
    order: 3,
};

/// Every section, in the order `/manage` renders them.
pub const SECTIONS: [Section; 4] = [SECTION_HERO, SECTION_CARD, SECTION_LISTEN, SECTION_SITE];

/// The shader library, in step with `SPEC/assets/shaders/manifest.json` (tested below). Adding one
/// is a GLSL file, a manifest row and a row here.
pub const SHADERS: [(&str, &str); 1] = [("sand", "Desert sand")];

/// What an element's background field offers: none, a palette ground, a shader, or an upload.
pub const BACKGROUND_OPTIONS: [BackgroundOption; 7] = [
    BackgroundOption {
        value: "none",
        label: "None",
    },
    BackgroundOption {
        value: "color:canvas",
        label: "Canvas",
    },
    BackgroundOption {
        value: "color:surface",
        label: "Surface",
    },
    BackgroundOption {
        value: "color:primary",
        label: "Tan",
    },
    BackgroundOption {
        value: "color:gold-light",
        label: "Gold light",
    },
    BackgroundOption {
        value: "shader:sand",
        label: "Desert sand",
    },
    BackgroundOption {
        value: "image",
        label: "Image",
    },
];

/// The home page's editable fields, in the order /manage lists them.
pub const FIELDS: [Field; 12] = [
    Field {
        key: "hero.title",
        slug: "hero-title",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_HERO,
        label: "Hero title",
        kind: FieldKind::Text,
        anchor: "hero-title",
        default: PRODUCT_TAGLINE,
        max: 120,
        validate: None,
    },
    Field {
        key: "hero.background",
        slug: "hero-background",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_HERO,
        label: "Hero background",
        kind: FieldKind::Background(&BACKGROUND_OPTIONS),
        anchor: "home-hero",
        default: "shader:sand",
        max: 80,
        validate: None,
    },
    Field {
        key: "card.image",
        slug: "card-image",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_CARD,
        label: "Card artwork",
        kind: FieldKind::Image,
        anchor: "tarot-card",
        default: "/static/soultek/card-the-dancer.png",
        max: 5_242_880,
        validate: None,
    },
    Field {
        key: "card.alt",
        slug: "card-alt",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_CARD,
        label: "Card alt text",
        kind: FieldKind::Multiline,
        anchor: "tarot-card",
        default: "The Dancer, card XVI: a black silhouette with gold filigree on a sepia ground",
        max: 300,
        validate: None,
    },
    Field {
        key: "card.label",
        slug: "card-label",
        wide: false,
        page: Page::Home.key(),
        section: SECTION_CARD,
        label: "Card accessible name",
        kind: FieldKind::Text,
        anchor: "tarot-card",
        default: "Play the video for The Dancer",
        max: 160,
        validate: None,
    },
    Field {
        key: "card.video_id",
        slug: "card-video-id",
        wide: false,
        page: Page::Home.key(),
        section: SECTION_CARD,
        label: "Video ID",
        kind: FieldKind::Text,
        anchor: "card-video",
        default: "L0pX3p9YzhU",
        max: 11,
        validate: Some(video_id),
    },
    Field {
        key: "listen.spotify",
        slug: "listen-spotify",
        wide: false,
        page: Page::Home.key(),
        section: SECTION_LISTEN,
        label: "Spotify",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[0].1,
        max: 500,
        validate: None,
    },
    Field {
        key: "listen.youtube_music",
        slug: "listen-youtube-music",
        wide: false,
        page: Page::Home.key(),
        section: SECTION_LISTEN,
        label: "YouTube Music",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[1].1,
        max: 500,
        validate: None,
    },
    Field {
        key: "listen.apple_music",
        slug: "listen-apple-music",
        wide: false,
        page: Page::Home.key(),
        section: SECTION_LISTEN,
        label: "Apple Music",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[2].1,
        max: 500,
        validate: None,
    },
    Field {
        key: "listen.instagram",
        slug: "listen-instagram",
        wide: false,
        page: Page::Home.key(),
        section: SECTION_LISTEN,
        label: "Instagram",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[3].1,
        max: 500,
        validate: None,
    },
    Field {
        key: "header.contact_email",
        slug: "contact-email",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_SITE,
        label: "Contact email",
        kind: FieldKind::Email,
        anchor: "site-nav",
        default: CONTACT_EMAIL,
        max: 254,
        validate: None,
    },
    Field {
        key: "footer.newsletter_body",
        slug: "newsletter-body",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_SITE,
        label: "Newsletter text",
        kind: FieldKind::Multiline,
        anchor: "newsletter",
        default: "Occasional notes from the studio: new music, screenings, the next card.",
        max: 800,
        validate: None,
    },
];

/// A video id: eleven YouTube characters.
fn video_id(value: &str) -> Result<(), &'static str> {
    if value.len() == 11
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        Ok(())
    } else {
        Err("not a video id")
    }
}

/// The field with this storage key, if it is in the application registry.
pub fn field(key: &str) -> Option<&'static Field> {
    content::field(&FIELDS, key)
}

/// A field's static fallback.
pub fn default_for(key: &str) -> Option<&'static str> {
    content::default_for(&FIELDS, key)
}

/// The fields of one page, in registry order.
pub fn fields(page: Page) -> impl Iterator<Item = &'static Field> {
    content::fields(&FIELDS, page.key())
}

/// The fields of one page inside one section, in registry order.
pub fn section_fields(page: Page, section: Section) -> impl Iterator<Item = &'static Field> {
    content::section_fields(&FIELDS, page.key(), section)
}

/// The fields that edit one prototype id on one page; Inspect uses this.
pub fn fields_for_anchor<'a>(
    page: Page,
    anchor: &'a str,
) -> impl Iterator<Item = &'static Field> + 'a {
    content::fields_for_anchor(&FIELDS, page.key(), anchor)
}

/// A resolved page with every fallback, ready for the first render.
pub fn content() -> Content {
    Content::with_defaults(&FIELDS)
}

// Application identity. A new project replaces this block with its own values.

pub const AUTHOR_NAME: &str = "Soultek";
pub const PRODUCT_NAME: &str = AUTHOR_NAME;
/// The work's title, exactly as the artist writes it; the page's only `h1`.
pub const PRODUCT_TAGLINE: &str = "ImMoRtAL MemORIES";
pub const CONTACT_EMAIL: &str = "booking@soultek.art";

/// What the web app manifest says about the installed app.
pub const PWA_NAME: &str = "Soultek — ImMoRtAL MEMORIES";
pub const PWA_DESCRIPTION: &str =
    "Soultek: the music, the tarot world of Le voyage de Soulcito, and where to listen.";
pub const PWA_SHORT_NAME: &str = "Soultek";
pub const THEME_COLOR: &str = "#0A0A0A";

pub const WORDMARK: &str = "/static/soultek/soultek-logo.webp";
pub const LISTEN_ICON_DIR: &str = "/static/soultek";
pub const OG_IMAGE: &str = "/static/soultek/card-the-dancer.png";
pub const COPYRIGHT: &str = "© 2025 Soultek. All rights reserved.";

/// Where to listen: label, destination, and the brand mark in `SPEC/assets/soultek/`.
pub const LISTEN_LINKS: [(&str, &str, &str); 4] = [
    (
        "Spotify",
        "https://open.spotify.com/album/3BJ4t4KMdyO02ddTeLma8D",
        "icon-spotify",
    ),
    (
        "YouTube Music",
        "https://music.youtube.com/playlist?list=OLAK5uy_m5vxU-YpyLbuTazGk4KpoDxz_lH4BTD7s",
        "icon-youtube",
    ),
    (
        "Apple Music",
        "https://music.apple.com/nl/album/1800081440",
        "icon-apple-music",
    ),
    (
        "Instagram",
        "https://www.instagram.com/soul.tek",
        "icon-instagram",
    ),
];

/// Nav entries as (label, path). One page, one way to reach the artist.
pub const NAV: [(&str, &str); 1] = [("Get in touch", "mailto:booking@soultek.art")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_names_every_editable_field_once() {
        assert_eq!(FIELDS.len(), 12);
        let mut keys: Vec<&str> = FIELDS.iter().map(|field| field.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), FIELDS.len(), "duplicate key");
        for field in &FIELDS {
            assert!(!field.label.is_empty(), "{}", field.key);
            assert!(!field.default.is_empty(), "{}", field.key);
            assert!(field.max > 0, "{}", field.key);
            assert_eq!(field.page, Page::Home.key(), "{}", field.key);
        }
    }

    /// The anchor is the prototype id the field edits: Inspect matches on it and the page renders
    /// it, so a renamed id must not leave a field pointing at nothing.
    #[test]
    fn every_anchor_is_a_prototype_id() {
        let preview = include_str!("../../../SPEC/html/index.html");
        for field in &FIELDS {
            assert!(
                preview.contains(&format!("id=\"{}\"", field.anchor)),
                "{} has no #{}",
                field.key,
                field.anchor
            );
        }
    }

    #[test]
    fn the_hero_background_is_a_registered_option() {
        let field = field("hero.background").expect("registered");
        let options = field.kind.background_options().expect("background options");
        assert!(options.iter().any(|option| option.value == field.default));
        for option in options {
            if let Some(key) = option.value.strip_prefix("shader:") {
                assert!(
                    SHADERS.iter().any(|(shader, _)| *shader == key),
                    "unknown shader option {key}"
                );
            }
        }
        assert!(options.iter().any(|option| option.value == "image"));
        assert!(options.iter().any(|option| option.value == "none"));
    }

    #[test]
    fn the_shader_registry_matches_the_manifest() {
        let manifest = include_str!("../../../SPEC/assets/shaders/manifest.json");
        for (key, label) in SHADERS {
            assert!(
                manifest.contains(&format!("\"key\": \"{key}\"")),
                "{manifest}"
            );
            assert!(manifest.contains(label), "{}", manifest);
            assert!(manifest.contains(&format!("{key}.glsl")), "{manifest}");
        }
    }

    #[test]
    fn fields_are_looked_up_by_key_and_page() {
        assert_eq!(field("hero.title").map(|f| f.kind), Some(FieldKind::Text));
        assert!(field("nope").is_none());
        assert_eq!(fields(Page::Home).count(), FIELDS.len());
        assert_eq!(default_for("card.video_id"), Some("L0pX3p9YzhU"));
    }

    #[test]
    fn one_anchor_can_own_several_fields() {
        let keys: Vec<&str> = fields_for_anchor(Page::Home, "tarot-card")
            .map(|f| f.key)
            .collect();
        assert_eq!(keys, ["card.image", "card.alt", "card.label"]);
    }

    /// 0073: grouping is registry data. Every field sits in exactly one section, every section holds
    /// a field, and the orders are unique and consecutive so the view can render `SECTIONS` as-is.
    #[test]
    fn every_field_sits_in_one_registered_section() {
        let mut orders: Vec<u8> = SECTIONS.iter().map(|section| section.order).collect();
        orders.sort_unstable();
        assert_eq!(orders, (0..SECTIONS.len() as u8).collect::<Vec<_>>());

        let mut keys: Vec<&str> = SECTIONS.iter().map(|section| section.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), SECTIONS.len(), "duplicate section key");

        for section in SECTIONS {
            assert!(!section.label.is_empty(), "{}", section.key);
            assert!(!section.summary.is_empty(), "{}", section.key);
            assert!(
                section_fields(Page::Home, section).next().is_some(),
                "{} holds no field",
                section.key
            );
        }
        let placed: usize = SECTIONS
            .iter()
            .map(|section| section_fields(Page::Home, *section).count())
            .sum();
        assert_eq!(placed, FIELDS.len(), "a field is unplaced or placed twice");
    }

    #[test]
    fn every_page_is_listed_once_with_a_rail_row() {
        assert_eq!(Page::ALL, [Page::Home]);
        for page in Page::ALL {
            assert!(!page.label().is_empty());
            assert!(page.href().starts_with('/'));
            assert!(page.href().contains(&format!("page={}", page.key())));
            assert_eq!(Page::from_key(page.key()), Some(page));
            assert_eq!(Page::from_path(page.path()), Some(page));
            assert!(!page.prototype().is_empty());
        }
    }

    #[test]
    fn a_second_page_gets_its_own_view_not_the_home_one() {
        let view = view_for_path("/fixture").expect("fixture route");
        assert_eq!(view.page, Some(Page::Fixture));
        assert_eq!(view.prototype, "fixture");
        assert_ne!(view.prototype, Page::Home.prototype());
    }

    #[test]
    fn every_route_resolves_to_its_own_page_and_prototype() {
        for page in Page::ALL {
            let view = view_for_path(page.path()).expect("page has a view");
            assert_eq!(view.page, Some(page));
            assert_eq!(view.prototype, page.prototype());
            let prototype = format!(
                "{}/../../SPEC/html/{}.html",
                env!("CARGO_MANIFEST_DIR"),
                page.prototype()
            );
            assert!(std::path::Path::new(&prototype).is_file(), "{prototype}");
        }
        let manage = view_for_path(MANAGE_PATH).expect("manage has a view");
        assert_eq!(manage.page, None);
        assert_eq!(manage.prototype, MANAGE_PROTOTYPE);
        assert!(std::path::Path::new(&format!(
            "{}/../../SPEC/html/manage.html",
            env!("CARGO_MANIFEST_DIR")
        ))
        .is_file());
        assert!(view_for_path("/about").is_none());
    }

    #[test]
    fn the_empty_content_carries_every_fallback() {
        let content = content();
        for field in &FIELDS {
            assert_eq!(content.text(field.key), field.default, "{}", field.key);
            assert!(content.is_default(field.key), "{}", field.key);
        }
    }

    #[test]
    fn the_video_id_rule_refuses_a_bad_shape() {
        let field = field("card.video_id").expect("registered");
        let rule = field.validate.expect("has a rule");
        assert!(rule("short").is_err());
        assert!(rule("L0pX3p9YzhU").is_ok());
    }

    #[test]
    fn the_pwa_copy_is_the_products_identity() {
        assert_eq!(PWA_SHORT_NAME, PRODUCT_NAME);
        assert!(PWA_NAME.contains("Soultek"));
        assert!(PWA_DESCRIPTION.contains("Soultek"));
        assert!(THEME_COLOR.starts_with('#'));
    }

    #[test]
    fn the_nav_is_the_booking_link() {
        assert_eq!(NAV.map(|(label, _)| label), ["Get in touch"]);
        assert!(NAV[0].1.starts_with("mailto:"));
    }

    #[test]
    fn the_four_listening_links_have_a_brand_icon_each() {
        assert_eq!(LISTEN_LINKS.len(), 4);
        for (label, href, icon) in LISTEN_LINKS {
            assert!(!label.is_empty() && href.starts_with("https://"), "{label}");
            assert!(icon.starts_with("icon-"), "{label}");
        }
    }
}
