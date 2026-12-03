FROM node:24-bookworm

RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential ca-certificates curl libssl-dev pkg-config \
    && rm -rf /var/lib/apt/lists/*

RUN install -d -o node -g node /tmp/cargo

ENV CARGO_HOME=/usr/local/cargo \
    RUSTUP_HOME=/usr/local/rustup \
    PATH=/usr/local/cargo/bin:$PATH

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal

WORKDIR /app

USER node

EXPOSE 8000 5173

CMD ["npm", "run", "dev"]
