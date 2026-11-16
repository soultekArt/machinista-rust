mod app;
mod pages;
mod ui;

use app::App;

fn main() {
    #[cfg(not(feature = "server"))]
    dioxus::launch(App);

    #[cfg(feature = "server")]
    dioxus::serve(|| async { Ok(dioxus::server::router(App)) });
}
