FROM rust:1.99.0-slim-bookworm AS build
WORKDIR /src
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates build-essential && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock build.rs ./
COPY src src
COPY database database
RUN cargo build --release --locked --jobs 2

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /src/target/release/laravel-rust-postgres ./
COPY --chmod=755 run-web migrate ./
USER 65532:65532
EXPOSE 8080
CMD ["/app/run-web"]
