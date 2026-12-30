# Veyra — Rust Workspace Design

- **Status:** Phase 1 Wave 1A in progress — M0 complete; WP-R1 (M2-01), WP-R2 (M1-04/M1-05), M1-06 (with conditions; WP-R8 platform hardening), WP-R7 (M2 contract/integration hardening) and WP-R8 (M1-06 platform secret-storage closure with native-evidence conditions) implemented; workspace layout **Accepted** (ADR-0001); other crates remain M0 skeletons/gated
- **Date:** 2026-12-28 (WP-R8 feature/dependency/testing/CI-proposal update)
- **Related:** [ARCHITECTURE.md](ARCHITECTURE.md), [SYSTEM_COMPONENTS.md](SYSTEM_COMPONENTS.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md), [reviews/PHASE_1_M0_COMPLETION_REPORT.md](reviews/PHASE_1_M0_COMPLETION_REPORT.md)

## 1. Goals

- One Cargo workspace, one version, one lockfile, one CI pipeline.
- Crate boundaries that reflect dependency weight, build requirements and responsibility —
  not one crate per feature.
- The engine compiles and tests without any inference runtime, storage, OS probe or network.
- Native/platform code and optional heavy runtimes can be excluded or feature-gated without
  dragging the core.
- Dependency additions are deliberate and license-checked.

## 2. Workspace layout (Phase 1; M0 skeleton created)

```
Project_Veyra/
├── Cargo.toml                  # [workspace] + [workspace.package] + [workspace.dependencies] + shared lints
├── Cargo.lock                  # committed; CI uses --locked
├── rust-toolchain.toml         # pinned MSRV toolchain 1.95.0 + rustfmt, clippy
├── deny.toml                   # cargo-deny: licenses, advisories, bans, sources
├── clippy.toml                 # test-only unwrap/expect/panic allowances
├── LICENSE                     # Apache-2.0 (ADR-0013)
├── NOTICE                      # project notice + third-party notice policy
├── .gitattributes              # stable LF line endings
├── .github/workflows/
│   ├── ci.yml                  # quality matrix, cargo-deny, dependency review, optional SQLCipher
│   └── release.yml             # CycloneDX SBOM generation at release (tag v* / manual)
├── crates/
│   ├── veyra-core/             # error taxonomy skeleton + test fakes + architecture guard tests (M0)
│   ├── veyra-protocol/         # skeleton (M1-03)
│   ├── veyra-engine/           # skeleton (M5); WP-R7 core-only scripted-runtime port tests
│   ├── veyra-inference/        # M2-01 RuntimeManager/contract suite; mock feature; real adapters gated (M4)
│   ├── veyra-hardware/         # skeleton (M3, Wave 1B)
│   ├── veyra-models/           # skeleton (M1/M3, Wave 1B)
│   ├── veyra-storage/          # provisional unfrozen SQLite schema v1, repos, export, encrypted archive (M1-04/M1-05, WP-R2); no at-rest encryption/StorageCipher (D-07)
│   ├── veyra-platform/         # logging init scaffold (M0); OS services in M1-06/M3
│   ├── veyra-host/             # skeleton (M6); WP-R7 typed capability helper + integration tests
│   └── veyra-client/           # skeleton (M6)
├── apps/
│   ├── veyra-hostd/            # skeleton binary; exits with honest not-implemented message
│   └── veyra-cli/              # skeleton binary (`veyra`); exits with honest not-implemented message
├── docs/                       # canonical documentation / Obsidian vault
├── AGENTS.md
└── opencode.json
```

M0 created skeleton members. Wave 1A implemented domain types/ports (`veyra-core`), v1
protocol contracts (`veyra-protocol`), non-gated platform foundations (`veyra-platform`),
M2-01 inference (`veyra-inference`) and the provisional storage baseline (`veyra-storage`);
runtime adapters (M4), engine (M5), host/client/CLI (M6), hardware/models (M3, Wave 1B) and
the storage encryption boundary (D-07/M7) remain skeletons or gated and must not be assumed
to exist yet.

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

## 4. Workspace manifest and toolchain decisions (resolved in M0)

**P1-DEC-04 resolved 2026-12-24 (M0-06):** edition **2024**, MSRV **1.95** (`rust-version`),
`rust-toolchain.toml` pinned to **1.95.0** with `rustfmt` and `clippy`; CI tests both the MSRV
`1.95.0` and the current stable toolchain `1.100.1`. The MSRV floor is driven by
`sysinfo` 0.40.5 (MSRV 1.95) and all shortlisted crates verified on 2026-12-24 have MSRV
≤ 1.95; re-validate when dependencies are introduced. Cargo is at `~/.cargo/bin`; local
commands need `export PATH="$HOME/.cargo/bin:$PATH"` (documented in `AGENTS.md`).

