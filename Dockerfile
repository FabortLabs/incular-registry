# syntax=docker/dockerfile:1
# The registry server, without the graphics stack the gallery needs.
# rustup in this image installs the version in rust-toolchain.toml, so the tag
# need not name it.
FROM rust:1-slim AS build
WORKDIR /registry
COPY . .
# The package that icons/sets.toml names.
ADD --checksum=sha256:47472a367bb522e2c187255ec15ec1f81d1b3904b96dd169bf9597c1579a0f2a \
    https://registry.npmjs.org/@iconify/json/-/json-2.2.573.tgz /iconify.tgz
RUN cargo build --release --locked --package incular-registry --package incular-registry-icons \
    && target/release/import-icons /iconify.tgz --out /extras \
    && demo/build.sh /extras

FROM debian:trixie-slim
COPY --from=build /registry/target/release/incular-registry /usr/local/bin/
COPY components /srv/components
COPY --from=build /extras /srv/extras
ENV INCULAR_REGISTRY_COMPONENTS=/srv/components \
    INCULAR_REGISTRY_EXTRAS=/srv/extras \
    INCULAR_REGISTRY_LISTEN=0.0.0.0:8080
USER nobody
EXPOSE 8080
CMD ["incular-registry", "serve"]
