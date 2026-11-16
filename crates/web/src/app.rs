use dioxus::prelude::*;

use crate::pages::{about::About, home::Home};

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    Home {},
    #[route("/about")]
    About {},
}

#[component]
pub fn App() -> Element {
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        Router::<Route> {}
    }
}
