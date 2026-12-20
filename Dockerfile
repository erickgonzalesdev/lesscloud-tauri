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
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /src/target/release/panel /usr/local/bin/panel
COPY --from=web /src/dist ./dist
COPY storage ./storage
ENV PANEL_DIST=/app/dist
ENV APPS_FILE=/app/storage/apps.json
ENV LESSCLOUD_DATA=/app/storage/data
EXPOSE 8080
CMD ["panel"]
