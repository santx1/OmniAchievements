# ==============================================================================
# OmniAchievements v1.0.0 — 100% Rust Multi-Arch Docker Build (amd64 & arm64)
# Zero Node.js in build or runtime!
# ==============================================================================

# Stage 1: Build Leptos WASM Web Frontend (runs natively on BUILDPLATFORM)
FROM --platform=$BUILDPLATFORM rust:1-bookworm AS web-builder
WORKDIR /app
RUN rustup target add wasm32-unknown-unknown && \
    ARCH=$(uname -m) && \
    if [ "$ARCH" = "aarch64" ]; then TRUNK_TARGET="aarch64-unknown-linux-gnu"; else TRUNK_TARGET="x86_64-unknown-linux-gnu"; fi && \
    curl -fsSL "https://github.com/trunk-rs/trunk/releases/download/v0.22.3/trunk-${TRUNK_TARGET}.tar.gz" | tar -xz -C /usr/local/bin
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cd crates/web && trunk build --release

# Stage 2: Build static x86_64-unknown-linux-musl Decky Backend Binary for SteamOS Handhelds
FROM --platform=$BUILDPLATFORM rust:1-bookworm AS decky-builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends musl-tools gcc-x86-64-linux-gnu && rm -rf /var/lib/apt/lists/* && \
    rustup target add x86_64-unknown-linux-musl
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
ENV CC_x86_64_unknown_linux_musl=musl-gcc
RUN if [ "$(uname -m)" = "x86_64" ]; then \
      cargo build --release -p omni-decky-backend --target x86_64-unknown-linux-musl && \
      cp target/x86_64-unknown-linux-musl/release/omni-decky-backend /omni-decky-backend; \
    else \
      cargo build --release -p omni-decky-backend && \
      cp target/release/omni-decky-backend /omni-decky-backend; \
    fi

# Stage 3: Build Axum + SQLx Backend Server for Target Architecture (amd64 / arm64)
FROM rust:1-bookworm AS server-builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release -p omni-server

# Stage 4: Ultra-Slim Production Runtime (~40MB)
FROM debian:bookworm-slim AS runner
WORKDIR /app

ENV RUST_ENV=production
ENV PORT=3001
ENV DATA_DIR=/app/data
ENV WEB_DIST_DIR=/app/web-dist

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates curl && \
    rm -rf /var/lib/apt/lists/*

COPY --from=server-builder /app/target/release/omni-server /usr/local/bin/omni-server
COPY --from=web-builder /app/crates/web/dist ./web-dist
COPY decky-plugin ./decky-plugin
COPY --from=decky-builder /omni-decky-backend ./decky-plugin/bin/omni-decky-backend
RUN chmod +x ./decky-plugin/bin/omni-decky-backend

RUN mkdir -p /app/data && chmod 777 /app/data
VOLUME ["/app/data"]

EXPOSE 3001

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD curl -f http://localhost:3001/api/health || exit 1

CMD ["omni-server"]
