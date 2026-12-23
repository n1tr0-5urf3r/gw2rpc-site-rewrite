# Build from the root of the repository, because the service shares its list of maps with the site:
#   docker build -f live/Dockerfile -t gw2rpc-live .
FROM rust:1.100-alpine AS build
WORKDIR /src/live
COPY live/Cargo.toml live/Cargo.lock ./
COPY live/src ./src
COPY site/data/live-maps.json /src/site/data/live-maps.json
RUN cargo build --release --locked

# The program is linked statically and needs nothing else, not even a shell.
FROM scratch
LABEL org.opencontainers.image.source=https://github.com/n1tr0-5urf3r/gw2rpc-site-rewrite
COPY --from=build /src/live/target/release/gw2rpc-live /gw2rpc-live
USER 65534:65534
ENV LISTEN=0.0.0.0:8090
EXPOSE 8090
ENTRYPOINT ["/gw2rpc-live"]
