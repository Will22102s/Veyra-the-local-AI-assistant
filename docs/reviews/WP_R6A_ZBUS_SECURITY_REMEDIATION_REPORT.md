# Veyra — WP-R6A zbus Security Advisory Remediation and Dependency Qualification Report

- **Status:** **REMEDIATION COMPLETE — RUSTSEC-2026-0724 removed from the active dependency graph; `cargo deny check` passes without exception or suppression.**
- **Date:** 2026-12-28
- **Work package:** WP-R6A — zbus Security Advisory Remediation and Dependency Qualification
- **Reviewed repository state:** branch `main`, HEAD `616c961993d1a3689385789123ad76c7d2184a91` (`docs: record WP-R3C cryptographic remediation research and alignment`), ahead 3 of `origin/main` (`4c5bd3d`)
- **Scope:** Dependency qualification and minimal remediation for `RUSTSEC-2026-0724` only. No public `SecretStore` interface, production adapter logic, D-15 policy/fallback behavior, Windows/macOS store selection, schema/migration, SQLCipher, pairing/TLS/auth, engine/host, or ADR/decision status was changed. All changes are unstaged/uncommitted.
- **Related:** [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md), [NOTICE](../../NOTICE), [licenses/README.md](../../licenses/README.md), [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md), [WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md](WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md), [PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [SECURITY_DECISIONS_APPROVAL_RECORD.md](SECURITY_DECISIONS_APPROVAL_RECORD.md)

> **Purpose:** eliminate a real zbus security advisory without compromising Veyra's credential-storage architecture. This report records upstream revalidation, alternative comparison, the chosen minimal remediation, exact dependency/lockfile/notice changes, functional Secret Service evidence, dual-toolchain verification, `cargo deny check` output, independent review findings, and decision-state preservation.

---

## 1. Executive verdict

**WP-R6A is COMPLETE — REMEDIATION COMPLETE.** The affected `zbus 5.19.0` is removed from every active dependency path and replaced by patched `zbus 6.9.0` through the published, maintained `zbus-secret-service-keyring-store 2.0.0` release:

| Area | Verdict | Evidence |
|---|---|---|
| Advisory elimination | **PASS** | `cargo tree -i zbus@5.19.0 --locked` → package not found; `cargo tree -i zbus --locked` shows only `zbus 6.9.0` via `secret-service 6.0.0` → `zbus-secret-service-keyring-store 2.0.0` → `veyra-platform` → `veyra-hostd`. `Cargo.lock` has one zbus entry (`6.9.0`); no `zbus 5.x`, `secret-service 5.x`, `zbus_names 4.x`, or `zvariant 5.x` remains |
| Supported/maintainable replacement | **PASS** | Published `zbus-secret-service-keyring-store 2.0.0` (2026-12-23, not yanked, MSRV 1.89, `MIT OR Apache-2.0`, same open-source-cooperative organization) depends `keyring-core ^1`, `secret-service ^6`, `zbus ^6`; same `Store::new()`/`CredentialStoreApi::build` API; `keyring-core 1.0.0` unchanged and API-compatible |
| Linux credential behavior | **PASS** | Real Linux Secret Service ignored test executed explicitly on the new stack: `os_keychain_real_integration_round_trip` **1 passed, 0 failed** (GNOME Keyring via session D-Bus; creation, retrieval, replacement, distinct-key isolation, delete). Platform mock/contract/fallback/fail-closed tests pass |
| Cross-platform boundaries | **PASS** | Windows/macOS secret-store selection code unchanged; `cargo tree --target x86_64-pc-windows-msvc -i zbus` and `--target aarch64-apple-darwin -i zbus` show nothing; `cargo check -p veyra-platform` passes for both targets (compile-only; no native runtime evidence) |
| MSRV and quality gates | **PASS** | Rust 1.95.0 pinned and Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`): fmt/clippy/tests/docs pass; **232 passed, 0 failed, 1 ignored** default and `--no-default-features`; platform-only `--no-default-features` **59 passed, 0 failed, 0 ignored**; all new/changed crates MSRV ≤ 1.89 (workspace MSRV 1.95) |
| `cargo deny check` | **PASS** | exit 0 — `advisories ok, bans ok, licenses ok, sources ok`; no advisory exception/suppression/disable/patch; `deny.toml` unchanged |
| Independent reviews | **PASS with limitations, no blockers** | 3 read-only reviewers completed (`architect` dependency qualification PASS; `code-reviewer` platform integration PASS with limitations; `security-reviewer` PASS with limitations); notices precision fixed; stale docs/report finalized |
| Decision states | **PRESERVED** | D-15 approved with M1-06 conditions; D-07 conditionally approved NOT closed; D-22 approved/implementation pending; D-06/D-21 OPEN; ADR-0011 Proposed; schema v1 unfrozen; no milestone/owner decision changed |

**No owner decision is required for WP-R6A.** No advisory exception, Cargo patch, custom adapter, plaintext fallback, D-15 weakening, or public interface change was introduced. **M1 and M2 remain NOT complete**; no later milestone or Phase 1 completion is authorized.

---

## 2. Exact repository HEAD and baseline working-tree state

Verified before WP-R6A edits (2026-12-28):

| Item | Value |
|---|---|
| Branch | `main` |
| HEAD | `616c961993d1a3689385789123ad76c7d2184a91` — `docs: record WP-R3C cryptographic remediation research and alignment` |
| Tracking | `main...origin/main [ahead 3]`; `origin/main` = `4c5bd3d` |
| Unpushed local commits | `40fb029` (M1-06), `3e51dbb` (WP-R3B), `616c961` (WP-R3C) |
| Pre-existing tracked modifications | `.obsidian/app.json`, `.obsidian/appearance.json`, `.obsidian/core-plugins.json` (external Obsidian modifications; preserved untouched) |
| Pre-existing WP-R5/WP-R6 changes | All unstaged WP-R5/WP-R6 documentation, fixtures, tests, report files, and code/comment changes were present and preserved (including WP-R6 golden fixtures, report, and modified docs). No reset/clean/stash/overwrite occurred |
| Pre-existing untracked/ignored | `.commandcode/` (`settings.json`, `taste/taste.md`), `docs/reviews/GIT_COMMIT_PUSH_REPORT.md`, `docs/reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md`, `docs/reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md`, `docs/reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md`; ignored `.opencode/`, `graphify-out/`, `target/` |
| `.DataByte AI/` | Not present in the current working tree; not created or modified |
| Report path | `docs/reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md` was absent at start; created by WP-R6A |
| Baseline advisory | `cargo deny check` failed `advisories` on `zbus 5.19.0` (`RUSTSEC-2026-0724`); bans/licenses/sources passed |
| Remote CI | Run #3 (`51891443224`) succeeded on `4c5bd3d`; **no run for current HEAD** |
| Scope discipline | No staging/commit/push; no destructive Git; no owner artifact overwritten |

---

## 3. Advisory description, affected range, severity and Veyra impact

- **Advisory:** `RUSTSEC-2026-0724` (alias `GHSA-pw6x-mf6v-82h4`) — “A message with an unknown header field can cut a program off from D-Bus”.
- **Package:** `zbus` (Rust D-Bus implementation).
- **Affected versions / patched range:** RustSec advisory database (`crates/zbus/RUSTSEC-2026-0724.md`) declares `patched = [">= 6.9.0"]`; no patched 5.x release exists. The fix ignores unknown D-Bus header fields per the D-Bus specification instead of stopping connection reads.
- **Severity:** CVSS 3.1 `AV:L/AC:L/PR:L/UI:N/S:U/C:N/I:N/A:H` (local attack, low complexity, low privileges, no user interaction; availability-only high impact).
- **Mechanism:** a single D-Bus message from any peer able to send to the program with an unknown header field code causes `zbus` to stop reading from the connection. A service remains name-owned but stops answering; a client’s pending/later calls fail. On a system bus, any local user can do this to a service, including root-owned services. The advisory notes the flaw was corrected by ignoring such fields, and suggests a workaround for services that cannot upgrade yet: exit when `zbus::Connection::closed()` returns so systemd restarts the process.
- **Veyra impact:** `veyra-platform` uses `zbus-secret-service-keyring-store` on Linux/other Unix for `OsKeychainSecretStore` (`SecretStore` operations and the read-only capability probe). A local peer able to reach the session D-Bus connection could sever the host’s zbus connection and cause Secret Service credential operations/probes to fail (availability impact on OS secure storage access; no confidentiality/integrity impact from this advisory). Veyra’s host is not a systemd-managed service and has no zbus server/connection recovery loop; the advisory workaround is not a remediation for Veyra. D-15 fail-closed selection remains in place: failure does not silently fall back to plaintext and would require an explicitly configured wrapped-key fallback or fail closed.

---

## 4. Exact dependency graph and affected package paths

### 4.1 Before (HEAD `616c961` / baseline working tree)

`cargo tree -i zbus@5.19.0 --locked`:

```text
zbus v5.19.0
├── secret-service v5.2.0
│   └── zbus-secret-service-keyring-store v1.0.1
│       └── veyra-platform v0.1.0 (/home/rin9111/Documents/Project_Veyra/crates/veyra-platform)
│           └── veyra-hostd v0.1.0 (/home/rin9111/Documents/Project_Veyra/apps/veyra-hostd)
└── zbus-secret-service-keyring-store v1.0.1 (*)
```

- **Only one zbus version** in the complete graph (`zbus 5.19.0`); no independent additional zbus path.
- **Preventing upgrade:** `zbus-secret-service-keyring-store 1.0.1` declares `secret-service ^5` and `zbus ^5`; `secret-service 5.2.0` declares `zbus ^5`. Upgrading only zbus or secret-service is therefore impossible without a compatible adapter release.
- **Features before:** adapter `crypto-rust` + `default`; `secret-service` `crypto-rust` + `default`; zbus default/async-io stack (`async-executor`, `async-io`, `async-fs`, `async-lock`, `async-process`, `async-task`, `blocking`, `blocking-api`, `default`). No `crypto-openssl`, no Tokio zbus runtime.
- **Target scope:** Linux/other-Unix only (`cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))`); Windows uses `windows-native-keyring-store 1.1.0`, macOS uses `apple-native-keyring-store 1.0.2`, both with `keyring-core 1.0.0`.

### 4.2 After (WP-R6A)

`cargo tree -i zbus --locked`:

```text
zbus v6.9.0
├── secret-service v6.0.0
│   └── zbus-secret-service-keyring-store v2.0.0
│       └── veyra-platform v0.1.0 (/home/rin9111/Documents/Project_Veyra/crates/veyra-platform)
│           └── veyra-hostd v0.1.0 (/home/rin9111/Documents/Project_Veyra/apps/veyra-hostd)
└── zbus-secret-service-keyring-store v2.0.0 (*)
```

- `cargo tree -i zbus@5.19.0 --locked` → `error: package ID specification zbus@5.19.0 did not match any packages; similar: zbus@6.9.0`.
- `cargo tree --target x86_64-pc-windows-msvc -i zbus --locked` and `--target aarch64-apple-darwin -i zbus --locked` → `warning: nothing to print` (zbus absent from Windows/macOS target graphs).
- **Features after:** adapter `crypto-rust`, `default`, `rt-default`; `secret-service` `crypto-rust`, `rt-default`; zbus `comms`, `core`, `default-rt`, `proxy`, `zruntime`. No `crypto-openssl`, no `rt-tokio`, no `openssl`/`openssl-sys`/`libdbus` in `Cargo.lock`.
- **Lockfile packages:** 190 → **158** (39 old packages removed, 7 added). Removed: old async-io/zbus-5/secret-service-5 stack including `async-broadcast`, `async-channel`, `async-executor`, `async-io`, `async-lock`, `async-process`, `async-recursion`, `async-signal`, `async-task`, `atomic-waker`, `blocking`, `concurrent-queue`, `crossbeam-utils`, `enumflags2`, `enumflags2_derive`, `equivalent`, `event-listener`, `event-listener-strategy`, `futures-lite`, `hashbrown`, `hermit-abi`, `indexmap`, `parking`, `piper`, `polling`, `proc-macro-crate`, `signal-hook-registry`, `syn 2.0.119`, `toml_datetime`, `toml_edit`, `toml_parser`, `zbus_names 4.3.5`, `zvariant 5.15.1`, `zvariant_derive 5.15.1`, `zvariant_utils 4.2.0` plus version replacements. Added: `secret-service 6.0.0`, `zbus 6.9.0`, `zbus-secret-service-keyring-store 2.0.0`, `zbus_macros 6.9.0`, `zbus_utils 6.2.0`, `zocket 0.2.2`, `zruntime 0.2.5`. `keyring-core` remains exactly `1.0.0`.
- **Duplicate crates:** `cargo tree --duplicates` shows `zbus_utils 6.2.0` twice as the same package version reached via `zbus` and `zbus_macros` (single lock entry); `cargo deny` duplicate warnings are only `windows-link` (0.2.1/0.101.0) and `windows-sys` (0.61.2/0.101.0). The prior `syn` duplicate is gone.

---

## 5. Upstream package/version investigation (revalidated 2026-12-28)

Metadata queried from crates.io API and downloaded published crate manifests/sources under `/tmp/opencode/wp-r6a-crates/`:

| Crate | Published version / date | MSRV | License | Dependencies / notes |
|---|---|---|---|---|
| `zbus` | **6.9.0**, 2026-12-26, not yanked (latest); 5.19.0 from 2026-08-09 is vulnerable | 1.89 | MIT | Patched `>= 6.9.0` per RUSTSEC-2026-0724; 6.9.0 is exactly at the patched boundary |
| `secret-service` | **6.0.0**, 2026-11-22, not yanked; 5.2.0 from 2026-08-29 depends `zbus ^5` | 1.89.0 | MIT OR Apache-2.0 | `zbus ^6` with `proxy` feature and `default-features = false`; features `crypto-rust` (`aes`, `cbc`, `sha2`, `hkdf`), `rt-default` (`zbus/default-rt`), `rt-tokio` |
| `zbus-secret-service-keyring-store` | **2.0.0**, 2026-12-23, not yanked (latest); 1.0.1 from 2026-08-15 depends `secret-service ^5`, `zbus ^5` | 1.89 | MIT OR Apache-2.0 | Depends `keyring-core ^1`, `secret-service ^6` (`default-features=false`), `zbus ^6` (`default-features=false`); features `crypto-rust`, `crypto-openssl`, `default = ["rt-default"]`, `rt-default`, `rt-tokio`; same open-source-cooperative repository/family as 1.0.1 |
| `keyring-core` | 1.0.0 (pinned/current, 2026-04-21); 1.1.1 exists (2026-12-25) | 1.85 | MIT OR Apache-2.0 | `zbus-secret-service-keyring-store 2.0.0` uses `keyring-core ^1`; 1.0.0 exports all symbols used by 2.0.0 (`Entry`, `api::{Credential, CredentialApi, CredentialStoreApi, CredentialPersistence}`, `attributes::parse_attributes`, `Error`, `Result`, `set_default_store`); no upgrade needed |
| `zbus_macros` / `zbus_utils` | 6.9.0 / 6.2.0 | 1.89 | MIT | New zbus 6 transitive crates |
| `zocket` / `zruntime` | 0.2.2 / 0.2.5 | 1.88 | MIT | New zbus 6 transitive crates; no `openssl`/native libdbus linkage introduced |

**Published-source verification:** downloaded `zbus-secret-service-keyring-store 2.0.0` and compared with 1.0.1. The public `Store::new()` / `CredentialStoreApi::build` signatures are unchanged. Behavioral differences are additive content-type support (`password-content-type`/`secret-content-type`; `set_password` stores `text/plain`, `set_secret` `application/octet-stream`) and zbus 6 `OwnedObjectPath` import; search/create/delete/label/attribute semantics remain the same. License files `LICENSE-APACHE`/`LICENSE-MIT` are byte-identical to the preserved 1.0.1 texts (SHA-256 unchanged).

---

## 6. B1–B4 option comparison

| Option | Assessment | Decision |
|---|---|---|
| **B1 — Maintained upstream keyring adapter** | **Viable and preferred.** Published `zbus-secret-service-keyring-store 2.0.0` (2026-12-23) supports `secret-service 6` / `zbus 6` / `keyring-core ^1`, MSRV 1.89 ≤ 1.95, same license and `Store::new()` API; same organization as 1.0.1. Resolves `zbus 6.9.0` (patched). Minimal manifest change; no custom production code. | **CHOSEN** |
| **B2 — Updated Secret Service API with custom `keyring-core` adapter** | `secret-service 6.0.0` is technically usable (blocking API exists: `SecretService::connect`, `search_items`, `create_item`, `set_secret`, `get_secret`, `delete`, unlock; MSRV 1.89). However implementing a custom `CredentialStoreApi` adapter would duplicate maintained upstream code, require new security-sensitive synchronization/error/lookup logic and independent architecture/security review, and is unnecessary because B1 provides the maintained adapter with the same API. | **REJECTED (unnecessary custom security-sensitive implementation)** |
| **B3 — Alternative maintained Secret Service integrations** | `keyring 4.2.0` (stable) still depends on `zbus-secret-service-keyring-store ^1` (so it would retain zbus 5), defeating remediation and also changing Veyra's direct-store selection model; `keyring 5.0.0-alpha.2` uses adapter ^2/keyring-core ^1.1/zbus ^6 but is an alpha release (not a stable supported replacement). `dbus-secret-service-keyring-store` (keyring 4/5 optional dependency) is a different integration with vendored dbus/crypto considerations and not needed; no alternative showed a better security/maintenance/MSRV fit than B1. | **REJECTED (no superior maintained stable option)** |
| **B4 — Temporary mitigation** | Advisory workaround: exit when `zbus::Connection::closed()` returns so systemd restarts the process. Veyra host/desktop architecture is not a systemd-managed service; exiting on D-Bus connection closure would lose in-memory state or cause uncontrolled restart behavior and still leaves the vulnerable parser reachable. It is not equivalent to patching and is not acceptable as remediation when B1 exists. | **REJECTED (not applicable / residual risk unacceptable)** |

---

## 7. Chosen remediation and rationale (decision gate passed)

**Decision gate: PASS — proceed with minimal B1 implementation.** The preferred outcome is satisfied:

1. Vulnerable zbus removed from all active dependency paths (`zbus 6.9.0` only).
2. Existing `OsKeychainSecretStore` interface unchanged.
3. Linux Secret Service integration preserved via maintained upstream adapter 2.0.0.
4. Credential Manager and macOS Keychain implementations/code unchanged.
5. Keyring naming, lookup, persistence, UTF-8 `veyra-hex-v1:` encoding, replacement, deletion and isolation semantics preserved.
6. D-15 fail-closed behavior/fallback selection unchanged.
7. No new custom cryptographic implementation or custom adapter.
8. Dependency tree simplified (190 → 158 packages; old async-io stack removed).

**Changes made:**
- `Cargo.toml`: `zbus-secret-service-keyring-store = { version = "=2.0.0", features = ["crypto-rust"] }` (exact pin preserved); dependency-verification comment updated.
- `Cargo.lock`: regenerated via `cargo update -p zbus-secret-service-keyring-store --precise 2.0.0`; resolves `secret-service 6.0.0`, `zbus 6.9.0`, `keyring-core 1.0.0`.
- `THIRD_PARTY_NOTICES.md`, `NOTICE`, `licenses/README.md`, `docs/RUST_WORKSPACE_DESIGN.md`: updated adapter version, package counts, licenses/notices, MSRV, and deny result; license files re-verified byte-identical.
- Tests only: added `mock_native_store_isolates_distinct_keys` in `crates/veyra-platform/src/secret_store/keyring_store.rs` and expanded `os_keychain_real_integration_round_trip` in `crates/veyra-platform/tests/secret_store.rs` for distinct-key isolation/replacement/delete verification. **No production Rust code was changed** (keyring adapter source unchanged; `Cargo.toml` dependency pin is the only production-affecting change).
- No change to `deny.toml`, `rust-toolchain.toml`, CI workflows, schema/migrations, ADRs, or decision records. No `[patch]`, no advisory ignore, no suppression.

---

## 8. Exact manifests and lockfile changes

### 8.1 `Cargo.toml`

```diff
-zbus-secret-service-keyring-store = { version = "=1.0.1", features = ["crypto-rust"] }
+zbus-secret-service-keyring-store = { version = "=2.0.0", features = ["crypto-rust"] }
```

Comment updated to note verification date 2026-12-28 (WP-R6A). All other workspace dependencies unchanged.

### 8.2 `Cargo.lock`

`cargo update -p zbus-secret-service-keyring-store --precise 2.0.0` produced 50 insertions / 403 deletions across 448 changed lines; package count 190 → 158:

| Change | Package/version | Checksum |
|---|---|---|
| Upgrade | `zbus-secret-service-keyring-store 1.0.1 → 2.0.0` | `ef257ab0d97569e09b11c55218e88a120959b1ecbb9e265c0776e69b1026cf65` |
| Upgrade | `secret-service 5.2.0 → 6.0.0` | `02ce5a46d499a2841b922de2d0f11f190efe0013dbd3b9d0fd0fc2bf5a0c24d8` |
| Upgrade | `zbus 5.19.0 → 6.9.0` | `e4adc72f1c326825fe21d3f56b348c70f0c300910f33154204b9b661f0803142` |
| Upgrade | `zbus_macros 5.19.0 → 6.9.0` | `20a1d9475002d1c9c4384c132dc115c530a26780472885d271202e1c7366e375` |
| Add | `zbus_utils 6.2.0` | `7b180774785a9d3ae6695dbf0d0baac91eb4facef62f7be0007d3e3965d86fc6` |
| Add | `zocket 0.2.2` | `17f93525a9098423fbb5e6106aec63a65c00ef72ead7e25b8c494b68ba6ce66c` |
| Add | `zruntime 0.2.5` | `48c0667dd8e1db295f4b839a567215743351653ab1668026f47bf8ebc848eb23` |
| Unchanged | `keyring-core 1.0.0` | `fb1e621458ca9c51aa110bd0339d4751a056b9576bf1253aee1aa560dda0fc9d` |

Removed 39 old packages (full list in `git diff HEAD -- Cargo.lock`): zbus 5 async-io stack (`async-broadcast`, `async-channel`, `async-executor`, `async-io`, `async-lock`, `async-process`, `async-recursion`, `async-signal`, `async-task`, `atomic-waker`, `blocking`, `concurrent-queue`, `crossbeam-utils`, `enumflags2`, `enumflags2_derive`, `equivalent`, `event-listener`, `event-listener-strategy`, `futures-lite`, `hashbrown`, `hermit-abi`, `indexmap`, `parking`, `piper`, `polling`, `proc-macro-crate`, `signal-hook-registry`, `syn 2.0.119`, `toml_datetime`, `toml_edit`, `toml_parser`, `zbus_names 4.3.5`, `zvariant 5.15.1`, `zvariant_derive 5.15.1`, `zvariant_utils 4.2.0`) and the replaced versions above.

---

## 9. Functional verification and Secret Service runtime evidence

### 9.1 Linux Secret Service environment and real round-trip

Environment: Linux x86_64, session D-Bus `unix:path=/run/user/1000/bus`, `gnome-keyring-daemon` running with `pkcs11,secrets`, GNOME Keyring Secret Service reachable.

- **Baseline before remediation:** `cargo test -p veyra-platform --test secret_store os_keychain_real_integration_round_trip --locked -- --ignored --exact` → **1 passed, 0 failed** (old zbus 5 stack).
- **After remediation (new stack):** same command → **1 passed, 0 failed** (new zbus 6.9.0 / secret-service 6.0.0 / adapter 2.0.0 stack).
- **Coverage in the real test:** capability probe reports `OsKeychain`; `PlatformCapabilities` reports `SecureStorage = Supported`; unique test service `com.veyra.host.test.<pid>`; delete cleanup of pre-existing test keys; create/retrieve first credential; missing second key returns `None`; create second key; verify both values isolated; replace first value; verify second unchanged; delete first; verify first absent and second retained; delete second; verify absent. Uses UTF-8 `veyra-hex-v1:<hex>` storage path and cleans up its test credentials.

### 9.2 Other functional checks

- **New default mock isolation test:** `mock_native_store_isolates_distinct_keys` (feature `keychain`) passes; verifies distinct key creation/retrieval/isolation/delete via `keyring_core::mock::Store` and `OsKeychainSecretStore::from_store`.
- **Credential replacement and contract:** `mock_native_store_contract_and_redaction` and platform tests pass; replacement, missing-get `Ok(None)`, idempotent delete, oversized rejection, error mapping (`NoEntry`, `NoStorageAccess`, `PlatformFailure`, `NoDefaultStore`, `NotSupportedByStore`, `TooLong`, `Invalid`, `Ambiguous`, `BadEncoding`, `BadDataFormat`, `BadStoreFormat`), and redaction canary checks unchanged.
- **Unavailable/locked/fail-closed behavior:** existing tests pass (`resolver_fails_closed_without_os_store_or_explicit_fallback`, `unavailable_secret_store_fails_closed`, `linux_headless_capability_path_reports_secure_storage_unsupported`, `selector_fails_closed_without_keychain_or_explicit_fallback`, `selector_propagates_fallback_errors_instead_of_silently_degrading`); `probe()` returns `SecretStoreCapability::None` on construction/read failure; no plaintext fallback introduced. No live D-Bus outage test was executed; behavior is covered by mock/error-injection and fail-closed selection tests.
- **Wrapped-key fallback:** all `FileFallbackSecretStore` tests pass (Argon2id + XChaCha20-Poly1305 round-trip/reopen/replace/delete, wrong passphrase, metadata/key tamper, permissions/symlink/FIFO/dir rejection, no plaintext canaries, redaction). D-15 fallback implementation unchanged.
- **Secret ownership/redaction:** `SecretBytes`/`SecretPassphrase` redaction and zeroization tests pass; Linux temporary encoded/decoded strings zeroized on drop/use; no new secret copies or logging added.
- **Cross-platform compile configurations:** `cargo check -p veyra-platform --target x86_64-pc-windows-msvc --locked` → exit 0; `cargo check -p veyra-platform --target aarch64-apple-darwin --locked` → exit 0. Both target graphs contain no zbus/secret-service. Native Windows 11/macOS 14+ runtime evidence remains an M1-06/M7 condition (unchanged; compile-only evidence here).
- **Content-type compatibility note:** 2.0.0 stores passwords as `text/plain` (better KDE Wallet compatibility) and secrets as `application/octet-stream`; existing 1.0.1 items stored as `application/octet-stream` remain readable through `get_secret` and are updated on replacement. This was verified by upstream source inspection, not by a live old-item migration test.

---

## 10. Dual-toolchain verification results

All commands run from `/home/rin9111/Documents/Project_Veyra` with `PATH="$HOME/.cargo/bin:$PATH"`. Logs: `target/wp-r6a-verify/` (Rust 1.95.0) and `target/wp-r6a-verify-stable/` (`RUSTUP_TOOLCHAIN=stable`, Rust 1.100.1).

### 10.1 Rust 1.95.0 (pinned; `rustc 1.95.0 (59807616e 2026-04-14)`, `cargo 1.95.0`)

| Command | Actual result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 (0 warnings) |
| `cargo test --workspace --locked` | exit 0 — **232 passed, 0 failed, 1 ignored** (36 test/doc-test groups; ignored = `os_keychain_real_integration_round_trip`) |
| `cargo test --workspace --locked --no-default-features` | exit 0 — **232 passed, 0 failed, 1 ignored** |
| `cargo test -p veyra-platform --no-default-features` | exit 0 — **59 passed, 0 failed, 0 ignored** |
| `cargo test -p veyra-platform --test secret_store os_keychain_real_integration_round_trip --locked -- --ignored --exact` | exit 0 — **1 passed, 0 failed** |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | exit 0 |
| `cargo deny check` (0.22.2) | exit 0 — `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo check -p veyra-platform --target x86_64-pc-windows-msvc --locked` | exit 0 |
| `cargo check -p veyra-platform --target aarch64-apple-darwin --locked` | exit 0 |

### 10.2 Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`; `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`, clippy 0.1.100/rustfmt 1.11.0-stable)

