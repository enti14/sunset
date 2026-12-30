# sunset-server in a container (docs/server.md, section 3). Build context: the repository root:
#   docker build -f packaging/server/Dockerfile -t sunset-server .
#
# The image holds none of Minecraft's files. Prepare them on the host from your own Minecraft 26.3
# (sunset-prepare --prepare, see packaging/PLAY.txt) and mount the folder it writes, read-only:
#   docker run -d --name sunset -p 25565:25565 --stop-timeout 180 \
#     -v sunset-data:/data \
#     -v /path/to/.local/sunset-client/26.3:/opt/sunset/.local/sunset-client/26.3:ro \
#     -e SUNSET_EULA=true -e SUNSET_WHITELIST=true -e SUNSET_PLAYERS=Alex,Steve -e SUNSET_OP=Alex \
#     sunset-server
#
# SUNSET_EULA=true accepts the Minecraft EULA (https://aka.ms/MinecraftEULA) for this server. The first
# start writes /data/server.toml from SUNSET_* (EULA, WORLD, SEED, PORT, WHITELIST, PLAYERS, OP); later
# starts use the file. Manage it with `docker exec sunset sunset-server status|cmd|backup|logs ...`.
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
# The server build of the game (no sound, no controllers: it needs neither ALSA nor udev) as sunset-engine.
RUN cargo build --release --locked -p sunset-game --no-default-features --bin sunset-client \
    && cargo build --release --locked -p sunset-server --bin sunset-server \
    && mkdir /out && cp target/release/sunset-client /out/sunset-engine && cp target/release/sunset-server /out/

FROM debian:bookworm-slim
RUN useradd --system --home-dir /data --shell /usr/sbin/nologin sunset \
    && mkdir -p /data /opt/sunset/.local/sunset-client \
    && chown sunset:sunset /data
COPY --from=build /out/ /opt/sunset/
ENV PATH=/opt/sunset:$PATH \
    SUNSET_NO_AUDIO=1
WORKDIR /data
VOLUME /data
EXPOSE 25565
USER sunset
# SIGTERM makes sunset-server stop the game cleanly (it saves first): give it --stop-timeout 180.
CMD ["sh", "-c", "test -f server.toml || sunset-server init --yes || exit 1; exec sunset-server run"]
