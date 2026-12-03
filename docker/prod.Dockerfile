FROM node:24-bookworm AS frontend
WORKDIR /app
COPY package*.json ./
RUN npm ci
COPY . .
RUN npm run build

FROM rust:1.100-bookworm AS backend
WORKDIR /app
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/usr/local/cargo/build \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked && cp target/release/lrust /usr/local/bin/lrust

FROM debian:bookworm-slim
RUN apt-get update     && apt-get install -y --no-install-recommends ca-certificates libssl3 curl     && rm -rf /var/lib/apt/lists/*     && useradd --uid 1000 --create-home app
WORKDIR /app
COPY --from=backend /usr/local/bin/lrust /usr/local/bin/lrust
COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views
RUN mkdir -p storage && chown -R app:app storage
USER app
EXPOSE 8000
CMD ["lrust", "serve"]