| Command | Actual result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 (0 warnings) |
| `cargo test --workspace --locked` | exit 0 — **232 passed, 0 failed, 1 ignored** (36 test/doc-test groups) |
| `cargo test --workspace --locked --no-default-features` | exit 0 — **232 passed, 0 failed, 1 ignored** |
| `cargo test -p veyra-platform --no-default-features` | exit 0 — **59 passed, 0 failed, 0 ignored** |
| `cargo test -p veyra-platform --test secret_store os_keychain_real_integration_round_trip --locked -- --ignored --exact` | exit 0 — **1 passed, 0 failed** |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | exit 0 |

Test count increased from 231 to 232 because of the new default mock key-isolation test (`veyra-platform` lib tests 48 → 49); the real Linux Secret Service test remains `#[ignore]`d in normal runs and is counted as ignored, but was executed explicitly and passed as shown above. `git diff --check` exit 0.

---

## 11. Final `cargo deny check` output

Command: `cargo deny check` (cargo-deny 0.22.2, `deny.toml` unchanged, `[advisories] ignore = []`).

```text
advisories ok, bans ok, licenses ok, sources ok
```

Non-fatal warnings (unchanged policy noise; no advisory or license error):

- `license-exception-not-encountered`: inactive `sqlcipher-src@421.0.0` exception (SQLCipher not enabled).
- Five `license-not-encountered`: unmatched global allowances (`BSD-2-Clause`, `BSD-3-Clause`, `CC0-1.0`, `ISC`, `Zlib`).
- Duplicate crates: `windows-link` (0.2.1 / 0.101.0) and `windows-sys` (0.61.2 / 0.101.0). The previous `syn` duplicate was removed with the old zbus stack.

