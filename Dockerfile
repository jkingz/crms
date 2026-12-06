# Build: compile the release binary and bundle its assets (Tailwind CSS, images) next to it.
# Base images are pinned by digest; bump them deliberately (docker buildx imagetools inspect <tag>).
FROM rust:1-bookworm@sha256:e8e9a26557403bec5a37ba8b0c3f57ec0992f984ade7dee820071ab418a86b85 AS build
# build.rs compiles assets/*.ts with npx tsc; Node stays in this stage only.
COPY --from=node:24-bookworm-slim@sha256:f3690d9da7fcdea20facb2f14f08cbd0f6e442164d8b4bae44f11e850597b48f /usr/local/bin/node /usr/local/bin/node
COPY --from=node:24-bookworm-slim@sha256:f3690d9da7fcdea20facb2f14f08cbd0f6e442164d8b4bae44f11e850597b48f /usr/local/lib/node_modules/npm /usr/local/lib/node_modules/npm
RUN ln -s /usr/local/lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
 && ln -s /usr/local/lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx
RUN cargo install topcoat-cli --version 0.12.1 --locked
WORKDIR /app
COPY . .
RUN cargo build --release && topcoat asset bundle --release

# Run: AssetBundle::load() looks for `assets/` beside the executable. Runs as a non-root user
# that owns nothing, so a compromised process can't change the binary or its assets.
FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e
RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin crms
WORKDIR /app
COPY --from=build /app/target/release/crms /app/crms
COPY --from=build /app/target/release/assets /app/assets
USER crms
ENV HOST=0.0.0.0 PORT=10000
EXPOSE 10000
CMD ["/app/crms"]
