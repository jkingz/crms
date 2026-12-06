# Build: compile the release binary and bundle its assets (Tailwind CSS, images) next to it.
FROM rust:1-bookworm AS build
# build.rs compiles assets/*.ts with npx tsc; Node stays in this stage only.
COPY --from=node:24-bookworm-slim /usr/local/bin/node /usr/local/bin/node
COPY --from=node:24-bookworm-slim /usr/local/lib/node_modules/npm /usr/local/lib/node_modules/npm
RUN ln -s /usr/local/lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
 && ln -s /usr/local/lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx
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
