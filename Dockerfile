FROM rust:1.92-bookworm AS api
WORKDIR /app
COPY . .
RUN cargo build --release --locked
CMD ["./target/release/rust-template-api"]
