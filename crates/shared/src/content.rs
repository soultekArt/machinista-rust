//! The editable content fields (ADR 0006), one registry for the page, `/manage`, Inspect and the
//! static fallbacks. Storage is key/value; this module is the contract.

use crate::{CONTACT_EMAIL, LISTEN_LINKS, PRODUCT_TAGLINE};

/// The page a field belongs to. The key is stored with each row, so more pages need no migration.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Home,
}

impl Page {
    pub const fn key(self) -> &'static str {
        match self {
            Page::Home => "home",
        }
    }

    /// The page a stored row names.
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "home" => Some(Page::Home),
            _ => None,
        }
    }

    /// The pages `/manage` lists in its rail, in order. A second page is a row, not a layout change.
    pub const ALL: [Page; 1] = [Page::Home];

    /// The rail row's label.
    pub const fn label(self) -> &'static str {
        match self {
            Page::Home => "Home",
        }
    }

    /// Where the rail row leads.
    pub const fn href(self) -> &'static str {
        match self {
            Page::Home => "/manage",
        }
    }
}

/// One group of fields in `/manage`: the key its DOM id carries, the heading and summary the editor
/// shows, and the order the groups appear in. Grouping is registry data (0073), never a second list
/// in the view.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Section {
    pub key: &'static str,
    pub label: &'static str,
    pub summary: &'static str,
    pub order: u8,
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

/// What a field accepts. The storage is text; the kind is what /manage renders and what a write
/// validates.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FieldKind {
    Text,
    Multiline,
    Url,
    Email,
    Image,
}

impl FieldKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            FieldKind::Text => "text",
            FieldKind::Multiline => "multiline",
            FieldKind::Url => "url",
            FieldKind::Email => "email",
            FieldKind::Image => "image",
        }
    }

    pub const fn is_image(self) -> bool {
        matches!(self, FieldKind::Image)
    }
}

/// One editable value: its key, the page it belongs to, its form label, its kind, the prototype id
/// it edits (the Inspect anchor) and the static fallback the page renders without a row.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub key: &'static str,
    pub page: Page,
    /// The `/manage` group this field renders in.
    pub section: Section,
    pub label: &'static str,
    pub kind: FieldKind,
    pub anchor: &'static str,
    /// The `manage-field-<slug>` / `manage-reset-<slug>` id the prototype uses for this field.
    pub slug: &'static str,
    /// The field takes both columns of its group (the prototype's `md:col-span-2`).
    pub wide: bool,
    pub default: &'static str,
    /// Maximum length for text kinds, bytes for an image.
    pub max: usize,
}

/// The home page's editable fields, in the order /manage lists them.
pub const FIELDS: [Field; 11] = [
    Field {
        key: "hero.title",
        slug: "hero-title",
        wide: true,
        page: Page::Home,
        section: SECTION_HERO,
        label: "Hero title",
        kind: FieldKind::Text,
        anchor: "hero-title",
        default: PRODUCT_TAGLINE,
        max: 120,
    },
    Field {
        key: "card.image",
        slug: "card-image",
        wide: true,
        page: Page::Home,
        section: SECTION_CARD,
        label: "Card artwork",
        kind: FieldKind::Image,
        anchor: "tarot-card",
        default: "/static/soultek/card-the-dancer.png",
        max: 5_242_880,
    },
    Field {
        key: "card.alt",
        slug: "card-alt",
        wide: true,
        page: Page::Home,
        section: SECTION_CARD,
        label: "Card alt text",
        kind: FieldKind::Multiline,
        anchor: "tarot-card",
        default: "The Dancer, card XVI: a black silhouette with gold filigree on a sepia ground",
        max: 300,
    },
    Field {
        key: "card.label",
        slug: "card-label",
        wide: false,
        page: Page::Home,
        section: SECTION_CARD,
        label: "Card accessible name",
        kind: FieldKind::Text,
        anchor: "tarot-card",
        default: "Play the video for The Dancer",
        max: 160,
    },
    Field {
        key: "card.video_id",
        slug: "card-video-id",
        wide: false,
        page: Page::Home,
        section: SECTION_CARD,
        label: "Video ID",
        kind: FieldKind::Text,
        anchor: "card-video",
        default: "L0pX3p9YzhU",
        max: 11,
    },
    Field {
        key: "listen.spotify",
        slug: "listen-spotify",
        wide: false,
        page: Page::Home,
        section: SECTION_LISTEN,
        label: "Spotify",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[0].1,
        max: 500,
    },
    Field {
        key: "listen.youtube_music",
        slug: "listen-youtube-music",
        wide: false,
        page: Page::Home,
        section: SECTION_LISTEN,
        label: "YouTube Music",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[1].1,
        max: 500,
    },
    Field {
        key: "listen.apple_music",
        slug: "listen-apple-music",
        wide: false,
        page: Page::Home,
        section: SECTION_LISTEN,
        label: "Apple Music",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[2].1,
        max: 500,
    },
    Field {
        key: "listen.instagram",
        slug: "listen-instagram",
        wide: false,
        page: Page::Home,
        section: SECTION_LISTEN,
        label: "Instagram",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[3].1,
        max: 500,
    },
    Field {
        key: "header.contact_email",
        slug: "contact-email",
        wide: true,
        page: Page::Home,
        section: SECTION_SITE,
        label: "Contact email",
        kind: FieldKind::Email,
        anchor: "site-nav",
        default: CONTACT_EMAIL,
        max: 254,
    },
    Field {
        key: "footer.newsletter_body",
        slug: "newsletter-body",
        wide: true,
        page: Page::Home,
        section: SECTION_SITE,
        label: "Newsletter text",
        kind: FieldKind::Multiline,
        anchor: "newsletter",
        default: "Occasional notes from the studio: new music, screenings, the next card.",
        max: 800,
    },
];

