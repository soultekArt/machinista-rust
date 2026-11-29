//! The template-owned content vocabulary (ADR 0006, 0009): a field is a key, a page key, a kind,
//! a prototype anchor and a static fallback. The application registry lives in `site`; this module
//! never names a page, a field or an application string.

use std::collections::HashMap;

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

/// One choice in a background field: the stored value and the label the editors show.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BackgroundOption {
    pub value: &'static str,
    pub label: &'static str,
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
    /// The application registry supplies the allowed values (`none`, `color:<token>`,
    /// `shader:<key>`, `image`).
    Background(&'static [BackgroundOption]),
}

impl FieldKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            FieldKind::Text => "text",
            FieldKind::Multiline => "multiline",
            FieldKind::Url => "url",
            FieldKind::Email => "email",
            FieldKind::Image => "image",
            FieldKind::Background(_) => "background",
        }
    }

    pub const fn is_image(self) -> bool {
        matches!(self, FieldKind::Image)
    }

    /// A field that stores an uploaded file in the row's `asset` column.
    pub const fn accepts_media(self) -> bool {
        matches!(self, FieldKind::Image | FieldKind::Background(_))
    }

    pub const fn background_options(self) -> Option<&'static [BackgroundOption]> {
        match self {
            FieldKind::Background(options) => Some(options),
            _ => None,
        }
    }
}

/// A per-field rule beyond kind and length, e.g. a video id's shape. Defined in the application
/// registry, so the template validator has no key-specific branch.
pub type FieldValidator = fn(&str) -> Result<(), &'static str>;

/// One editable value: its key, the page it belongs to, its form label, its kind, the prototype id
/// it edits (the Inspect anchor) and the static fallback the page renders without a row.
#[derive(Clone, Copy)]
pub struct Field {
    pub key: &'static str,
    /// The page key from the application registry; `site::Page::key()` for the registered pages.
    pub page: &'static str,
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
    /// The application rule for this field, if it has one.
    pub validate: Option<FieldValidator>,
}

/// A resolved field: saved text, or a saved image's media URL. Serializable because the page's
/// loader dehydrates it into the client (one render on the server, no flash).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Value {
    Text(String),
    Media(String),
}

/// The resolved page: overrides by key plus the registry's defaults, so a page with no rows still
/// renders every fallback. The defaults travel with the value because the client hydrates from the
/// server's embedded JSON.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Content {
    values: HashMap<String, Value>,
    #[serde(default)]
    defaults: HashMap<String, String>,
}

impl Content {
    /// A content value carrying the registry's fallbacks and no saved overrides.
    pub fn with_defaults(fields: &[Field]) -> Self {
        let mut content = Self::default();
        for field in fields {
            content
                .defaults
                .insert(field.key.to_string(), field.default.to_string());
        }
        content
    }

    /// The text a page renders: the saved value, or the registry's static fallback.
    pub fn text(&self, key: &str) -> &str {
        match self.values.get(key) {
            Some(Value::Text(value)) => value,
            _ => self
                .defaults
                .get(key)
                .map(String::as_str)
                .unwrap_or_default(),
        }
    }

    /// The image URL a page renders: the saved media URL, or the static asset.
    pub fn image(&self, key: &str) -> &str {
        match self.values.get(key) {
            Some(Value::Media(url)) => url,
            _ => self
                .defaults
                .get(key)
                .map(String::as_str)
                .unwrap_or_default(),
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

/// The field with this storage key, if the registry contains it.
pub fn field<'a>(registry: &'a [Field], key: &str) -> Option<&'a Field> {
    registry.iter().find(|field| field.key == key)
}

/// A field's static fallback.
pub fn default_for<'a>(registry: &'a [Field], key: &str) -> Option<&'a str> {
    field(registry, key).map(|field| field.default)
}

/// The fields of one page, in registry order.
pub fn fields<'r, 'a>(registry: &'r [Field], page: &'a str) -> impl Iterator<Item = &'r Field> + 'a
where
    'r: 'a,
{
    registry.iter().filter(move |field| field.page == page)
}

/// The fields of one page inside one section, in registry order.
pub fn section_fields<'r, 'a>(
    registry: &'r [Field],
    page: &'a str,
    section: Section,
) -> impl Iterator<Item = &'r Field> + 'a
where
    'r: 'a,
{
    fields(registry, page).filter(move |field| field.section.key == section.key)
}

/// The fields that edit one prototype id on one page; Inspect uses this to list a picked element's
/// fields. The page filter is what keeps two pages with the same anchor apart.
pub fn fields_for_anchor<'r, 'a>(
    registry: &'r [Field],
    page: &'a str,
    anchor: &'a str,
) -> impl Iterator<Item = &'r Field> + 'a
where
    'r: 'a,
{
    fields(registry, page).filter(move |field| field.anchor == anchor)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: Field = Field {
        key: "page.title",
        page: "page",
        section: Section {
            key: "main",
            label: "Main",
            summary: "The main group.",
            order: 0,
        },
        label: "Title",
        kind: FieldKind::Text,
        anchor: "title",
        slug: "title",
        wide: true,
        default: "Fallback",
        max: 120,
        validate: None,
    };

    fn registry() -> &'static [Field] {
        Box::leak(vec![TEXT].into_boxed_slice())
    }

    #[test]
    fn defaults_travel_with_the_content() {
        let content = Content::with_defaults(registry());
        assert_eq!(content.text("page.title"), "Fallback");
        assert!(content.is_default("page.title"));
    }

    #[test]
    fn a_saved_value_overrides_the_default() {
        let mut content = Content::with_defaults(registry());
        content.insert("page.title", Value::Text("Saved".into()));
        assert_eq!(content.text("page.title"), "Saved");
        assert!(!content.is_default("page.title"));
    }

    #[test]
    fn fields_are_filtered_by_page_and_anchor() {
        let registry = registry();
        assert_eq!(fields(registry, "page").count(), 1);
        assert_eq!(fields(registry, "other").count(), 0);
        assert_eq!(fields_for_anchor(registry, "page", "title").count(), 1);
        assert_eq!(fields_for_anchor(registry, "other", "title").count(), 0);
        assert!(field(registry, "page.title").is_some());
        assert!(field(registry, "nope").is_none());
    }

    #[test]
    fn a_background_carries_its_options() {
        const GREEN: BackgroundOption = BackgroundOption {
            value: "color:green",
            label: "Green",
        };
        const BACKGROUND: Field = Field {
            kind: FieldKind::Background(&[GREEN]),
            ..TEXT
        };
        assert_eq!(BACKGROUND.kind.as_str(), "background");
        assert!(!BACKGROUND.kind.is_image());
        assert!(BACKGROUND.kind.accepts_media());
        assert_eq!(
            BACKGROUND
                .kind
                .background_options()
                .expect("options")
                .as_ptr(),
            (&[GREEN] as &[BackgroundOption]).as_ptr()
        );
        assert!(TEXT.kind.background_options().is_none());
    }
}
