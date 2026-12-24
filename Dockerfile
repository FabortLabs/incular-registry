# The registry server, without the graphics stack the gallery needs.
FROM rust:1.101-slim AS build
WORKDIR /registry
COPY . .
RUN cargo build --release --locked --package incular-registry

FROM debian:trixie-slim
COPY --from=build /registry/target/release/incular-registry /usr/local/bin/
COPY components /srv/components
ENV INCULAR_REGISTRY_COMPONENTS=/srv/components \
    INCULAR_REGISTRY_LISTEN=0.0.0.0:8080
USER nobody
EXPOSE 8080
CMD ["incular-registry", "serve"]
