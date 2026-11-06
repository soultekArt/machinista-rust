# Multi-stage container file optimized for Podman/Docker
# ARG PREVIEW: "true" builds the review tooling in (preview image only). The prod image
# is built without it, so the inspect routes do not exist in the binary.
FROM docker.io/library/rust:1.99-alpine as builder

ARG PREVIEW=false

# musl-dev: libc headers for the musl target. No openssl: reqwest uses rustls (see Cargo.toml),
# and the current alpine base no longer carries an openssl-dev package under that name.
RUN apk add --no-cache musl-dev

WORKDIR /app
COPY . .

RUN if [ "$PREVIEW" = "true" ]; then \
      cargo build --release --bin server --features preview; \
    else \
      cargo build --release --bin server; \
    fi

FROM docker.io/library/alpine:latest

RUN apk add --no-cache ca-certificates

WORKDIR /app
COPY --from=builder /app/target/release/server /app/server

# Assets are shared by both images; the HTML prototype and review data are not copied.
# The visual prototype's assets are the app's assets: the Rust views reference the same files.
COPY SPEC/assets /app/SPEC/assets
# The prototype folder exists (empty) so the default SPEC_HTML_DIR resolves even when nothing is
# mounted; projects mount their SPEC/html prototypes here in the preview image.
RUN mkdir -p /app/SPEC/html

EXPOSE 3000
ENV PORT=3000
# Refused unless the binary was built with PREVIEW=true.
ENV APP_MODE=prod

CMD ["./server"]