No `RUSTSEC-2026-0724` entry, no exception, no suppression, no disabled advisory check. `cargo tree -i zbus@5.19.0 --locked` fails with no matching package; `cargo tree -i zbus --locked` shows only `zbus 6.9.0`.

---

## 12. Independent review findings

Three independent read-only reviewers were launched after implementation (no edits/staging/commits; all completed). The primary agent reconciled findings against source and logs.

| Reviewer | Agent / session | Verdict | Findings / resolution |
|---|---|---|---|
| **D1** | `architect` / `ses_d476c15ecffePAWpcE5SpKkJ3e` | **PASS** | No blocking findings. Verified advisory patched range, single `zbus 6.9.0`, constraints/features/MSRV/licenses, notices byte-identical, `cargo deny` passes, Windows/macOS target trees exclude zbus. Minor inherited notices precision (inaccurate “one `Unlicense OR MIT`” wording) — **fixed** in `THIRD_PARTY_NOTICES.md` to list current allowlist-compatible expressions without count claim. Noted exact pin `=2.0.0` relies on committed lockfile for `zbus 6.x` reproducibility; `cargo update` can only move forward to ≥6.9.0. |
| **R1** | `code-reviewer` / `ses_d476c15e2ffenPRRzbGE6dIgoR` | **PASS with limitations** | No defects. Verified API compatibility (`Store::new()`/`CredentialStoreApi::build`), error mapping/redaction, key isolation/replacement, content-type behavior (2.0.0 `set_password` `text/plain`; old `application/octet-stream` items readable via source inspection), fail-closed behavior, public `SecretStore` interface, cfg boundaries/features. Limitations: real test is ignored in default CI (explicitly run and passed by primary); zbus 6 `zruntime::block_on` must not run from a thread already running a zruntime runtime (Veyra has no zbus/zruntime server code; existing off-async/UI-thread warning remains); no dedicated live old-content-type migration test; cross-target verification was compile-only. |
| **S1** | `security-reviewer` / `ses_d476c15deffeN4ayCH4Hn7XDUN` | **PASS with limitations** | No blockers/majors. Confirmed zbus 5.19.0 absent from all active paths, patched 6.9.0, no advisory exception/suppression/patch, no plaintext fallback/D-15 weakening, public interface unchanged, no extra secret copies/logging, Windows/macOS selection unchanged, notices/licenses accurate, decision states preserved. Minor stale status/governance docs and pending WP-R6A report — **fixed** by primary agent (canonical docs synced and this report created). Did not run builds/tests (primary ran them). |

