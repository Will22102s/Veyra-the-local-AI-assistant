# Veyra — Rust Workspace Design

- **Status:** Phase 0 baseline; workspace layout **Accepted** (ADR-0001), crate contents **Proposed** until Phase 1 spike
- **Date:** 2026-12-24
- **Related:** [ARCHITECTURE.md](ARCHITECTURE.md), [SYSTEM_COMPONENTS.md](SYSTEM_COMPONENTS.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md)

## 1. Goals

- One Cargo workspace, one version, one lockfile, one CI pipeline.
- Crate boundaries that reflect dependency weight, build requirements and responsibility —
  not one crate per feature.
- The engine compiles and tests without any inference runtime, storage, OS probe or network.
- Native/platform code and optional heavy runtimes can be excluded or feature-gated without
  dragging the core.
- Dependency additions are deliberate and license-checked.

## 2. Workspace layout (target for Phase 1)

```
Project_Veyra/
├── Cargo.toml                  # [workspace] + [workspace.dependencies] + shared lints
├── Cargo.lock                  # committed for binaries/host; workspace has binaries
├── rust-toolchain.toml         # pinned stable channel + components (rustfmt, clippy)
├── deny.toml                   # cargo-deny: licenses, advisories, bans, sources
├── crates/
│   ├── veyra-core/
│   ├── veyra-protocol/
│   ├── veyra-engine/
│   ├── veyra-inference/
│   ├── veyra-hardware/
│   ├── veyra-models/
│   ├── veyra-storage/
│   ├── veyra-platform/
│   ├── veyra-host/
│   └── veyra-client/
├── apps/
│   ├── veyra-hostd/
│   └── veyra-cli/
├── docs/                       # canonical documentation / Obsidian vault
├── AGENTS.md
└── opencode.json
```

Phase 2 adds `apps/veyra-desktop/` (Tauri v2). Phase 3 adds `apps/veyra-mobile/` shells and a
`crates/veyra-ffi/` UniFFI binding crate when mobile work starts. Phase 4/5 add optional
crates/apps only when their design is approved.

### 2.1 What is a crate and what is a module

| Boundary | Crate? | Reason |
|---|---|---|
| Domain + ports (`veyra-core`) | Yes | Shared by everything; must stay dependency-light |
| Wire protocol (`veyra-protocol`) | Yes | Shared by host and all clients; independent versioning and golden tests |
| Orchestration (`veyra-engine`) | Yes | Core logic; depends only on ports |
| Inference adapters (`veyra-inference`) | Yes, one crate initially | Adapters share normalization and the runtime manager; no heavy native linkage because llama.cpp is a sidecar binary. A heavy in-process runtime (Candle) would become its own crate. |
| Hardware probes (`veyra-hardware`) | Yes | Large, platform-specific, independently fixture-tested |
| Model intelligence (`veyra-models`) | Yes | HF client, recommendation, benchmark — substantial independent domain |
| Persistence (`veyra-storage`) | Yes | SQL/migrations and encryption; shared by host and CLI admin |
| OS services (`veyra-platform`) | Yes | Single place for `cfg(target_os)` and OS APIs; shared by host/client/apps |
| Host service (`veyra-host`) | Yes (library) | Integration-testable composition root; binary separate |
| Client SDK (`veyra-client`) | Yes | Shared by CLI, desktop, mobile, future Quick Invoke |
| OS-specific probes (win/linux/mac) | No — modules | Feature count does not justify crates |
| Individual tools (time, files, clipboard) | No — implementations in `veyra-host` (OS-touching ones in `veyra-platform`); engine consumes `ToolRegistry`/`ToolExecutor` core ports | Small, uniform, explicit registration; keeps engine I/O-free |
| Assistant profiles, memory, settings | No — domain/storage modules | No independent dependency weight |
| Quick Invoke, Companions | Later, separate crates/apps | Only when built; must not bloat core |
| Every inference runtime | No | Only adapters with real demand; heavy ones may split later |