```toml
[workspace]
resolver = "3"
members = ["crates/*", "apps/veyra-hostd", "apps/veyra-cli"]

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.95"
license = "Apache-2.0"        # owner-approved D-01 / ADR-0013
repository = "https://github.com/Will22102s/Veyra-the-local-AI-assistant"
publish = false

[workspace.dependencies]
# M0 external dependencies only; path and further external deps are added when consumed.
thiserror = "2.0.24"
tracing = "0.1.45"
tracing-subscriber = { version = "0.3.24", features = ["env-filter"] }

[workspace.lints.rust]
unsafe_code = "deny"          # audited FFI modules may `allow` locally with safety comment + ADR if non-trivial
missing_docs = "warn"

[workspace.lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
unwrap_used = "warn"
expect_used = "warn"
panic = "warn"
```

M0 decisions and conventions:

- **Unsafe policy:** `unsafe_code = "deny"` workspace-wide; only audited platform FFI
  modules may `allow` locally with a safety comment and an ADR if non-trivial (`forbid`
  cannot be overridden locally). No `unsafe` exists in M0.
- **Lints:** `clippy::all` and `pedantic` at warn, `unwrap_used`/`expect_used`/`panic` warn;
  every member declares `[lints] workspace = true`. CI treats warnings as errors
  (`-D warnings`). `clippy.toml` allows unwrap/expect/panic in tests only; production code
  keeps the warnings.
- **Profiles:** `dev` keeps debug symbols; `release` uses thin LTO and `codegen-units = 1`
  (no `panic = "abort"`).
- **Dependencies at M0:** only `thiserror` (core error taxonomy), `tracing` and
  `tracing-subscriber` (platform logging scaffold). Workspace/member path dependencies are
  added when a member first consumes them; Cargo 1.100 warns on unused dependencies and
  workspace entries. `cargo-machete` is deferred to M1 when real dependency edges exist.
  `Cargo.lock` is committed and CI uses `--locked`.
- **Architecture enforcement:** `crates/veyra-core/tests/architecture.rs` enforces the
  dependency rules in §3 (including conditional Phase 3 `veyra-ffi` boundary) and exact
  ADR-0001 member set, with synthetic violation tests proving failures. Skeleton crates do
  not declare unused design edges yet; the guard permits the target graph when edges are
  added with consuming code.
- **Features:** the table in §5 is the target contract; only `veyra-core`'s non-default
  `test-util` feature is declared at M0. Product features are introduced with consuming
  code; `sqlcipher` only after S-3/D-07.

## 5. Feature flags

Feature flags are used for optional capability and build isolation, not for product tiers
(no paid features behind Cargo features).

| Crate | Feature | Default | Effect |
|---|---|---|---|
| `veyra-core` | `test-util` | off | Deterministic test clock/ID fakes (`veyra_core::testing`); unit tests get them automatically; non-test crates must opt in for tests only |
| `veyra-inference` | `llamacpp` | on | Managed `llama-server` adapter (no C++ linkage; process supervision + HTTP) |
| `veyra-inference` | `openai-compat` | on | External local OpenAI-compatible endpoints |
| `veyra-inference` | `mock` | on (testing-only) | Deterministic mock runtime and mock-dependent contract-suite hooks; default-on for workspace tests, `--no-default-features` builds a mock-free library; never a production runtime |
| `veyra-models` | `huggingface` | on | HF Hub client |
| `veyra-storage` | `sqlcipher` | off until D-07 | Encrypted database build (pulls OpenSSL/SQLCipher) |
| `veyra-platform` | `keychain` | on | OS secure storage integration (Windows Credential Manager/macOS Keychain/Linux Secret Service via keyring-rs components; M1-06 implemented; `--no-default-features` disables OS store and leaves explicit fallback/fail-closed behavior) |
| `veyra-platform` | `windows-file-fallback` | off | WP-R8 Windows-only feature-gated owner-only DACL/reparse/path/safe-file fallback implementation; default Windows build remains fail-closed `Unsupported` pending native Windows 11 runtime verification; not enabled by workspace/default features |

Rules: features are additive and never change wire formats; mutually exclusive backends use
runtime configuration, not compile-time exclusivity; CI builds default and
`--no-default-features` for core crates.

