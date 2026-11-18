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
}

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
    pub label: &'static str,
    pub kind: FieldKind,
    pub anchor: &'static str,
    pub default: &'static str,
    /// Maximum length for text kinds, bytes for an image.
    pub max: usize,
}

/// The home page's editable fields, in the order /manage lists them.
pub const FIELDS: [Field; 11] = [
    Field {
        key: "hero.title",
        page: Page::Home,
        label: "Hero title",
        kind: FieldKind::Text,
        anchor: "hero-title",
        default: PRODUCT_TAGLINE,
        max: 120,
    },
    Field {
        key: "card.image",
        page: Page::Home,
        label: "Card artwork",
        kind: FieldKind::Image,
        anchor: "tarot-card",
        default: "/static/soultek/card-the-dancer.png",
        max: 5_242_880,
    },
    Field {
        key: "card.alt",
        page: Page::Home,
        label: "Card alt text",
        kind: FieldKind::Multiline,
        anchor: "tarot-card",
        default: "The Dancer, card XVI: a black silhouette with gold filigree on a sepia ground",
        max: 300,
    },
    Field {
        key: "card.label",
        page: Page::Home,
        label: "Card accessible name",
        kind: FieldKind::Text,
        anchor: "tarot-card",
        default: "Play the video for The Dancer",
        max: 160,
    },
    Field {
        key: "card.video_id",
        page: Page::Home,
        label: "Video ID",
        kind: FieldKind::Text,
        anchor: "card-video",
        default: "L0pX3p9YzhU",
        max: 11,
    },
    Field {
        key: "listen.spotify",
        page: Page::Home,
        label: "Spotify",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[0].1,
        max: 500,
    },
    Field {
        key: "listen.youtube_music",
        page: Page::Home,
        label: "YouTube Music",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[1].1,
        max: 500,
    },
    Field {
        key: "listen.apple_music",
        page: Page::Home,
        label: "Apple Music",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[2].1,
        max: 500,
    },
    Field {
        key: "listen.instagram",
        page: Page::Home,
        label: "Instagram",
        kind: FieldKind::Url,
        anchor: "listen-links",
        default: LISTEN_LINKS[3].1,
        max: 500,
    },
    Field {
        key: "header.contact_email",
        page: Page::Home,
        label: "Contact email",
        kind: FieldKind::Email,
        anchor: "site-nav",
        default: CONTACT_EMAIL,
        max: 254,
    },
    Field {
        key: "footer.newsletter_body",
        page: Page::Home,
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
}