## 3. Crate dependency graph

```mermaid
flowchart TD
    core[veyra-core]
    proto[veyra-protocol]
    engine[veyra-engine]
    inf[veyra-inference]
    hw[veyra-hardware]
    models[veyra-models]
    store[veyra-storage]
    plat[veyra-platform]
    host[veyra-host]
    client[veyra-client]
    ffi[veyra-ffi (Phase 3)]
    hostd[apps/veyra-hostd]
    cli[apps/veyra-cli]

    proto --> core
    engine --> core
    inf --> core
    hw --> core
    models --> core
    store --> core
    plat --> core
    host --> core
    host --> proto
    host --> engine
    host --> inf
    host --> hw
    host --> models
    host --> store
    host --> plat
    client --> proto
    client --> plat
    ffi --> client
    hostd --> host
    hostd --> plat
    cli --> client
    cli -.->|"feature `host-admin` (host run/status)"| host
```

`veyra-models` depends only on `veyra-core` (types/ports), not on `veyra-hardware` or
`veyra-inference`: hardware budgets and runtime capabilities are passed in as core types,
so the estimator/recommender are pure and testable without infrastructure. `veyra-ffi`
depends only on `veyra-client` + protocol/core DTOs (never host/storage/inference).

Rules:

- `veyra-core` has no Veyra dependencies.
- `veyra-engine` has exactly one Veyra dependency: `veyra-core`.
- `veyra-protocol` must not depend on `veyra-engine`, `veyra-storage`, `veyra-inference`,
  `veyra-host` or `veyra-client`.
- `veyra-client` must not depend on `veyra-host`, `veyra-storage` or `veyra-inference`.
- `veyra-host` is the only crate allowed to depend on all capability crates.
- No cycles. CI runs `cargo tree`/`cargo deny` checks; an architecture test can assert the
  engine's dependency set.

## 4. Workspace manifest sketch

```toml
[workspace]
resolver = "3"
members = ["crates/*", "apps/veyra-hostd", "apps/veyra-cli"]

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.95"        # provisional floor (sysinfo 0.40.5 MSRV; pin in M0)
license = "Apache-2.0"       # pending owner approval (D-01 / ADR-0013)
repository = "…"

[workspace.dependencies]
# Shared exact versions; crates inherit with `workspace = true`.
tokio = { version = "…", features = ["rt-multi-thread", "macros", "sync", "time", "signal", "net"] }
serde = { version = "…", features = ["derive"] }
serde_json = "…"
thiserror = "…"
tracing = "…"
uuid = { version = "…", features = ["v7", "serde"] }
# etc. — pinned during Phase 1

[workspace.lints.rust]
unsafe_code = "deny"            # audited platform FFI modules may `allow` locally with safety comment + ADR if non-trivial
missing_docs = "warn"

[workspace.lints.clippy]
all = "warn"
pedantic = "warn"
unwrap_used = "warn"
expect_used = "warn"
panic = "warn"
```

Workspace-level choices to confirm in Phase 1:

- **Edition / MSRV:** Rust edition 2024; MSRV **≥ 1.95** (sysinfo 0.40.5 MSRV; Tauri
  global-shortcut plugin requires ≥ 1.94), pinned in `rust-toolchain.toml`. The Phase 0
  environment has Rust 1.100.1. Document per-OS toolchain prerequisites (MSVC Build Tools,
  Xcode CLT, C compiler/pkg-config for bundled SQLite, NASM/CMake if `aws-lc-rs` is chosen).
- **Unsafe policy:** `unsafe_code = "deny"` workspace-wide; only audited platform FFI
  modules may `allow` locally with a safety comment and an ADR if non-trivial (`forbid`
  cannot be overridden locally).
- **Lints:** `clippy::all` and `pedantic` at warn, `unwrap_used`/`expect_used` warn (tests may
  allow), CI treats warnings as errors.

## 5. Feature flags

Feature flags are used for optional capability and build isolation, not for product tiers
(no paid features behind Cargo features).

