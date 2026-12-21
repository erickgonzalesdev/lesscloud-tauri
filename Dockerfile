FROM node:22.24.0-bookworm AS web
WORKDIR /src
COPY package.json package-lock.json ./
RUN npm ci
COPY index.html vite.config.ts svelte.config.js tsconfig.json components.json ./
COPY public ./public
COPY src ./src
RUN npm run build

FROM rust:1.100.1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates ./crates
COPY src-tauri ./src-tauri
RUN cargo build --release -p panel

FROM debian:bookworm-slim
ARG HUGO_VERSION=0.148.2
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && curl -fsSL "https://github.com/gohugoio/hugo/releases/download/v${HUGO_VERSION}/hugo_extended_${HUGO_VERSION}_linux-amd64.tar.gz" \
        | tar -xz -C /usr/local/bin hugo \
    && chmod +x /usr/local/bin/hugo \
    && hugo version \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /src/target/release/panel /usr/local/bin/panel
COPY --from=web /src/dist ./dist
COPY storage ./storage
COPY templates ./templates
ENV PANEL_DIST=/app/dist
ENV APPS_FILE=/app/storage/apps.json
ENV LESSCLOUD_DATA=/app/storage/data
ENV HUGO_TEMPLATE_ROOT=/app/templates/hugo-master
EXPOSE 8080
CMD ["panel"]
