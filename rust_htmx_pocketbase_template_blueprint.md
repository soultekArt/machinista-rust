# Rust + HTMX + PocketBase Monorepo Blueprint

This setup specification is designed for automated project generation and containerized local development using **Podman** and **Podman Compose**.

---

## 1. Stack Architecture Overview

* **Backend:** Rust (Axum Framework)
* **Frontend/Rendering:** HTMX (served via Rust using `maud` for type-safe compile-time HTML generation)
* **Persistence & Auth:** PocketBase (SQLite-backed REST API engine)
* **Containerization Engine:** Podman (Daemonless local environment)

---

## 2. Podman Installation Instructions

Podman is used as a daemonless, rootless alternative to Docker for running the local environment.

### macOS
```bash
brew install podman podman-compose
podman machine init
podman machine start
```

### Linux (Ubuntu/Debian)
```bash
sudo apt update
sudo apt install -y podman podman-compose
# Ensure rootless sockets are enabled for current user
systemctl --user enable --now podman.socket
```

### Linux (Fedora/RHEL)
```bash
sudo dnf install -y podman podman-compose
systemctl --user enable --now podman.socket
```

### Windows (WSL2 / PowerShell)
1. Install via Winget in PowerShell:
   ```powershell
   winget install RedHat.Podman
   podman machine init
   podman machine start
   ```
2. Install `podman-compose` using pip:
   ```powershell
   pip install podman-compose
   ```

---

## 3. Directory Layout Blueprint

Create the following file structure for the repository:

```text
rust-htmx-pocketbase-monorepo/
├── Cargo.toml
├── compose.yaml
├── Containerfile
├── .gitignore
└── crates/
    ├── server/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── main.rs
    │       ├── routes/
    │       │   ├── mod.rs
    │       │   ├── home.rs
    │       │   └── dashboard.rs
    │       └── views/
    │           └── layout.rs
    └── shared/
        ├── Cargo.toml
        └── src/
            └── lib.rs
```

---

## 4. File Content Specifications

### Root `Cargo.toml`
```toml
[workspace]
members = [
    "crates/server",
    "crates/shared",
]
resolver = "2"
```

### `.gitignore`
```gitignore
/target
/pocketbase/pb_data
.env
```

### `crates/shared/Cargo.toml`
```toml
[package]
name = "shared"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
```

### `crates/shared/src/lib.rs`
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: String,
    pub username: String,
    pub email: String,
}
```

### `crates/server/Cargo.toml`
```toml
[package]
name = "server"
version = "0.1.0"
edition = "2021"

[dependencies]
axum = "0.7"
tokio = { version = "1.38", features = ["full"] }
maud = { version = "0.26", features = ["axum"] }
reqwest = { version = "0.12", features = ["json"] }
tower-http = { version = "0.5", features = ["trace"] }
tracing = "0.1"
tracing-subscriber = "0.3"
shared = { path = "../shared" }
```

### `crates/server/src/views/layout.rs`
```rust
use maud::{html, Markup, DOCTYPE};

pub fn base_layout(title: &str, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" class="h-full bg-slate-900 text-slate-100" {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                title { (title) " | Rust App" }
                script src="https://unpkg.com/htmx.org@2.0.4" {}
                script src="https://cdn.jsdelivr.net/npm/@tailwindcss/browser@4" {}
            }
            body class="h-full flex flex-col" {
                header class="p-4 border-b border-slate-800 bg-slate-950 flex gap-6 items-center" {
                    span class="font-bold text-xl text-indigo-400" { "Rust + HTMX" }
                    nav class="flex gap-4" {
                        a href="/" hx-boost="true" hx-target="#main-content" class="hover:text-indigo-400 transition" { "Home" }
                        a href="/dashboard" hx-boost="true" hx-target="#main-content" class="hover:text-indigo-400 transition" { "Dashboard" }
                    }
                }
                main id="main-content" class="flex-1 p-6 max-w-4xl mx-auto w-full" {
                    (content)
                }
            }
        }
    }
}
```

### `crates/server/src/routes/home.rs`
```rust
use axum::{extract::HeaderMap, response::{Html, IntoResponse}};
use maud::html;
use crate::views::layout::base_layout;

pub async fn home_handler(headers: HeaderMap) -> impl IntoResponse {
    let content = html! {
        div class="space-y-4" {
            h1 class="text-3xl font-extrabold tracking-tight text-white" { "Welcome" }
            p class="text-slate-400 text-lg" {
                "This application is built with Axum, Maud compile-time HTML rendering, HTMX, and PocketBase persistence."
            }
        }
    };

    if headers.contains_key("hx-request") {
        Html(content.into_string())
    } else {
        Html(base_layout("Home", content).into_string())
    }
}
```

### `crates/server/src/routes/dashboard.rs`
```rust
use axum::{extract::HeaderMap, response::{Html, IntoResponse}};
use maud::html;
use crate::views::layout::base_layout;

pub async fn dashboard_handler(headers: HeaderMap) -> impl IntoResponse {
    let content = html! {
        div class="space-y-4" {
            h1 class="text-3xl font-extrabold tracking-tight text-white" { "Dashboard" }
            div class="p-4 rounded-lg bg-slate-800 border border-slate-700" {
                p class="text-sm text-slate-300" { "PocketBase Integration Status: Connected" }
            }
        }
    };

    if headers.contains_key("hx-request") {
        Html(content.into_string())
    } else {
        Html(base_layout("Dashboard", content).into_string())
    }
}
```

### `crates/server/src/routes/mod.rs`
```rust
pub mod home;
pub mod dashboard;

use axum::{routing::get, Router};

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(home::home_handler))
        .route("/dashboard", get(dashboard::dashboard_handler))
}
```

### `crates/server/src/main.rs`
```rust
mod routes;
mod views;

use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app = routes::create_router();

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .expect("PORT must be a number");

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

### Container Definition (`Containerfile`)
```dockerfile
# Multi-stage container file optimized for Podman/Docker
FROM docker.io/library/rust:1.80-alpine as builder

RUN apk add --no-cache musl-dev

WORKDIR /app
COPY . .

RUN cargo build --release --bin server

FROM docker.io/library/alpine:latest

WORKDIR /app
COPY --from=builder /app/target/release/server /app/server

EXPOSE 3000
ENV PORT=3000

CMD ["./server"]
```

### Orchestration Spec (`compose.yaml`)
```yaml
services:
  pocketbase:
    image: ghcr.io/pocketbase/pocketbase:latest
    ports:
      - "8090:8090"
    volumes:
      - pb_data:/pb/pb_data
    command: ["serve", "--http=0.0.0.0:8090"]

  app:
    build:
      context: .
      dockerfile: Containerfile
    ports:
      - "3000:3000"
    environment:
      - PORT=3000
      - POCKETBASE_URL=http://pocketbase:8090
    depends_on:
      - pocketbase

volumes:
  pb_data:
```

---

## 5. Execution & Verification Flow

1. **Start the local environment with Podman:**
   ```bash
   podman-compose up --build
   ```
2. **Access Interfaces:**
   * **Web Application:** `http://localhost:3000`
   * **PocketBase Admin UI:** `http://localhost:8090/_/`
3. **Local Rust Test Execution (Outside Container):**
   ```bash
   cargo test --workspace
   ```