No unresolved blocking finding remains.

---

## 13. Decision-state verification

Verified after WP-R6A changes against authoritative files (all unchanged):

| Decision / ADR | Required state | Verified state | Evidence |
|---|---|---|---|
| **D-15** | Approved policy; M1-06 complete with conditions | **Approved (2026-12-25) — M1-06 implementation complete with conditions** | `docs/OPEN_DECISIONS.md` unchanged; `OsKeychainSecretStore`/`FileFallbackSecretStore` behavior and selection unchanged; real Linux Secret Service test passed; platform conditions/M6-02 UX remain |
| **D-07** | Conditionally approved, NOT closed | **Conditionally approved — NOT closed** | `docs/OPEN_DECISIONS.md` unchanged; `ADR-0011` Proposed; no SQLCipher activation/schema change |
| **D-22** | Approved policy, implementation pending | **Approved (2026-12-25) — implementation pending (M6/M7)** | `docs/OPEN_DECISIONS.md` unchanged; no reset/recovery implementation |
| **D-06** | OPEN | **OPEN** | `docs/OPEN_DECISIONS.md` unchanged; no pairing/TLS/auth code or crypto dependency added |
| **D-21** | OPEN | **OPEN** | `docs/OPEN_DECISIONS.md` unchanged; no local-admin auth implementation |
| **ADR-0011** | Proposed | **Proposed** | `docs/ADR_INDEX.md`/`docs/adr/ADR-0011-*` unchanged; no ADR status change |
| **Schema v1** | Unfrozen | **Unfrozen** | No schema/migration/SQL file changed; plaintext at rest; no real user data |
| **Milestone/gate authorization** | No M1/M2 completion, M6, M7, Wave 1B/M3, SQLCipher, schema freeze | **Unchanged** | No new authorization; no milestone promoted |

