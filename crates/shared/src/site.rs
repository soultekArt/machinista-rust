//! The application-owned registry and identity (ADR 0009).
//!
//! The application is the Machinista Rust review dashboard. The native product lives in
//! `crates/machinista-*`; this registry belongs to the template's review harness and to the later
//! browser page (ADR 0010). A new page is a row here, its view and its prototype; a field is the
//! value `/manage` and Inspect edit, anchored on the prototype id.

use crate::content::{self, Content, Field, FieldKind, Section};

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
            Page::Home => "home",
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
            Page::Home => "Dashboard",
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

pub const SECTION_OVERVIEW: Section = Section {
    key: "overview",
    label: "Overview",
    summary: "The product name, the current milestone and the one-line lead.",
    order: 0,
};

pub const SECTION_ROADMAP: Section = Section {
    key: "roadmap",
    label: "Roadmap",
    summary: "The six phases and the Milestone 0 gate.",
    order: 1,
};

pub const SECTION_CHECKLIST: Section = Section {
    key: "checklist",
    label: "Checklist",
    summary: "The MK2 acceptance steps and their current state.",
    order: 2,
};

pub const SECTION_SURFACES: Section = Section {
    key: "surfaces",
    label: "Review surfaces",
    summary: "The probe console, the plan and the hardware log.",
    order: 3,
};

/// Every section, in the order `/manage` renders them.
pub const SECTIONS: [Section; 4] = [
    SECTION_OVERVIEW,
    SECTION_ROADMAP,
    SECTION_CHECKLIST,
    SECTION_SURFACES,
];

/// The dashboard's editable fields, in the order `/manage` lists them.
pub const FIELDS: [Field; 6] = [
    Field {
        key: "overview.eyebrow",
        slug: "overview-eyebrow",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_OVERVIEW,
        label: "Eyebrow",
        kind: FieldKind::Text,
        anchor: "home-overview",
        default: "Milestone 0 · hardware spike",
        max: 80,
        validate: None,
    },
    Field {
        key: "overview.title",
        slug: "overview-title",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_OVERVIEW,
        label: "Title",
        kind: FieldKind::Text,
        anchor: "home-title",
        default: "Machinista Rust review dashboard",
        max: 120,
        validate: None,
    },
    Field {
        key: "overview.lead",
        slug: "overview-lead",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_OVERVIEW,
        label: "Lead",
        kind: FieldKind::Multiline,
        anchor: "home-overview",
        default: "The native Rust rewrite of Machinista. Milestone 0 proves the MK2 displays, controls and LEDs on real hardware before the audio engine starts.",
        max: 400,
        validate: None,
    },
    Field {
        key: "roadmap.title",
        slug: "roadmap-title",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_ROADMAP,
        label: "Roadmap heading",
        kind: FieldKind::Text,
        anchor: "home-roadmap",
        default: "Roadmap to the Machinista MVP",
        max: 120,
        validate: None,
    },
    Field {
        key: "checklist.title",
        slug: "checklist-title",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_CHECKLIST,
        label: "Checklist heading",
        kind: FieldKind::Text,
        anchor: "home-checklist",
        default: "MK2 acceptance checklist",
        max: 120,
        validate: None,
    },
    Field {
        key: "surfaces.title",
        slug: "surfaces-title",
        wide: true,
        page: Page::Home.key(),
        section: SECTION_SURFACES,
        label: "Surfaces heading",
        kind: FieldKind::Text,
        anchor: "home-prototypes",
        default: "Review surfaces",
        max: 120,
        validate: None,
    },
];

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

pub const AUTHOR_NAME: &str = "Machinista";
pub const PRODUCT_NAME: &str = AUTHOR_NAME;
/// The dashboard's short product line; the h1 itself is the editable `overview.title`.
pub const PRODUCT_TAGLINE: &str = "Machinista Rust";

/// What the web app manifest says about the installed app.
pub const PWA_NAME: &str = "Machinista Rust";
pub const PWA_DESCRIPTION: &str =
    "Milestone 0 review dashboard for the Machinista Rust controller-first rewrite.";
pub const PWA_SHORT_NAME: &str = "Machinista";
pub const THEME_COLOR: &str = "#171513";
pub const OG_IMAGE: &str = "/static/probe/mk3-left.png";
pub const COPYRIGHT: &str = "© 2026 Machinista Rust contributors. GPL-3.0-or-later.";

/// The review app's shared top-menu entries: label, stable key (active state), href.
/// Preview shows all four; production keeps the existing dashboard/manage surface only.
pub const APP_NAV: [(&str, &str, &str); 4] = [
    ("Dashboard", "dashboard", "/"),
    ("Manage", "manage", MANAGE_PATH),
    ("Library", "library", "/library"),
    ("Probe", "probe", "/probe"),
];

/// Preview-only app routes backed by the native probe/library content.
pub const PROBE_PATH: &str = "/probe";
pub const LIBRARY_PATH: &str = "/library";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_names_every_editable_field_once() {
        assert_eq!(FIELDS.len(), 6);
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
        let preview = include_str!("../../../SPEC/html/home.html");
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
        assert_eq!(
            field("overview.title").map(|f| f.kind),
            Some(FieldKind::Text)
        );
        assert!(field("nope").is_none());
        assert_eq!(fields(Page::Home).count(), FIELDS.len());
        assert_eq!(
            default_for("overview.title"),
            Some("Machinista Rust review dashboard")
        );
    }

    #[test]
    fn one_anchor_can_own_several_fields() {
        let keys: Vec<&str> = fields_for_anchor(Page::Home, "home-overview")
            .map(|f| f.key)
            .collect();
        assert_eq!(keys, ["overview.eyebrow", "overview.lead"]);
    }

    /// Grouping is registry data. Every field sits in exactly one section, every section holds a
    /// field, and the orders are unique and consecutive so the view can render `SECTIONS` as-is.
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
    fn the_pwa_copy_is_the_products_identity() {
        assert_eq!(PWA_SHORT_NAME, PRODUCT_NAME);
        assert!(PWA_NAME.contains("Machinista"));
        assert!(PWA_DESCRIPTION.contains("Machinista"));
        assert!(THEME_COLOR.starts_with('#'));
    }

    #[test]
    fn the_nav_is_the_shared_app_pages() {
        assert_eq!(
            APP_NAV.map(|(label, _, _)| label),
            ["Dashboard", "Manage", "Library", "Probe"]
        );
        assert_eq!(
            APP_NAV.map(|(_, _, href)| href),
            ["/", MANAGE_PATH, "/library", "/probe"]
        );
        assert_eq!(
            APP_NAV.map(|(_, key, _)| key),
            ["dashboard", "manage", "library", "probe"]
        );
    }
}
