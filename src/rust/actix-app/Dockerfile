FROM rust:1.100 AS build
WORKDIR /app
COPY . .
RUN cargo build --release -p actix-app
FROM debian:bookworm-slim
COPY --from=build /app/target/release/actix-app /usr/local/bin/actix-app
EXPOSE 3000
CMD ["actix-app"]
