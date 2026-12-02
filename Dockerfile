# Build: compile the release binary and bundle its assets (Tailwind CSS, images) next to it.
FROM rust:1-bookworm AS build
RUN cargo install topcoat-cli --version 0.12.1 --locked
WORKDIR /app
COPY . .
RUN cargo build --release && topcoat asset bundle --release

# Run: AssetBundle::load() looks for `assets/` beside the executable.
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=build /app/target/release/crms /app/crms
COPY --from=build /app/target/release/assets /app/assets
ENV HOST=0.0.0.0 PORT=10000
EXPOSE 10000
CMD ["/app/crms"]