No decision record or ADR was edited. No advisory exception was added.

---

## 14. Residual risks and follow-up actions

1. **Owner push/remote CI:** current HEAD `616c961` remains ahead 3 of `origin/main`; WP-R5/WP-R6/WP-R6A changes are unstaged/uncommitted. Owner handles staging/commit/push and must verify remote CI on resulting HEAD (CI includes `cargo deny check` on Linux/Windows/macOS; new keyring/zbus 6 graph has not been remotely CI-built).
2. **Native Windows/macOS runtime evidence:** unchanged M1-06/M7 conditions; WP-R6A provides compile-only `cargo check` evidence for Windows/macOS and no native runtime tests.
3. **zbus patch boundary:** `zbus 6.9.0` is exactly the first patched version (`>= 6.9.0`); `Cargo.lock` pins it and `zbus-secret-service-keyring-store` is pinned `=2.0.0`. Future dependency updates must not downgrade zbus; `cargo deny check` in CI will catch any vulnerable version. `secret-service`/adapter constraints are `^6`/`^1` and resolver currently selects latest patched `6.9.0`.
4. **zruntime blocking caveat:** `secret-service 6` blocking API uses `zruntime::block_on`, which panics if called from a thread already running a zruntime runtime. Veyra currently has no zbus/zruntime server runtime and the documented requirement to run native keychain calls off async executors/UI threads remains; future host async integration must preserve that boundary.
5. **Old content-type migration:** 2.0.0 stores `set_password` values as `text/plain`; existing 1.0.1 items stored as `application/octet-stream` remain readable via `get_secret` and are replaced on update (source-verified; no live migration test on an old KDE/Secret Service database was performed). This is a low-risk compatibility note, not a blocking gap.
6. **No live Secret Service outage test:** unavailable/locked behavior is verified by mock/error-injection and fail-closed selector tests; the real GNOME Keyring test passed. KDE Wallet/WSL/headless runtime behavior remains environment-dependent and outside this local run.
7. **M1/M2 and later gates unchanged:** M1 still blocked by D-07/schema freeze/ADR-0011 Proposed, schema v1 conflicts/reconciliation (`0002`), M1-06 conditions; M2 still blocked by S-1/D-05, S-2/D-06/D-21/WP-R3C conditions and S-3/D-07/ADR-0011. No M3/Wave 1B/M4–M7/Phase 1 authorization.
8. **Graphify/Obsidian:** not refreshed/claimed for WP-R6A; canonical repository Markdown updated directly.