| Crate | Feature | Default | Effect |
|---|---|---|---|
| `veyra-inference` | `llamacpp` | on | Managed `llama-server` adapter (no C++ linkage; process supervision + HTTP) |
| `veyra-inference` | `openai-compat` | on | External local OpenAI-compatible endpoints |
| `veyra-inference` | `mock` | dev/test | Deterministic mock runtime |
| `veyra-models` | `huggingface` | on | HF Hub client |
| `veyra-storage` | `sqlcipher` | off until D-07 | Encrypted database build (pulls OpenSSL/SQLCipher) |
| `veyra-platform` | `keychain` | on | OS secure storage integration |

Rules: features are additive and never change wire formats; mutually exclusive backends use
runtime configuration, not compile-time exclusivity; CI builds default and
`--no-default-features` for core crates.

## 6. Async and concurrency conventions

- Tokio is used in binaries and `veyra-host`/`veyra-client`; library crates expose async
  functions without spawning runtimes.
- Use `tokio_util::sync::CancellationToken` for cancellation; never rely on dropping futures
  alone to stop upstream work.
- Bounded channels (`mpsc::channel(n)`) for streams; unbounded channels are forbidden in
  request paths.
- SQLite operations run through a dedicated connection/blocking worker (e.g. `tokio-rusqlite`
  or a single writer task with a bounded command channel). No `Mutex<Connection>` held across
  `.await`.
- CPU-bound or blocking work: `spawn_blocking` with documented limits.
- No detached tasks without an owner/join handle; background tasks are supervised and
  cancelled on shutdown.
- Timeouts on every network call and child-process wait; retries only where idempotent, with
  exponential backoff + jitter.

## 7. Error handling conventions

- Libraries: `thiserror` enums; implement `std::error::Error`; map to `VeyraError` and wire
  codes at boundaries.
- Binaries: `anyhow` for startup/context only; never expose raw `anyhow` messages over the
  wire.
- Never log or serialize secrets, full prompts or message content in error strings.
- `unsafe`/panic policy: no panics on untrusted input; indexing/slicing validated; integer
  overflow checked in parsers; `unwrap` only where statically infallible and documented.
- Every error variant maps to a stable protocol error code with `retryable: bool`.

## 8. Configuration

- `figment` (or equivalent typed config crate) merging defaults ← TOML file ← environment
  (`VEYRA_*`) ← CLI flags, deserialized into typed structs with validation.
- Config is versioned (`config_version = 1`); unknown keys warn, missing required values fail
  with actionable messages.
- Secrets come only from `SecretStore` (never TOML/env in production; env override allowed
  only for development with a warning).
- Defaults are safe: loopback bind, LAN off, no telemetry, no auto-download.

## 9. Logging and diagnostics

- `tracing` + `tracing-subscriber` with `EnvFilter`; JSON or pretty output; file appender with
  rotation; span fields for `request_id`, `session_id`, `conversation_id`, `turn_id`,
  `model_identity_id`.
- Redaction newtype (`Redacted<String>`) whose `Debug`/`Display` prints `[redacted]`; used for
  tokens, prompts, message bodies, tool args/outputs.
- Diagnostics command collects versions, config (redacted), hardware profile, runtime health,
  log tail, schema version; writes a local archive; never uploads.

## 10. Dependency management policy

- Prefer the standard library, then well-maintained crates with permissive licenses.
- Every new dependency needs: purpose, why not std/an existing dependency, license, last
  release/commit date, maintenance signals (checked at review time), transitive footprint.
- `cargo-deny` enforces: license allowlist (see [LICENSING_RESEARCH.md](LICENSING_RESEARCH.md)),
  security advisories (`cargo-audit`/`cargo-deny advisories`), banned crates (e.g. multiple
  TLS stacks, unmaintained crates), source allowlist (crates.io only unless approved).
- `cargo-machete` (or `cargo-udeps`) checks unused dependencies in CI.
- `Cargo.lock` is committed; dependency updates are separate, reviewable PRs with changelog
  and license diff.
