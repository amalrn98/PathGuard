# PathGuard receiver image (docs/DEPLOYMENT.md). Alpha software, no independent security review yet.
# Base images are pinned by digest; Dependabot (docker ecosystem) proposes updates.
FROM docker.io/library/rust:1.97.1-slim-bookworm@sha256:2775a09d208ff0d7c1f50490c45b62db929e87ba1dcbc3f2132ac71a704bcdd3 AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked --bin pathguard

FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
ARG VERSION=dev
ARG REVISION=unknown
LABEL org.opencontainers.image.title="pathguard" \
      org.opencontainers.image.description="PathGuard receiver: fail-closed authenticated transfer with a pinned key (alpha, unaudited)" \
      org.opencontainers.image.source="https://github.com/amalrn98/PathGuard" \
      org.opencontainers.image.documentation="https://github.com/amalrn98/PathGuard/blob/main/docs/DEPLOYMENT.md" \
      org.opencontainers.image.licenses="Apache-2.0" \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.revision="${REVISION}"
COPY --from=build /src/target/release/pathguard /usr/local/bin/pathguard
COPY LICENSE NOTICE /usr/share/doc/pathguard/
# distroless "nonroot": uid and gid 65532, no shell, no package manager.
USER 65532:65532
EXPOSE 9100
HEALTHCHECK --interval=15s --timeout=5s --start-period=10s --retries=3 \
  CMD ["/usr/local/bin/pathguard", "health", "127.0.0.1:9101"]
ENTRYPOINT ["/usr/local/bin/pathguard"]
CMD ["recv", "--config", "/etc/pathguard/recv.toml"]