---

## 15. Final unstaged Git status

All changes remain unstaged/uncommitted; no staged changes; no commit/push. Pre-existing WP-R5/WP-R6 changes, `.obsidian/*.json` modifications, `.commandcode/`, reports, fixtures, ignored `.opencode/`, `graphify-out/`, `target/` were preserved. `.DataByte AI/` is not present in the working tree.

### 15.1 WP-R6A files changed

Modified:
- `Cargo.toml`
- `Cargo.lock`
- `NOTICE`
- `THIRD_PARTY_NOTICES.md`
- `licenses/README.md`
- `docs/RUST_WORKSPACE_DESIGN.md`
- `crates/veyra-platform/src/secret_store/keyring_store.rs` (test-only addition)
- `crates/veyra-platform/tests/secret_store.rs` (real integration test expansion)
- `docs/status/CURRENT_STATUS.md`
- `docs/PHASE_1_BACKLOG.md`
- `docs/Home.md`
- `docs/PHASE_0_READINESS.md`
- `docs/agent-context.md`
- `AGENTS.md`

Created (untracked):
- `docs/reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md` (this report)

Ignored local checkpoint:
- `.opencode/agent-state/active-task-wp-r6a.md`

### 15.2 Preserved pre-existing work (not created by WP-R6A)

- WP-R5/WP-R6 tracked docs/code/tests/fixtures and reports: `docs/reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md`, `docs/reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md`, `docs/reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md`, `docs/reviews/GIT_COMMIT_PUSH_REPORT.md`, `crates/veyra-protocol/tests/fixtures/{candidate_ref,target_device_ref,estimate_inputs_snapshot,resource_estimate,model_card_data}.json`, and the WP-R6 crate/doc modifications.
- `.obsidian/{app,appearance,core-plugins}.json` external modifications; `.obsidian/workspace.json` ignored.
- `.commandcode/settings.json`, `.commandcode/taste/taste.md` untracked.
- Ignored `.opencode/`, `graphify-out/`, `target/`.

