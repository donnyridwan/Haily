# syntax=docker/dockerfile:1.7
#
# HAILY image: one static-ish binary that serves the API, the SPA, the mobile
# live-update bundle and the APK. Multi-arch (linux/amd64, linux/arm64): the Rust
# build cross-compiles on the build machine with tonistiigi/xx, so no emulation.
#
#   docker buildx build -f deploy/Dockerfile --platform linux/amd64,linux/arm64 .

ARG RUST_VERSION=1.97
ARG NODE_VERSION=22

FROM --platform=$BUILDPLATFORM tonistiigi/xx:1.6.1 AS xx

# ---- Web app (architecture independent) -------------------------------------
FROM --platform=$BUILDPLATFORM node:${NODE_VERSION}-bookworm-slim AS web
WORKDIR /src/web
COPY web/package.json web/package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci --ignore-scripts --no-audit --no-fund
COPY web/ ./
RUN npm run build

# ---- Server -----------------------------------------------------------------
FROM --platform=$BUILDPLATFORM rust:${RUST_VERSION}-slim-bookworm AS server
COPY --from=xx / /
RUN apt-get update \
    && apt-get install -y --no-install-recommends clang lld \
    && rm -rf /var/lib/apt/lists/*
ARG TARGETPLATFORM
RUN xx-apt-get install -y --no-install-recommends gcc libc6-dev
WORKDIR /src/server
COPY server/ ./
# The SPA is embedded into the binary at compile time (rust-embed reads ../web/build).
COPY --from=web /src/web/build /src/web/build
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/server/target,id=haily-target-${TARGETPLATFORM} \
    xx-cargo build --release --locked \
    && cp "target/$(xx-cargo --print-target-triple)/release/haily" /haily \
    && xx-verify /haily
# Empty data dir owned by the runtime user, so a fresh named volume is writable.
RUN mkdir -p /rootfs/data

# ---- Runtime ----------------------------------------------------------------
FROM gcr.io/distroless/cc-debian12:nonroot
LABEL org.opencontainers.image.title="HAILY" \
      org.opencontainers.image.description="Self-hosted HRIS for small businesses" \
      org.opencontainers.image.source="https://github.com/donnyridwan/haily"
COPY --from=server --chown=65532:65532 /rootfs/data /data
COPY --from=server /haily /usr/local/bin/haily
# Android app for employees (CI puts haily.apk here; empty for local builds).
COPY deploy/apk/ /usr/local/share/haily/
# MALLOC_ARENA_MAX keeps glibc from growing many arenas during selfie bursts.
ENV HAILY_DATA_DIR=/data \
    HAILY_PORT=8080 \
    MALLOC_ARENA_MAX=2
VOLUME /data
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
    CMD ["/usr/local/bin/haily", "healthcheck"]
ENTRYPOINT ["/usr/local/bin/haily"]
CMD ["serve"]