- Prefer one TLS stack (`rustls`), one HTTP stack, one async runtime, one serialization stack.
- Avoid crates that pull C/C++ build systems into the core; keep such dependencies in
  feature-gated crates or external sidecars.

Candidate dependency shortlist (versions pinned in Phase 1, not commitments yet):

| Area | Candidates | Notes |
|---|---|---|
| Async | `tokio`, `tokio-util`, `futures` | Runtime, cancellation, utilities |
| Serialization | `serde`, `serde_json`, `toml` | DTOs, config |
| HTTP server/client | `axum`, `hyper`, `reqwest` (rustls) or `ureq` for blocking CLI | One stack per side |
| TLS/crypto | `rustls`, `ring`/`aws-lc-rs`, `ed25519-dalek`, `x25519-dalek`, `chacha20poly1305`, `argon2`, `spake2`, `sha2` | Pairing, AEAD, hashing |
| Storage | `rusqlite` (bundled), migration crate, optional `bundled-sqlcipher` | See STORAGE_DESIGN |
| Observability | `tracing`, `tracing-subscriber`, `tracing-appender` | Logs/spans |
| CLI | `clap` (derive) | Subcommands |
| IDs/time | `uuid` (v7), `time`/`jiff` | Stable IDs, timestamps |
| Config | `figment` | Layered config |
| Discovery | `mdns-sd` | mDNS advertise/browse |
| Hardware | `sysinfo`, `wgpu`, `nvml-wrapper`, `raw-cpuid` | Cross-platform probes |
| Runtime client | `reqwest` + `eventsource-stream` (or custom SSE parser) | llama-server/OAI-compat |
| Testing | `tokio::test`, `insta`, `proptest`, `wiremock`/local server, `tempfile` | Deterministic tests |
| Errors | `thiserror`, `anyhow` (binaries) | Typed errors |

## 11. Testing layout

- Unit tests beside code (`#[cfg(test)]`) for pure logic.
- Integration tests in `tests/` per crate; contract suites as reusable test crates/modules.
- `veyra-core::testing` (or `veyra-testkit`, introduced only if shared fixtures warrant a
  crate) provides deterministic clock/IDs, fake stores, fake permission gate, mock runtime.
- No default test needs network, GPU or a real model; `#[ignore]`/env-gated tests cover
  llama.cpp binary integration and GPU smoke tests.
- Full strategy: [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md) §3.

## 12. Build and CI outline

- Default commands (do **not** use `--all-features` in the default matrix because
  `sqlcipher` pulls OpenSSL/SQLCipher before D-07): `cargo fmt --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
  `cargo test --workspace --no-default-features`, `cargo deny check`, `cargo doc --no-deps`.
- Dedicated optional `sqlcipher` job runs `--all-features` with its toolchain prerequisites.
- CI matrix pins explicit images matching the platform baseline: e.g. `ubuntu-22.04` (glibc
  baseline), `windows-2022`/Windows 11-compatible runner, `macos-14` arm64 (Apple Silicon
  primary), Rust stable + MSRV. Record the mapping in M0/ROADMAP.
- Supply chain: GitHub Actions pinned by full commit SHA, dependency review, SBOM generation
  at release; caching via `Swatinem/rust-cache`.
- Release builds use LTO + `codegen-units = 1` for host/CLI; debug builds keep symbols.
- Mobile target checks (`cargo check --target aarch64-linux-android`, `aarch64-apple-ios`)
  are compile-only checks and not runtime evidence; Phase 3 adds NDK/Xcode/UniFFI setup.

## 13. Decisions and open items

- **ADR-0001 (Accepted):** modular monolith workspace with the crate boundaries above.
- **Open:** MSRV/edition finalization (provisional ≥1.95), `figment` vs hand-rolled config,
  SQLCipher feature, `veyra-ffi` layout and mobile platform boundary (D-24), whether desktop
  embeds host or connects to `veyra-hostd` (D-12).
