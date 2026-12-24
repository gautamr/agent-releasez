# The versions the Action installs, and the SHA-256 of each tool archive it downloads (ARZ-14).
# Sourced by install.sh. arz itself is verified by its release's SHA256SUMS and its build
# provenance attestation, so only its version is pinned here; the release pull request sets
# ARZ_PIN to the version it releases (scripts/release/test.sh checks it equals crates/arz).
# git-cliff and oasdiff publish no attestation, so their archives are pinned by digest: the
# digests GitHub records for the release assets (gh api repos/<owner>/<repo>/releases/tags/<tag>).
# The versions must equal mise.toml's and the pins compiled into arz (scripts/action/test.sh).
# shellcheck shell=sh disable=SC2034
ARZ_PIN=0.0.0
GIT_CLIFF_VERSION=2.14.2
GIT_CLIFF_SHA256_X86_64_UNKNOWN_LINUX_MUSL=fa21e2fc70046fcfd0e43e5e4613873ab799aff3d9dc8559c00d31b270e417d0
GIT_CLIFF_SHA256_AARCH64_UNKNOWN_LINUX_MUSL=4be21b21ec9699af4d330b224aeba8a41d41d8f5b351ca2da8a9ea2bdc36380f
GIT_CLIFF_SHA256_AARCH64_APPLE_DARWIN=a0be97e237d440d34c5e508ec21d070b2c85cbb8be48a46a56f9a4e8bd247f05
OASDIFF_VERSION=1.38.0
OASDIFF_SHA256_LINUX_AMD64=613037fd6a1d3362a1b742d6d86c338c0eb5ab3511f4942ce3948e78720ea2da
OASDIFF_SHA256_LINUX_ARM64=a5ebb16d90f729f6b436a92d3054c11ba5633ddfb639dfdfb64b0023cd03680c
OASDIFF_SHA256_DARWIN_ALL=8a85428df3b00e76e7d41c49d222533c9beec813e9cbdc8162f3a6e776604c18
