FROM rust:1.100 AS build
WORKDIR /app
COPY . .
RUN cargo build --release -p axum-app
FROM debian:bookworm-slim
COPY --from=build /app/target/release/axum-app /usr/local/bin/axum-app
EXPOSE 3000
CMD ["axum-app"]