**Status (updated 2026-12-28 after WP-R8):** `veyra-core`'s non-default `test-util`
feature (now including `ScriptedInferenceRuntime` for core-only engine tests),
`veyra-inference`'s default-on testing-only `mock` feature (WP-R7), `veyra-platform`'s
default-on `keychain` feature (M1-06) and non-default Windows-only
`windows-file-fallback` feature (WP-R8) are implemented; `keychain` enables opt-in
`keyring-core` plus target-specific native store crates; `windows-file-fallback` gates the
Windows fallback implementation and its optional Windows-target crypto/`windows-sys`
dependencies (the default Windows build does not compile them as direct deps). `cargo test --workspace
--no-default-features` runs across all members, but feature unification still enables
features requested by test dev-dependencies or workspace composition: `veyra-host`'s
default `veyra-platform` dependency enables `keychain` in the workspace-wide build,
`veyra-host`'s test-only `veyra-inference` dev-dependency explicitly requests `mock` for
integration tests, and `veyra-engine`/`veyra-host` test dev-dependencies enable
`veyra-core/test-util` in workspace test builds. The **platform-only** `cargo test -p veyra-platform --no-default-features`
build verifies the keyring-free path (63 passed, 0 ignored at WP-R8), and
`cargo test -p veyra-inference --no-default-features` verifies the mock-free inference
library/test build (only mock-independent metadata tests run; 3 passed at WP-R7), and `RUSTDOCFLAGS="-D warnings" cargo doc -p veyra-inference --no-default-features --no-deps --locked` passes at WP-R7. Remaining
features in the table enter with their consuming milestone. `sqlcipher` remains gated by
S-3/D-07 (ADR-0011; ADR-0019). Future production dependencies on `veyra-inference` should
use `default-features = false` (or `mock` should become non-default) before M4/M6
composition so the testing-only mock cannot enter a production binary by default.

## 6. Async and concurrency conventions

- Tokio is used in binaries and `veyra-host`/`veyra-client`; library crates expose async
  functions without spawning runtimes.
- Use `tokio_util::sync::CancellationToken` for cancellation; never rely on dropping futures
  alone to stop upstream work.
- Bounded channels (`mpsc::channel(n)`) for streams; unbounded channels are forbidden in
  request paths.
- SQLite operations run through a dedicated connection/blocking worker (e.g. `tokio-rusqlite`
  or a single writer task with a bounded command channel). No `Mutex<Connection>` held across
  `.await`. **Wave 1A baseline (WP-R2):** `veyra-storage` currently uses one
  `std::sync::Mutex`-guarded connection with synchronous SQL helpers (guard never held across
  `.await`); the host (M6) owns the blocking worker / `spawn_blocking` wrapper and any read
  pool.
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

**M0 enforcement (implemented):**

- `deny.toml` (verified with cargo-deny 0.22.3; CI action pins cargo-deny 0.22.2) allows
  `Apache-2.0`, `MIT`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `Unicode-3.0`,
  `CC0-1.0`; denies unknown/denied licenses by allowlist; `MPL-2.0` requires a reviewed
  per-crate exception; GPL/AGPL/LGPL are not allowlisted. `wildcards = "deny"`,
  `multiple-versions = "warn"`, `sources.unknown-registry = "deny"`,
  `sources.unknown-git = "deny"`, crates.io only.
- **TLS provider allowlist verification (M0-06, crates.io metadata 2026-12-24):**
  `rustls` 0.23.x is `Apache-2.0 OR ISC OR MIT`; `ring` 0.17.x is `Apache-2.0 AND ISC`;
  `aws-lc-rs` 1.20.x is `ISC AND (Apache-2.0 OR ISC)`. All are satisfied by the allowlist.
  No TLS crate is a dependency in M0; re-run `cargo deny check licenses` when a provider is
  added (S-2/M6). SQLCipher's OpenSSL (Apache-2.0) stays behind the optional job after D-07.
- **M0 actual dependencies:** `thiserror` 2.0.24 (MIT OR Apache-2.0),
  `tracing` 0.1.45 (MIT), `tracing-subscriber` 0.3.24 (MIT) and their transitive crates,
  all passing `cargo deny check`. No unused dependencies remain.

**Wave 1A dependency additions (implemented with M1/M2 and WP-R2 storage; workspace-pinned in root `Cargo.toml`, resolved in `Cargo.lock`):**