use std::collections::HashMap;

/// A resolved field: saved text, or a saved image's media URL. Serializable because the page's
/// loader dehydrates it into the client (one render on the server, no flash).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Value {
    Text(String),
    Media(String),
}

/// The resolved page: overrides by key, with the registry's defaults for everything else.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Content {
    values: HashMap<String, Value>,
}

impl Content {
    /// The text a page renders: the saved value, or the registry's static fallback.
    pub fn text(&self, key: &str) -> &str {
        match self.values.get(key) {
            Some(Value::Text(value)) => value,
            _ => default_for(key).unwrap_or_default(),
        }
    }

    /// The image URL a page renders: the saved media URL, or the static asset.
    pub fn image(&self, key: &str) -> &str {
        match self.values.get(key) {
            Some(Value::Media(url)) => url,
            _ => default_for(key).unwrap_or_default(),
        }
    }

    /// True while the field renders its static fallback (the /manage "Default" tag).
    pub fn is_default(&self, key: &str) -> bool {
        !self.values.contains_key(key)
    }

    pub fn insert(&mut self, key: &'static str, value: Value) {
        self.values.insert(key.to_string(), value);
    }
}

/// What `/manage` needs for one render: the editor, the resolved values, and which keys are saved.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ManageData {
    pub email: String,
    pub values: HashMap<String, String>,
    pub saved: Vec<String>,
}

/// Which card `/manage` shows: first-run setup, the sign-in card, or the signed-in editor.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ManageView {
    Setup,
    Login,
    Editor { data: ManageData },
}

/// The field with this storage key, if it is in the registry.
pub fn field(key: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|field| field.key == key)
}

/// A field's static fallback.
pub fn default_for(key: &str) -> Option<&'static str> {
    field(key).map(|field| field.default)
}

/// The fields of one page, in registry order.
pub fn fields(page: Page) -> impl Iterator<Item = &'static Field> {
    FIELDS.iter().filter(move |field| field.page == page)
}

/// The fields of one page inside one section, in registry order.
pub fn section_fields(page: Page, section: Section) -> impl Iterator<Item = &'static Field> {
    FIELDS
        .iter()
        .filter(move |field| field.page == page && field.section.key == section.key)
}

/// The fields that edit one prototype id; Inspect uses this to list a picked element's fields.
pub fn fields_for_anchor(anchor: &str) -> impl Iterator<Item = &'static Field> + use<'_> {
    FIELDS.iter().filter(move |field| field.anchor == anchor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_names_every_editable_field_once() {
        assert_eq!(FIELDS.len(), 11);
        let mut keys: Vec<&str> = FIELDS.iter().map(|field| field.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), FIELDS.len(), "duplicate key");
        for field in &FIELDS {
            assert!(!field.label.is_empty(), "{}", field.key);
            assert!(!field.default.is_empty(), "{}", field.key);
            assert!(field.max > 0, "{}", field.key);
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
    fn fields_are_looked_up_by_key_and_page() {
        assert_eq!(field("hero.title").map(|f| f.kind), Some(FieldKind::Text));
        assert!(field("nope").is_none());
        assert_eq!(fields(Page::Home).count(), FIELDS.len());
        assert_eq!(default_for("card.video_id"), Some("L0pX3p9YzhU"));
    }

    #[test]
    fn one_anchor_can_own_several_fields() {
        let keys: Vec<&str> = fields_for_anchor("tarot-card").map(|f| f.key).collect();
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
            assert_eq!(Page::from_key(page.key()), Some(page));
        }
    }
}
