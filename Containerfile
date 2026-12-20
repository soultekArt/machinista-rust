# Multi-stage container file for the Dioxus fullstack app.
# ARG PREVIEW: "true" builds the review tooling in (preview image only). The prod image
# is built without it, so the inspect routes do not exist in the binary.
FROM docker.io/library/rust:1.99-alpine AS builder

# musl-dev: libc headers for the musl target. The app itself uses rustls (see Cargo.toml), but
# `cargo install dioxus-cli` builds its git2/libgit2 dependency against OpenSSL, so the builder
# needs openssl-dev + pkgconf to compile and openssl-libs-static to link the musl target's
# static binary.
# Node runs the Tailwind v4 build; dx builds the wasm client and the server bundle.
RUN apk add --no-cache musl-dev nodejs npm pkgconf openssl-dev openssl-libs-static \
    alsa-lib-dev libusb-dev
RUN rustup target add wasm32-unknown-unknown
RUN cargo install dioxus-cli --version 0.7.10 --locked
# dx downloads the glibc build of wasm-bindgen, whose ELF interpreter musl lacks; gcompat
# provides it, otherwise bundling fails with a bare "No such file or directory".
RUN apk add --no-cache gcompat

WORKDIR /app
COPY . .

RUN --mount=type=cache,target=/root/.npm npm ci && npm run css
# From the workspace root, dx needs the binary package named. Cargo's registry and target are
# persistent cache mounts so local rebuilds only recompile changed crates; the artifacts are copied
# to /app/dist because cache mounts never enter an image layer.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    dx build --web --release --package web \
    && mkdir -p /app/dist \
    && cp -a /app/target/dx/web/release/web/public /app/dist/public

# Declared here so the preview/prod ARG difference does not invalidate the shared dependency layers
# above. The image ships only the review app; native workspace crates are not built into it.
ARG PREVIEW=false
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    sh -c 'if [ "$PREVIEW" = "true" ]; then cargo build --release --package web --features "server preview"; else cargo build --release --package web --features server; fi \
      && mkdir -p /app/dist && cp /app/target/release/web /app/dist/web'

FROM docker.io/library/alpine:latest

RUN apk add --no-cache ca-certificates

WORKDIR /app
COPY --from=builder /app/dist/web /app/web
# The Dioxus client bundle: wasm, its loader and index.html, found beside the binary.
COPY --from=builder /app/dist/public /app/public

# Assets are shared by both images; the HTML prototype and review data are not copied.
# The visual prototype's assets are the app's assets: the views reference the same files.
COPY SPEC/assets /app/SPEC/assets
# The prototype folder exists (empty) so the default SPEC_HTML_DIR resolves even when nothing is
# mounted; projects mount their SPEC/html prototypes here in the preview image.
RUN mkdir -p /app/SPEC/html

EXPOSE 3000
ENV PORT=3000
# Refused unless the binary was built with PREVIEW=true.
ENV APP_MODE=prod

CMD ["./web"]
