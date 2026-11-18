mod app;
mod layout;
mod pages;
mod pwa;
mod subscribe;
mod ui;

#[cfg(feature = "preview")]
mod preview;

#[cfg(feature = "server")]
mod content;

#[cfg(feature = "server")]
mod manage;

#[cfg(feature = "server")]
mod serve;

#[cfg(not(feature = "server"))]
use app::App;

fn main() {
    #[cfg(not(feature = "server"))]
    dioxus::launch(App);

    #[cfg(feature = "server")]
    serve::main();
}