| Dependency | Version / features | Used by | Purpose and notes |
|---|---|---|---|
| `async-trait` | 0.1.92 | `veyra-core`, `veyra-inference`, `veyra-storage` | Object-safe async ports (`InferenceRuntime`, stores, backend trait) |
| `futures-core` | 0.3.34 | `veyra-core`, `veyra-inference` | `Stream` trait for normalized inference streams |
| `futures` | 0.3.34 (dev) | `veyra-core` tests | Stream/executor helpers in fakes and contract tests |
| `serde` / `serde_json` | 1.0.230 (`derive`) / 1.0.157 | `veyra-core`, `veyra-protocol`, `veyra-platform`, `veyra-inference`, `veyra-storage`; dev `veyra-platform` | Domain/DTO serialization, golden fixtures, JSON tool arguments/selection payloads, storage JSON columns |
| `sha2` | 0.11.3 | `veyra-core`, `veyra-storage`, `veyra-platform` (Linux/macOS fallback) | Canonical model-identity hashing, dedicated content hashes, migration/archive checksums, hashed fallback key filenames |
| `hex` | 0.4.3 | `veyra-core`, `veyra-storage`, `veyra-platform` (Linux/Unix keyring encoding) | Lowercase hex encoding for hashes/IDs and UTF-8 `veyra-hex-v1:` Secret Service values |
| `time` | 0.3.55 (`serde`, `formatting`, `parsing`, `macros`) | `veyra-core` | `Timestamp` RFC 3339 values restricted to years 1–9999 |
| `uuid` | 1.30.0 (`serde`, **no `v7` feature**) | `veyra-core` | Parse/validate canonical UUIDv7 strings; generation goes through the injected `IdGenerator` port (`uuid`'s v7 generator is not used directly) |
| `unicode-segmentation` | 1.14.0 | `veyra-core` | Grapheme-cluster validation of user-visible display names |
| `tokio-util` | 0.7.20 (`default-features = false`) | `veyra-core`, `veyra-inference` | `CancellationToken` for inference/cancellation ports |
| `getrandom` | 0.4.4 | `veyra-platform`, `veyra-storage` | OS CSPRNG wrapper (`SecureRandom`), backup archive salt/nonce; no weak fallback |
| `tempfile` | 3.27.0 (runtime in `veyra-storage` backup staging; dev elsewhere) | `veyra-storage` (private snapshot staging dir), `veyra-platform`/`veyra-storage` tests | Isolated temporary directories/databases |
| `tokio` | 1.55.0 (`rt`, `macros`; dev) | `veyra-inference`, `veyra-storage` tests | Async test runtime only; libraries do not spawn their own runtimes |
| `rusqlite` | 0.44.0 (`default-features = false`, `bundled`) | `veyra-storage` | SQLite system of record (ADR-0006); no SQLCipher feature before S-3/D-07 |
| `chacha20poly1305` | 0.11.0 (`zeroize`) | `veyra-storage`, `veyra-platform` (Linux/macOS target; optional Windows target behind `windows-file-fallback`) | XChaCha20-Poly1305 backup/export archive encryption (M1-05, WP-R2; isolated from D-07 database encryption) and M1-06 secret-store metadata/envelope encryption |
| `argon2` | 0.6.0 (`zeroize`) | `veyra-storage`, `veyra-platform` (Linux/macOS target; optional Windows target behind `windows-file-fallback`) | Argon2id passphrase derivation for backup/export archives (64 MiB/t3/p1 v1 profile) and M1-06 fallback metadata KEK (64 MiB/t3/p1, Argon2id v0x13) |
| `zeroize` | 1.9.2 | `veyra-storage`, `veyra-platform` | Zeroizing passphrase/key material in backup crypto, M1-06 fallback keys/DEKs/passphrases and keyring buffers |
| `keyring-core` | 1.0.0 (`keychain` feature) | `veyra-platform` | Cross-platform keyring API; direct component selection (keyring-rs README recommends this for apps controlling stores) |
| `windows-native-keyring-store` | 1.1.0 (`keychain` feature; Windows target) | `veyra-platform` | Windows Credential Manager generic credentials; explicit `persistence = "local"` and `/` target delimiter |
| `apple-native-keyring-store` | 1.0.2 (`keychain` feature; macOS target, `keychain`) | `veyra-platform` | macOS login/User Keychain Services integration |
| `zbus-secret-service-keyring-store` | 2.0.0 (`keychain` feature; Linux/other Unix target, `crypto-rust`) | `veyra-platform` | Linux Secret Service via D-Bus/zbus 6; pure-Rust crypto feature, no native libdbus linkage; WP-R6A upgrade for `RUSTSEC-2026-0724` |
| `rustix` | 1.1.7 (`fs`, `process`; Linux/macOS target) | `veyra-platform` | Safe Unix directory-fd (`openat`/`linkat`/`renameat`/`unlinkat`), `O_NOFOLLOW`/`O_NONBLOCK`, euid and permission checks for M1-06 fallback |
| `windows-sys` | 0.61.2 (optional Windows target behind `windows-file-fallback`) | `veyra-platform` | WP-R8 direct Win32 FFI for feature-gated owner-only DACL/reparse/path/safe-file hardening; already present in the locked graph transitively, MIT OR Apache-2.0, verbatim texts under `licenses/windows-sys/` |

M1-06 adds the keyring-rs component crates directly instead of the `keyring` 4.2.0 wrapper so
Windows can request local (non-roaming) Credential Manager persistence; the direct components
are those locked by the audited `keyring` 4.2.0 candidate. The initial M1-06 change added 71
packages to `Cargo.lock` (including then-current transitive `zbus 5.19.0`, `secret-service
5.2.0`, `security-framework 3.7.0`, crypto/async helpers); **WP-R6A (2026-12-28) upgraded
`zbus-secret-service-keyring-store` to the published maintained 2.0.0 release, resolving
`secret-service 6.0.0` and `zbus 6.9.0` (patched for `RUSTSEC-2026-0724`) while keeping
`keyring-core 1.0.0`**. The current lockfile has 158 packages (39 old async-io/zbus-5/
secret-service-5 packages removed; 7 packages added); all selected license expressions are
allowlist-compatible (MIT/Apache/ISC; rustix's `Apache-2.0 WITH LLVM-exception` OR branch is
satisfied by Apache-2.0/MIT), no new `deny.toml` exception was added, and `cargo deny check`
passed on 2026-12-28 (`advisories ok, bans ok, licenses ok, sources ok`; informational
unmatched SQLCipher exception/allowance and `windows-link`/`windows-sys` duplicate warnings
remain). WP-R8 added `windows-sys 0.61.2` as a direct optional Windows dependency (already
locked; no new package/exception) and macOS extended-ACL verification uses a narrow audited
`acl_get_fd_np` FFI module. Direct license texts/provenance are in `licenses/` and
`THIRD_PARTY_NOTICES.md`.
MSRVs of the added dependencies are ≤1.95 (zbus/secret-service/adapter 1.89, zocket/zruntime
1.88, keyring-core 1.85, Windows/macOS stores 1.88/1.85) and compile checks passed for Linux,
Windows (`x86_64-pc-windows-msvc`), and macOS (`aarch64-apple-darwin`) targets; native
Windows/macOS runtime evidence remains open.

`rusqlite`, `chacha20poly1305`, `argon2`, `zeroize`, `tempfile` (runtime) and `getrandom` are now actually consumed by `veyra-storage` and resolved in `Cargo.lock` (WP-R2). No `sqlcipher` feature/dependency and no `StorageCipher` implementation exist (pending D-07/M7-01).

- **Dependency-boundary note (`tokio-util`):** `tokio-util 0.7.20` with
  `default-features = false` still pulls `tokio 1.55.0` (sync/`CancellationToken` support)
  transitively. `veyra-core` therefore **does** have `tokio` in its transitive dependency
  graph while keeping no direct `tokio` dependency and performing no runtime spawning or
  I/O; the architecture guard test forbids direct `tokio`/heavy dependencies in
  `veyra-core/Cargo.toml`. This was recorded during the A4 boundary review. The alternative
  (hand-rolled cancellation primitive) was rejected to avoid bespoke concurrency code.
- **SQLCipher is deliberately absent:** no `sqlcipher` feature or `libsqlite3-sys` SQLCipher
  linkage is enabled until D-07 is decided; S-3 measured `sqlcipher-src`'s
  `blessing`/`WTFPL` licenses against `deny.toml` and recorded the required exception path.
- **Not yet added (target milestones):** TLS/crypto/pairing crates (`rustls`, `aws-lc-rs`,
  `ed25519-dalek`, `rcgen`, `spake2`, `axum`/`axum-server`), HTTP clients, hardware probes,
  config (`figment`) and CLI (`clap`). S-2 records versions/features for M6, not as
  dependencies yet.

Dependency shortlist (latest stable versions and licenses verified from crates.io metadata
on 2026-12-24; **shortlist, not yet dependencies** — pin when introduced):

| Area | Candidate(s) | Verified version | License | MSRV |
|---|---|---|---|---|
| Errors | `thiserror` | 2.0.24 (in use) | MIT OR Apache-2.0 | 1.77 |
| Observability | `tracing` / `tracing-subscriber` | 0.1.45 / 0.3.24 (in use) | MIT | 1.71 |
| Serialization | `serde` / `serde_json` / `toml` | 1.0.230 / 1.0.157 / 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | 1.71 / 1.71 / 1.85 |
| Async | `tokio` / `tokio-util` | 1.55.0 / 0.7.20 | MIT | 1.85 |
| IDs/time | `uuid` (v7) / `time` / `jiff` | 1.30.0 / 0.3.55 / 1.1.1 | Apache-2.0 OR MIT / MIT OR Apache-2.0 / Unlicense OR MIT | 1.89 / 1.88 / 1.85 |
| CLI | `clap` (derive) | 4.6.10 | MIT OR Apache-2.0 | 1.85 |
| Binaries | `anyhow` | 1.0.105 | MIT OR Apache-2.0 | 1.68 |
| HTTP server/client | `axum` / `reqwest` | 0.8.9 / 0.13.5 | MIT / MIT OR Apache-2.0 | 1.80 / 1.85 |
| TLS/crypto | `rustls` / `ring` / `aws-lc-rs` | 0.23.49 / 0.17.14 / 1.20.0 | Apache-2.0 OR ISC OR MIT / Apache-2.0 AND ISC / ISC AND (Apache-2.0 OR ISC) | 1.85 / 1.66 / 1.71 |
| Crypto/auth | `sha2` / `ed25519-dalek` / `x25519-dalek` / `chacha20poly1305` / `argon2` / `spake2` | 0.11.3 / 3.0.0 / 3.0.0 / 0.11.0 / 0.6.0 / 0.4.0 | MIT OR Apache-2.0 / BSD-3-Clause / BSD-3-Clause / Apache-2.0 OR MIT / MIT OR Apache-2.0 / MIT OR Apache-2.0 | 1.88 / 1.85 / 1.85 / 1.85 / 1.85 / 1.85 |
| Storage | `rusqlite` (bundled) | 0.44.0 | MIT | 1.89 |
| Config | `figment` | 0.10.19 | MIT OR Apache-2.0 | — |
| Discovery | `mdns-sd` | 0.23.1 | Apache-2.0 OR MIT | 1.71 |
| Hardware | `sysinfo` | 0.40.5 | MIT | **1.95** |
| Testing | `tempfile` / `insta` / `proptest` / `wiremock` | 3.27.0 / 1.49.0 / 1.12.0 / 0.6.5 | MIT OR Apache-2.0 / Apache-2.0 / MIT OR Apache-2.0 / MIT OR Apache-2.0 | 1.63 / 1.66 / 1.88 / — |
| SBOM | `cargo-cyclonedx` (tool, release job) | 0.5.10 | Apache-2.0 | 1.86 |

All shortlisted crates' MSRV is ≤ 1.95; the effective MSRV is the maximum of the workspace
and added dependencies and is re-validated in CI when dependencies land. Other candidates
(`wgpu`, `nvml-wrapper`, `raw-cpuid`, `eventsource-stream`) are evaluated when their
milestone adds them; no version is claimed here without the same metadata check.

## 11. Testing layout

- Unit tests beside code (`#[cfg(test)]`) for pure logic.
- Integration tests in `tests/` per crate; contract suites as reusable test crates/modules.
- `veyra-core::testing` (or `veyra-testkit`, introduced only if shared fixtures warrant a
  crate) provides deterministic clock/IDs, fake stores, fake permission gate, mock runtime.
  WP-R7 added `ScriptedInferenceRuntime` behind the non-default `test-util` feature: it
  scripts streams (text/reasoning/tool calls/errors/cancellation), validates the
  single-terminal rule, tracks requests/loaded handles and normalizes malformed tool JSON.
  Because `veyra-engine` may depend only on `veyra-core`, engine tests use this fake rather
  than `veyra-inference::MockBackend`; `crates/veyra-engine/tests/scripted_runtime.rs`
  proves the boundary.
- `veyra-inference` keeps the reusable adapter contract suite in the library (22 cases,
  negative detector tests) and the testing-only `MockBackend` behind the default-on `mock`
  feature; `cargo test -p veyra-inference --no-default-features` verifies the mock-free
  build. `veyra-host` integration tests cover persisted storage → inference
  (`tests/storage_inference.rs`) and typed platform capability → protocol DTO
  reconciliation (`tests/platform_protocol_capabilities.rs`).
- No default test needs network, GPU or a real model; `#[ignore]`/env-gated tests cover
  llama.cpp binary integration and GPU smoke tests.
- Full strategy: [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md) §3.

## 12. Build, CI and supply chain (M0 implemented)

**Local verification commands (Rust at `~/.cargo/bin`; use `export PATH="$HOME/.cargo/bin:$PATH"`):**

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --locked --no-default-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo deny check        # requires cargo-deny 0.22.x (cargo install cargo-deny --locked --version 0.22.3)
```

`rust-toolchain.toml` pins `1.95.0`; `RUSTUP_TOOLCHAIN=stable` (1.100.1 at M0) or
`cargo +stable` runs the current stable toolchain. Default commands never use
`--all-features` because `sqlcipher` pulls OpenSSL/SQLCipher before D-07.

**WP-R7/WP-R8 CI proposal (documentation only; `.github/workflows/ci.yml` was not modified):**
because workspace-wide `--no-default-features` still enables features via composition/test
dev-dependencies (`keychain`, `mock`), add a dedicated platform-only no-default job/step in a
future CI package; WP-R8 additionally proposes a Windows-only
`cargo clippy -p veyra-platform --features windows-file-fallback --all-targets --locked -- -D
warnings` / `cargo test -p veyra-platform --features windows-file-fallback --locked` step
(not `--all-features`; `windows-file-fallback` is Windows-only and non-default) to compile and
exercise the feature-gated Windows implementation on `windows-2025` CI (still a proxy, not
Windows 11 native evidence):
`cargo test -p veyra-platform --no-default-features --locked` and
`cargo test -p veyra-inference --no-default-features --locked`,
`cargo clippy -p veyra-inference --no-default-features --all-targets --locked -- -D
warnings`, and `RUSTDOCFLAGS="-D warnings" cargo doc -p veyra-inference
--no-default-features --no-deps --locked`. Keep `cargo test --workspace --locked --no-default-features` as the workspace
compatibility check, but do not treat it as proof that `keychain` or `mock` are disabled.
The optional SQLCipher job remains a placeholder until D-07 conditions are closed and
ADR-0011 is accepted; the real Linux Secret Service test remains opt-in/manual or separately
recorded evidence, and release SBOM verification remains a release-pipeline follow-up.

**CI workflow (`.github/workflows/ci.yml`, authored and statically validated in M0; remote
GitHub Actions `CI` run #1 on commit `8ffe06c` concluded `success` at attempt 4 on
2026-12-24: six executed jobs succeeded, dependency-review and manual SQLCipher skipped by
design):**

- **Quality matrix** (`quality`): `ubuntu-24.04` (primary validation), `windows-2025`
  (Windows 11-compatible proxy; GitHub-hosted Windows Server 2025 image, **not** Windows 11
  evidence), `macos-15` (arm64; satisfies the owner-approved macOS 14+ Apple Silicon baseline;
  the old `macos-14` label is no longer listed in current `actions/runner-images` labels as
  of 2026-12-24). Toolchains: `1.100.1` on all three primary OSes plus `1.95.0` MSRV on
  `ubuntu-24.04`; an `ubuntu-22.04` compatibility entry runs with `continue-on-error: true`
  ("where practical" per ADR-0014). Each job installs the toolchain with `rustup`, sets
  `RUSTUP_TOOLCHAIN`, and runs `cargo fmt --all -- --check` (primary Ubuntu entry only),
  `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo test --workspace --locked`, `cargo test --workspace --locked --no-default-features`,
  and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`.
- **Runners:** explicit labels only (never `*-latest`); GitHub-hosted labels are not
  byte-immutable, so exact image versions are recorded in CI logs; exact self-hosted image
  pinning remains a future option. Real Windows 11 and macOS 14+ Apple Silicon evidence is
  still required in M7 (M0-03 is a runner baseline, not platform runtime evidence).
- **Supply chain jobs:** `deny` runs pinned `EmbarkStudios/cargo-deny-action` (`v2.1.5`,
  cargo-deny 0.22.2) with `arguments: --workspace` (overrides the action's default
  `--all-features`; verified locally with cargo-deny 0.22.2 in the same action-style
  invocation); `dependency-review` runs pinned `actions/dependency-review-action` (`v5.0.1`,
  `fail-on-severity: moderate`) on pull requests without a checkout; `sqlcipher-optional` is
  `workflow_dispatch` only with OpenSSL (`libssl-dev`, `pkg-config`) prerequisites and
  `--all-features`, and is a documented placeholder until `veyra-storage` defines
  `sqlcipher` after S-3/D-07. Checkouts use `persist-credentials: false`.
  `.github/dependabot.yml` requests weekly individual Cargo and GitHub Actions update PRs
  through the same gates.
- **Pinned actions (full 40-hex commit SHA):** `actions/checkout`
  `3d3c42e5aac5ba805825da76410c181273ba90b1` (v7.0.1), `Swatinem/rust-cache`
  `d1527c8f67ef9af357290475d4af4b0fab8f12e0` (v2.9.3), `EmbarkStudios/cargo-deny-action`
  `bb119f768ea239e765aeaef5769558d4f21213aa` (v2.1.5), `actions/dependency-review-action`
  `bbc44d14a204704ccc493733616cd1e93a0321ec` (v5.0.1), `actions/upload-artifact`
  `cf430e030ddbb5b0abf93d22962f4752f3646cd9` (v7.0.2).
- **SBOM at release (`.github/workflows/release.yml`):** triggered by `v*` tags or manual
  dispatch; installs pinned `cargo-cyclonedx` 0.5.10 and runs
  `cargo cyclonedx --format json`, producing a CycloneDX JSON SBOM per workspace member
  (`crates/*/*.cdx.json`, `apps/*/*.cdx.json`) uploaded as an artifact. The command was
  verified locally on 2026-12-24 (12 SBOMs generated, 26 components for `veyra-hostd`); the
  release workflow itself has not run on GitHub yet (it is tag/manual-triggered, not part of
  push CI run #1).
- **Workflow permissions:** top-level `contents: read`; dependency review job adds
  `pull-requests: read`; no write permissions or secret interpolation in run scripts.
- **Release builds** use thin LTO + `codegen-units = 1`; debug builds keep symbols.
- **Mobile target checks** (`cargo check --target aarch64-linux-android`,
  `aarch64-apple-ios`) are compile-only checks and not runtime evidence; Phase 3 adds
  NDK/Xcode/UniFFI setup.

**Per-OS build prerequisites (M0-06):**

| Platform | M0 skeleton | Prerequisites when later dependencies land |
|---|---|---|
| Windows 11 x64 | Rust 1.95.0 + MSVC linker (GitHub `windows-2025` includes MSVC) | MSVC Build Tools (Desktop C++ workload) + Windows SDK; CMake/NASM if `aws-lc-rs` is chosen; OpenSSL only for optional SQLCipher job |
| Linux x64 (Ubuntu 24.04 primary; 22.04 where practical) | Rust 1.95.0; `gcc`/`cc` linker | `build-essential`/`gcc`, `pkg-config`; `libssl-dev` + `pkg-config` only for optional SQLCipher; CMake/NASM if `aws-lc-rs` |
| macOS 14+ (Apple Silicon primary; Intel best-effort) | Rust 1.95.0 + Xcode CLT (`macos-15` arm64) | Xcode Command Line Tools; CMake/pkg-config/NASM if needed for selected native deps |

Rust toolchain installation is via `rustup` (components `rustfmt`, `clippy`); the M0
workspace itself requires only the Rust toolchain and a C linker for the proc-macro crates.

## 13. Decisions and open items

- **ADR-0001 (Accepted):** modular monolith workspace with the crate boundaries above.
- **Resolved in M0 (2026-12-24):** P1-DEC-04 — edition 2024, MSRV 1.95, toolchain pinned
  1.95.0, stable 1.100.1 in CI, PATH guidance; dependency license allowlist and supply-chain
  policy (`deny.toml`, pinned actions, dependency review, release SBOM); lint/test allowance
  policy; runner baseline mapping (Ubuntu 24.04 primary / 22.04 best-effort, Windows Server
  2025 proxy, macOS 15 arm64). Remote CI verified by `CI` run #1 (`success`, attempt 4) on
  2026-12-24/25; native Windows 11/macOS 14+ Apple Silicon evidence remains M7.
- **Open:** `figment` vs hand-rolled config; SQLCipher feature (after S-3/D-07); `veyra-ffi`
  layout and mobile platform boundary (D-24); whether desktop embeds host or connects to
  `veyra-hostd` (D-12); dependency choices at their consuming milestones (M1–M6).
