# Multi-stage container file for the Dioxus fullstack app.
# ARG PREVIEW: "true" builds the review tooling in (preview image only). The prod image
# is built without it, so the inspect routes do not exist in the binary.
FROM docker.io/library/rust:1.99-alpine AS builder

ARG PREVIEW=false

# musl-dev: libc headers for the musl target. No openssl: reqwest uses rustls (see Cargo.toml),
# and the current alpine base no longer carries an openssl-dev package under that name.
# Node runs the Tailwind v4 build; dx builds the wasm client and the server bundle.
RUN apk add --no-cache musl-dev nodejs npm
RUN rustup target add wasm32-unknown-unknown
RUN cargo install dioxus-cli --version 0.7.10 --locked

WORKDIR /app
COPY . .

RUN npm ci && npm run css
RUN dx build --web --release

RUN if [ "$PREVIEW" = "true" ]; then \
      cargo build --release --features "server preview"; \
    else \
      cargo build --release --features server; \
    fi

FROM docker.io/library/alpine:latest

RUN apk add --no-cache ca-certificates

WORKDIR /app
COPY --from=builder /app/target/release/web /app/web
# The Dioxus client bundle: wasm, its loader and index.html, found beside the binary.
COPY --from=builder /app/target/dx/web/release/web/public /app/public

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
