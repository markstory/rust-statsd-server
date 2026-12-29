# Image builder for statsd-server application
#
# Run `podman build .`
#
# `podman build --tag taskturbine-example -f Dockerfile .
#
# Build image.
FROM rust:1 AS build

WORKDIR /app

COPY Cargo.toml Cargo.toml
COPY Cargo.lock Cargo.lock
COPY src src

RUN cd /app && cargo build --all-features --release

# Runtime image
FROM debian:trixie-slim

WORKDIR /app

RUN groupadd statsd-server --gid 1000 && useradd --gid statsd-server --uid 1000 statsd-server

COPY --from=build /app/target/release/statsd-server /app/statsd

# For the inbound metrics
EXPOSE 8125

# For admin console
EXPOSE 8126