### 15.3 Final `git status --porcelain=v1 -uall` snapshot

```
 M .obsidian/app.json
 M .obsidian/appearance.json
 M .obsidian/core-plugins.json
 M AGENTS.md
 M Cargo.lock
 M Cargo.toml
 M NOTICE
 M THIRD_PARTY_NOTICES.md
 M crates/veyra-core/src/ports.rs
 M crates/veyra-core/src/selection.rs
 M crates/veyra-platform/src/lib.rs
 M crates/veyra-platform/src/secret_store/keyring_store.rs
 M crates/veyra-platform/tests/secret_store.rs
 M crates/veyra-protocol/src/dto.rs
 M crates/veyra-protocol/src/error.rs
 M crates/veyra-protocol/src/pairing.rs
 M crates/veyra-protocol/tests/golden.rs
 M crates/veyra-storage/src/backup.rs
 M crates/veyra-storage/src/lib.rs
 M crates/veyra-storage/src/memory_store.rs
 M crates/veyra-storage/src/migrations.rs
 M crates/veyra-storage/src/operations.rs
 M crates/veyra-storage/src/storage.rs
 M crates/veyra-storage/tests/models_profiles.rs
 M docs/ADR_INDEX.md
 M docs/ARCHITECTURE.md
 M docs/DATA_FLOW.md
 M docs/Home.md
 M docs/INTERFACE_CONTRACTS.md
 M docs/OPEN_DECISIONS.md
 M docs/PHASE_0_READINESS.md
 M docs/PHASE_1_BACKLOG.md
 M docs/ROADMAP.md
 M docs/RUST_WORKSPACE_DESIGN.md
 M docs/SYSTEM_COMPONENTS.md
 M docs/agent-context.md
 M docs/reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md
 M docs/status/CURRENT_STATUS.md
 M licenses/README.md
?? .commandcode/settings.json
?? .commandcode/taste/taste.md
?? crates/veyra-protocol/tests/fixtures/candidate_ref.json
?? crates/veyra-protocol/tests/fixtures/estimate_inputs_snapshot.json
?? crates/veyra-protocol/tests/fixtures/model_card_data.json
?? crates/veyra-protocol/tests/fixtures/resource_estimate.json
?? crates/veyra-protocol/tests/fixtures/target_device_ref.json
?? docs/reviews/GIT_COMMIT_PUSH_REPORT.md
?? docs/reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md
?? docs/reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md
?? docs/reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md
?? docs/reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md
```

