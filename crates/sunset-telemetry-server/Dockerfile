# Built from the repository root: docker build -f crates/sunset-telemetry-server/Dockerfile .
FROM rust:1-slim AS build
WORKDIR /src
# The root manifest only for the shared crate's workspace settings (edition, lints).
COPY Cargo.toml Cargo.toml
# Every crate the server's Cargo.lock builds from a path (tests/test_service_images.py checks the list).
COPY crates/sunset-addresses crates/sunset-addresses
COPY crates/sunset-bench crates/sunset-bench
COPY crates/sunset-core crates/sunset-core
COPY crates/sunset-hooks crates/sunset-hooks
COPY crates/sunset-perf-format crates/sunset-perf-format
COPY crates/sunset-platform crates/sunset-platform
COPY crates/sunset-system crates/sunset-system
COPY crates/sunset-telemetry crates/sunset-telemetry
COPY crates/sunset-telemetry-server crates/sunset-telemetry-server
RUN cargo build --release --locked --manifest-path crates/sunset-telemetry-server/Cargo.toml

FROM debian:stable-slim
COPY --from=build /src/crates/sunset-telemetry-server/target/release/sunset-telemetry-server /usr/local/bin/
# Railway's proxy sets X-Real-IP to the client's address; it is the header the server read first before
# SUNSET_TELEMETRY_CLIENT_IP_HEADER existed, so this keeps the same address for the rate limits (README "Hosting").
ENV SUNSET_TELEMETRY_DB=/data/telemetry.sqlite3 SUNSET_TELEMETRY_TRUST_PROXY=1 \
    SUNSET_TELEMETRY_CLIENT_IP_HEADER=x-real-ip
CMD ["sunset-telemetry-server"]
