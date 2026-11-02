# Multi-stage container file optimized for Podman/Docker
# ARG PREVIEW: "true" builds the review tooling in (preview image only). The prod image
# is built without it, so the inspect routes do not exist in the binary.
FROM docker.io/library/rust:1.99-alpine as builder

ARG PREVIEW=false

# musl-dev: libc headers for the musl target
# pkgconfig + openssl-dev: required by reqwest's default TLS backend
RUN apk add --no-cache musl-dev pkgconfig openssl-dev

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
COPY SPEC/demo/assets /app/SPEC/demo/assets
# The project's own prototype folder exists (empty) so the default SPEC_HTML_DIR resolves even
# when the demo folder is deleted; projects mount their prototypes here.
RUN mkdir -p /app/SPEC/html

EXPOSE 3000
ENV PORT=3000
# Refused unless the binary was built with PREVIEW=true.
ENV APP_MODE=prod

CMD ["./server"]
