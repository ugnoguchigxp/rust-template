FROM rust:1.92-bookworm AS api
WORKDIR /app
COPY . .
RUN cargo build --release --locked -p rust-template-postgresql-api
CMD ["./target/release/rust-template-postgresql-api"]
