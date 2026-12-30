# The Play with friends relay, for anyone to run (docs/play-with-friends.md, "Running your own relay").
# Build context: the repository root (the workspace's manifests and lockfile):
#   docker build -f crates/sunset-relay/Dockerfile -t sunset-relay .
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p sunset-relay \
    && cp target/release/sunset-relay /sunset-relay

FROM debian:bookworm-slim
COPY --from=build /sunset-relay /usr/local/bin/sunset-relay
ENV PORT=7000
EXPOSE 7000
USER nobody
CMD ["sunset-relay"]
