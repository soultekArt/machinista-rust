use crate::routes::render;
use crate::views::layout::base_layout;
use axum::{extract::Request, response::IntoResponse};
use maud::html;

fn content() -> maud::Markup {
    html! {
        div class="space-y-4 py-16" {
            h1 class="text-2xl md:text-3xl font-bold text-brut-text" { "Dashboard" }
            div class="p-6 border-2 border-brut-border bg-brut-surface" {
                p class="text-sm font-mono text-brut-muted" { "PocketBase Integration Status: Connected" }
            }
        }
    }
}

pub async fn dashboard_handler(req: Request) -> impl IntoResponse {
    render(
        &req,
        || base_layout("Dashboard", "/dashboard", content()),
        content,
    )
}
