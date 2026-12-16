# Build stage
FROM rust:1-slim-bookworm AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

# Runtime stage
FROM debian:bookworm-slim
RUN useradd --create-home --uid 10001 spx
WORKDIR /app
COPY --from=builder /build/target/release/spx-option-synth /usr/local/bin/spx-option-synth
COPY LICENSE /app/LICENSE
USER spx
VOLUME /data
EXPOSE 8080
ENV SPX_SYNTH_DATA_DIR=/data SPX_SYNTH_BIND=0.0.0.0:8080
ENTRYPOINT ["spx-option-synth"]