No staging, commit, push, reset, clean, stash, or destructive Git operation occurred. `git diff --cached --name-only` is empty; `git diff --check` exit 0.

---

## 16. Subsequent-verification addendum (2026-12-30, WP-R8E)

*This addendum records later dependency-state changes without altering the WP-R6A snapshot
above.*

- The `zbus 6.9.0` version recorded in this report is **historical** and was superseded by
  **WP-R8B** (2026-12-30, commit `5135c28639f6c7d47234f7f367ba7c8288575361`, `Cargo.lock`
  only): `zbus` was updated to `6.10.0` with `zbus_macros 6.10.0` and `zbus_utils 6.2.1`;
  `zocket 0.3.0` and `zruntime 0.3.1` were added while compatible older versions remain;
  `RUSTSEC-2026-0740` was removed from the active graph; `cargo deny check` passes
  (`advisories ok, bans ok, licenses ok, sources ok`; non-fatal warnings include the inactive
  `sqlcipher-src@421.0.0` exception, five unmatched license allowances, and duplicate
  `windows-link`/`windows-sys`/`zocket`/`zruntime`). `zbus-secret-service-keyring-store 2.0.0`
  and `secret-service 6.0.0` remain unchanged; real Linux Secret Service round-trip passed.
- This does not change the WP-R6A remediation history, decision states, gates or milestone
  status. See
  [WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md](WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md).
