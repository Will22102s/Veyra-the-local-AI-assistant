# Veyra — Phase 1 M1-06 Platform Secret Storage Report

- **Status:** **M1-06 COMPLETE WITH CONDITIONS** (2026-12-25)
- **Task:** P1-M1-06 — `veyra-platform`: paths, OS info, secure random, `SecretStore` trait + OS implementations + capability reporting under approved D-15; M1-06 acceptance criteria and D-22 preservation
- **Base commit:** `4c5bd3dd1ffb05a6a67e41e63051e08f0849c58e` (owner has verified prior Rust 1.100.1 Clippy remediation remotely)
- **Prepared by:** Primary agent (implementation, integration, verification, documentation); independent child-session reviews recorded in §6
- **WP-R8 update (2026-12-28):** platform hardening implemented — macOS extended-ACL verification (`acl_get_fd_np`, fail-closed) and Windows feature-gated owner-only protected-DACL/reparse/path/safe-file hardening (`windows-file-fallback`, default fail-closed). Native Windows 11/macOS 14+ runtime evidence remains outstanding; Windows fallback remains disabled by default pending it; M6-02 UX remains. See [WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md). The conditions/limitations below are the historical 2026-12-25 baseline except where this update supersedes them.
- **Related:** [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md), [SECURITY_DECISIONS_APPROVAL_RECORD.md](SECURITY_DECISIONS_APPROVAL_RECORD.md), [SECURITY_OWNER_DECISION_BRIEF.md](SECURITY_OWNER_DECISION_BRIEF.md), [STORAGE_DESIGN.md](../STORAGE_DESIGN.md), [SYSTEM_COMPONENTS.md](../SYSTEM_COMPONENTS.md), [ARCHITECTURE.md](../ARCHITECTURE.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [THREAT_MODEL.md](../THREAT_MODEL.md), [RISK_REGISTER.md](../RISK_REGISTER.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md), [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md), [licenses/README.md](../../licenses/README.md), [status/CURRENT_STATUS.md](../status/CURRENT_STATUS.md)

> **Verdict: M1-06 COMPLETE WITH CONDITIONS.** The D-15 platform secret-storage
> implementation, explicit passphrase-wrapped fallback, fail-closed selection, capability
> reporting, tests, dependency/license records and reviews are complete. Conditions remain:
> Windows file fallback is intentionally disabled/fail-closed pending owner-only
> ACL/reparse-point hardening; macOS extended ACL verification and native Windows/macOS
> keychain/fallback runtime evidence are outstanding; M6-02 owns passphrase-strength/unlock UX;
> the M1-06 commit is not yet pushed and remote CI for M1-06 is unverified. **M1 and M2 are
> not complete**, **D-07 remains conditionally approved and NOT closed**, **ADR-0011 remains
> Proposed**, and schema v1 remains unfrozen with refusal of real user data until D-07
> conditions close. SQLCipher was not activated; no `StorageCipher` or schema change was made.

## 1. Implemented providers

### Shared contract and boundary

`veyra-core::ports` retains the unchanged `SecretStore` contract (`SecretKey`, `SecretBytes`,
`SecretStoreCapability`, `PlatformError`). All OS and fallback implementations live in
`veyra-platform`; core, storage, protocol, inference and apps do not import OS keychain APIs.
Values are bounded to `MAX_SECRET_BYTES = 2048` (below Windows Credential Manager's 2560-byte
generic-credential blob limit). Missing entries return `Ok(None)` on `get` and idempotent
success on `delete`; locked/denied native failures map to `PlatformError::Unavailable`,
unsupported/disabled/fail-closed backends to `Unsupported`, invalid input/oversize to
`Invalid`, and malformed/authentication failures to static `Io` messages. No raw platform
error, service/key name, path, passphrase or secret bytes are included in errors.

### `OsKeychainSecretStore` (default-on `keychain` feature)

Direct maintained keyring-rs component crates were selected (matching the audited `keyring`
4.2.0 candidate graph) instead of the wrapper so Veyra controls Windows persistence and
target naming: `keyring-core 1.0.0`, `windows-native-keyring-store 1.1.0`,
`apple-native-keyring-store 1.0.2` (`keychain`), `zbus-secret-service-keyring-store 1.0.1`
(`crypto-rust`). `--no-default-features` removes the keyring dependency and returns
`Unsupported`/`None` (platform-only test build verified).

- **Windows — Credential Manager:** `windows-native-keyring-store::Store` with explicit
  per-entry `persistence = "local"` (avoids the crate's default `Enterprise`/roaming
  persistence) and a `/` target delimiter not permitted in service/key names (no target-name
  collision); generic credentials are protected by Windows per-user credential storage.
  DPAPI/CNG were not added as overlapping mechanisms.
- **macOS — Keychain Services:** `apple-native-keyring-store::keychain::Store` using the
  login/User keychain; Keychain lock/access errors map to `Unavailable`; extended ACLs,
  signing/access-control policy and synchronization remain OS/user-configured and native
  macOS verification is an explicit M7 condition.
- **Linux — Secret Service:** `zbus-secret-service-keyring-store::Store` connecting with
  DH-encrypted D-Bus (`EncryptionType::Dh`; pure-Rust crypto). Secrets are stored as bounded
  UTF-8 `veyra-hex-v1:<hex>` password strings so arbitrary binary secrets round-trip even on
  KDE Wallet's UTF-8-only Secret Service bridge; GNOME Keyring and other providers accept the
  same encoding. Secret Service protection is the unlocked user session/keyring boundary, not
  per-app isolation; headless/locked/WSL/missing default collections may be unavailable.
- **Capability probe:** `probe_os_keychain_capability()` constructs the native store and
  performs a read-only lookup of reserved non-secret probe entry (`com.veyra.host.probe` /
  `probe`; `NoEntry` is healthy). It creates/modifies nothing and does not unlock the store;
  locked/inaccessible stores return `None`. Native calls/D-Bus negotiation can block and are
  documented to run off async executors/UI threads.
- **Error mapping:** `NoEntry` → missing/idempotent delete; `NoStorageAccess` → locked/denied
  `Unavailable`; `PlatformFailure` → generic `Unavailable`; `NoDefaultStore`/
  `NotSupportedByStore` → `Unsupported`; `TooLong`/`Invalid` → `Invalid`; `Ambiguous` and
  malformed data/store errors → static `Io` (contained bad secret bytes are zeroized).

### Capability reporting and selection

- `PlatformCapabilities::detect()` reports the live read-only OS-store probe; other
  non-secret-storage capabilities remain `Unknown`. `detect_with_secret_capability` is the
  deterministic/injected projection; `detect_for_secret_store` projects the active selected
  store. `OsKeychain` → `Supported`; `FileFallback` → `Unsupported` for the OS-keychain
  capability with explicit fallback-active reason; `None` → `Unsupported` with explicit
  configuration-required reason.
- `select_platform_secret_store` / `select_secret_store_with_probe` selects the OS store when
  the probe reports `OsKeychain`, otherwise invokes an explicit fallback closure only when
  needed, otherwise returns `UnavailableSecretStore` (fail closed). Errors from fallback or
  OS-store construction propagate; there is no automatic plaintext mode or silent fallback.
- `UnavailableSecretStore` operations fail closed. `SecretPassphrase` is opaque, non-Clone,
  non-serializable, redacted in `Debug`/`Display`, zeroized on drop and validated when
  constructed (1..=1024 bytes).
- `Paths::secret_fallback_dir()` returns `<state>/secrets` (outside the SQLite data
  directory; excluded from exports/backups).

## 2. Fallback implementation

`FileFallbackSecretStore` (Linux/macOS; Windows and other targets fail closed with
`Unsupported`) implements the approved D-15 passphrase-wrapped mechanism in a dedicated
owner-only directory outside the database.

### Format v1 (domain-separated from `VYRARCH1`)

- **`store.meta` — magic `VYRSMET1`, 133 bytes:** 69-byte header (`magic`, format version 1,
  KDF algorithm 1 = Argon2id v0x13, KDF profile 1 = 64 MiB/t3/p1, cipher 1 =
  XChaCha20-Poly1305, flags 0, m/t/p u32 BE, 16-byte salt, 24-byte nonce, plaintext length
  48) plus ciphertext/tag of `store_id[16] || master_key[32]`. The passphrase-derived KEK is
  used only to wrap/unwrap this metadata; passphrase is consumed/zeroized and not retained.
- **`key-<sha256(key_name)>.vkey` — magic `VYRKEY01`:** 111-byte header (magic, version 1,
  cipher 1, flags 0, secret length u32 BE, 24-byte wrap nonce, 48-byte wrapped DEK, 24-byte
  value nonce) plus ciphertext/tag (secret length + 16). Every write generates a fresh random
  32-byte DEK; the DEK wraps/encrypts one secret; master key only wraps DEKs. DEK and
  plaintext buffers are zeroized. Hashed filenames avoid reserved/portable filename issues
  and do not expose key names; the original key name is bound in AAD.
- **AAD domain separation:** metadata AAD `veyra-secret-store-meta-v1\0 || header`; DEK wrap
  AAD `veyra-secret-store-dek-v1\0 || store_id || key_name || 0 || prefix`; secret AAD
  `veyra-secret-store-value-v1\0 || store_id || key_name || 0 || full_header`. This binds
  store identity, key identity and every authenticated header field; field domains/magics
  are distinct from `VYRARCH1` (`veyra-archive-v1`).
- **KDF bounds:** only the immutable allowlisted profile (Argon2id `Version::V0x13`, 64 MiB
  memory, t=3, p=1, 32-byte output) is accepted; unknown version/KDF/cipher/profile/params,
  length overflow or trailing data are rejected before KDF/decryption with the same generic
  authentication error as wrong passphrase/tamper/key-swap/cross-store transplant.
- **Lifecycle:** explicit `create` (requires absolute empty owner-only `0700` directory;
  metadata created with `O_EXCL` temp + fsync + no-clobber `linkat(2)`) and `open` (requires
  metadata; missing metadata with non-empty directory fails closed; wrong passphrase/corrupt
  metadata fails before any operation). `set` validates/decrypts an existing file before
  atomic replacement (does not overwrite corrupt/wrong-key files); `delete` is idempotent and
  validates the target path/type/permissions.
- **Filesystem protections (Linux/macOS):** rustix directory-fd operations with `O_NOFOLLOW`,
  `O_NONBLOCK`, `O_CLOEXEC`, exact owner UID and exact `0700`/`0600` mode checks; root and
  every open file re-verified; bounded reads (size/each header checked; oversized rejected);
  temp files in the same directory with `O_CREAT|O_EXCL`/`0600` and fsync; atomic `renameat`
  updates; root directory fsync; symlink/FIFO/directory/non-regular files rejected; root
  path must be absolute/no `..`; caller must supply owner-controlled ancestors (ancestor
  ACL/symlink auditing is not performed).
- **Limitations documented:** `VYRKEY01` rollback of a previously valid ciphertext is not
  cryptographically prevented (D-22 host-identity checks/M6 must detect mismatches);
  per-key updates are last-writer-wins and callers must serialize updates; macOS extended
  ACLs are not inspected by POSIX mode checks; Windows file fallback is disabled/fail-closed
  pending owner-only ACL/reparse-point hardening; same-user malware, swap/core dumps,
  Argon2 crate internal copies and OS backups remain outside application protection.

### D-22 preservation

No central escrow or recovery backdoor was added. Separate key names/store identity and AAD
binding support key-purpose separation; secret-store data lives outside SQLite and is
excluded from exports/backups; pairing secrets remain memory-only. Host reset/re-pair,
revocation, optional encrypted identity backup, data-key recovery and fresh-host restore
remain M6/M7 work and were not implemented here.

## 3. Dependency and licensing changes

Added direct dependencies (selected generated lock graph; MSRVs ≤1.95; compiled on Rust
1.95.0): `keyring-core 1.0.0` (1.85), `windows-native-keyring-store 1.1.0` (1.88),
`apple-native-keyring-store 1.0.2` (1.85), `zbus-secret-service-keyring-store 1.0.1` (1.88),
`rustix 1.1.7` (1.63, already transitively locked). `hex` (existing workspace) is used on
Linux for UTF-8 encoding; `argon2`/`chacha20poly1305`/`sha2` are target-gated to Linux/macOS;
`zeroize` is used for fallback/keyring/passphrase material.

License assessment: all 71 new locked packages have allowlist-compatible license expressions
(`MIT OR Apache-2.0`, `Apache-2.0 OR MIT`, `MIT`, and one `Unlicense OR MIT` satisfied by
MIT); rustix's `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` is satisfied by the
Apache-2.0/MIT alternatives. No new `deny.toml` exception was added; the existing exact
`sqlcipher-src@421.0.0` exception is unchanged. Maintenance: keyring-rs components are
maintained 2026 releases by the open-source-cooperative/keyring-rs organization; versions
were pinned exactly for auditability. Verbatim license texts were copied to
`licenses/keyring-core/`, `licenses/windows-native-keyring-store/`,
`licenses/apple-native-keyring-store/`, `licenses/zbus-secret-service-keyring-store/`,
`licenses/rustix/`, indexed with SHA-256 in `licenses/README.md` and
`THIRD_PARTY_NOTICES.md`, and `NOTICE` was updated. Full lockfile-wide binary notice bundle
remains the release-checklist obligation.

Verification: local `cargo deny check` (0.22.2) → `advisories ok, bans ok, licenses ok,
sources ok` (expected duplicate `windows-sys` version warning only); `Cargo.lock` contains no
SQLCipher activation additions (`sqlcipher-src` still absent).

## 4. Test results by platform

Environment: Linux x86_64 Ubuntu 26.04.1, 8 CPUs, 18 GiB RAM; Rust 1.95.0 and 1.100.1;
cargo-deny 0.22.2; GNOME Keyring exposed through session D-Bus (`/run/user/1000/bus`).
Cross-target compile-only checks used installed `x86_64-pc-windows-msvc` and
`aarch64-apple-darwin` std targets — **not native runtime evidence**.

| Check | Result |
|---|---|
| Platform tests (default) | 48 lib + 6 `platform_foundation` + 5 `secret_store` = **59 passed**, 1 ignored (real keychain test) |
| Platform tests (`--no-default-features`, platform-only) | 47 lib + 7 `platform_foundation` + 5 `secret_store` = **59 passed**, 0 ignored (keyring dependency absent; fallback/fail-closed active) |
| Workspace tests (default, Rust 1.95.0 and 1.100.1) | **222 passed, 0 failed, 1 ignored** each |
| Workspace tests (`--no-default-features`, Rust 1.95.0 and 1.100.1) | **222 passed, 0 failed, 1 ignored** each (workspace feature unification enables platform default via `veyra-hostd`; platform-only no-default verified separately) |
| `cargo fmt --all -- --check` | Passed on Rust 1.95.0 and 1.100.1 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed (0 warnings) on Rust 1.95.0 and 1.100.1; platform no-default and Windows-target Clippy also passed |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | Passed on Rust 1.95.0 and 1.100.1 |
| `cargo deny check` | Passed (`advisories ok, bans ok, licenses ok, sources ok`; expected duplicate warning) |
| Real Linux Secret Service test (explicit ignored test) | **Passed**: probe reported `OsKeychain`/`Supported`; set/get/replace/delete round-trip succeeded against GNOME Keyring using unique test service and cleanup (`veyra-hex-v1:` path) |
| Windows native runtime / macOS native runtime | **Not executed in this environment**; compile/type-check only. Native Windows 11/macOS 14+ evidence remains M7-06/CI condition |

Test coverage includes shared contract tests (in-memory fake + file fallback), keyring mock
contract/error-injection with canary redaction, real Linux keyring round-trip, fallback
roundtrip/reopen/replace/delete/missing, wrong passphrase, metadata header/salt/nonce/tag
tampering, truncated/extended files, invalid KDF/profile/version/cipher, key swap,
cross-store transplant, corrupt-existing-file non-overwrite, permission/owner mode checks,
root/key/file symlinks, FIFO and directory-as-key rejection (with `O_NONBLOCK`), oversized
secret/file limits, no-plaintext canaries, no temp leftovers, no-clobber metadata publish
test, unavailable/fallback/error-propagating resolver tests, capability projection, and
paths-outside-data tests.

## 5. Platform-specific security limitations / conditions

1. **Windows file fallback disabled/fail-closed:** `FileFallbackSecretStore` returns
   `Unsupported` on Windows and other non-Linux/macOS targets. Credential Manager is the
   primary Windows mechanism; enabling the passphrase fallback requires owner-only
   NTFS ACL/DACL and reparse-point hardening. This is an explicit D-15 condition requiring
   owner/architecture acceptance.
2. **macOS extended ACLs:** POSIX `0700`/`0600` + UID checks do not inspect extended ACLs;
   the root should be in an owner-controlled non-ACL-inheriting location. Native macOS
   verification remains an M7 condition.
3. **Linux Secret Service:** session/keyring-bound, not per-app isolation; GNOME Keyring,
   KDE Wallet (UTF-8-only; mitigated by `veyra-hex-v1:` encoding), locked keyrings, missing
   D-Bus/default collections (headless/WSL) may be unavailable. Probe failures fail closed;
   native desktop evidence remains CI/M7.
4. **macOS Keychain:** login Keychain lock/access/signing/access-control and sync behavior is
   OS/user-configured; capability probe checks read-only availability, operations may still
   return `Unavailable` when locked/denied; native evidence remains.
5. **Windows Credential Manager:** local per-user persistence selected; same-user malware
   can access unlocked credentials (T-40); service-account contexts need native verification.
6. **General:** passphrase strength/retry/unlock UX is M6-02; Argon2 internal copies, swap,
   core dumps and OS backups are outside guarantees; `VYRKEY01` rollback is not prevented;
   root ancestor paths are caller-trusted; concurrent per-key writers are last-writer-wins;
   keyring/key names may appear in third-party debug logs if debug logging is enabled (not
   secret values; default `info` filter).
7. **Scope gates unchanged:** D-07 conditionally approved but NOT closed; ADR-0011 Proposed;
   schema v1 unfrozen; no SQLCipher/`StorageCipher`; no real user data; no Wave 1B/M4–M7.

## 6. Independent reviews and remediation

Actual child sessions and outcomes (verified via tool metadata; read-only reviewers made no
file edits):

| Review | Child session / execution | Verdict / findings | Remediation |
|---|---|---|---|
| A1 architecture pre-implementation | `architect` `bg-20-18468772`, completed (runtime reported tool_uses=0; findings verified against source by primary) | No Blockers; H1 fallback trust/fail-closed, H2 dependency/MSRV/CI, H3 explicit Windows choice; M1 format/bounds/atomicity, M2 Linux capability/prompts, M3 default-test isolation, M4 error vocabulary, L path/resolver | Explicit resolver + create/open + store-level metadata/master key; Windows Credential Manager chosen/documented; Linux/Windows/macOS target-gated deps; fakes/injected probes; static errors; `Paths::secret_fallback_dir` |
| A2 security pre-implementation (attempt 1) | `security-reviewer` `bg-21-7721f504`; stopped after initial command, no findings | **Not counted** (incomplete) | Retried with inline design |
| A2 security pre-implementation (inline) | synchronous `security-reviewer` inline design review (no child ID surfaced; repository/tool access limitation noted) | **Blocker F1** no store-level wrapped key/unlock (wrong-passphrase writes/deletes, mixed passphrases); **High F2** Windows ACL, **F3** path/TOCTOU/ownership, **F4** NoEntry/capability semantics; Medium F5–F10; Low F11–F13 | F1: `VYRSMET1` metadata + random master key, explicit create/open, existing-file auth, metadata-missing fail-closed; F2: Windows fallback fail-closed condition; F3: rustix dirfd/O_NOFOLLOW/euid/mode/bounded reads; F4: backend-verified mapping/read-only probe/no auto-switch; F5: `SecretPassphrase`; F6: Windows local persistence + documented OS caveats; F7: store_id+key AAD/hashed filenames/rollback docs; F8: immutable KDF profile; F9: lazy fallback closure/blocking docs; F10: expanded tests; F11: hashed filenames; F12: dir fsync/temp cleanup; F13: state path outside data/exclusion docs |
| Post-implementation code review | general read-only child `bg-23-f0c8e5d2`, 30 turns/109 tool uses; repo read access confirmed | **CHANGES REQUESTED**: Blocker Windows mock test rejected persistence modifiers; High notices/untracked license texts; Medium Linux DBus probe env precheck, Windows/macOS probe no-op, FIFO blocking open, metadata replace race, fallback capability projection, stale docs; Low zeroization/deps/cleanup/test gaps | Blocker: `use_local_persistence` test bypass + cross-target Clippy; High: notices/license files indexed + cargo deny; Linux probe precheck removed; read-only probe lookup added; FIFO `O_NONBLOCK` + test; `linkat` no-clobber metadata + test; `detect_for_secret_store` + docs; zeroization fixes; target-gated crypto deps; metadata symlink/FIFO/tag tests; real-keychain test no longer vacuous; stale docs updated |
| Post-implementation security review | general read-only child `bg-24-d420a5f2`, 29 turns/78 tool uses; repo read access and read-only tests verified | **CONDITIONAL PASS**, no Blocker/High; Medium M1 macOS ACL limitation, M2 Linux KDE UTF-8 limitation, M3 Windows D-15 condition recording, M4 notices/cargo-deny, M5 real-OS evidence/vacuous test; Low L1–L8 | M1/M3 recorded conditions + docs; M2 implemented `veyra-hex-v1:` UTF-8 encoding + raw/mock/real tests; M4 notices/licenses/cargo-deny passed; M5 real Linux test passed + env guard removed; L1 invalid passphrase zeroized; L2 master-key/DEK return `Zeroizing`; L3 ancestor requirement documented; L4 read-only probe + docs; L5 env precheck removed; L6 offsets/FIFO/no-clobber/error-injection tests; L7 docs/report; L8 delimiter `/` collision fix + debug logging note |

Remaining accepted conditions (not blockers): Windows ACL-hardened fallback; macOS extended
ACL check; native Windows/macOS runtime evidence; M6-02 unlock/strength UX; M1/M2 full
milestone completion; owner push/remote CI for this commit. No reviewer-required code change
remains unaddressed.

## 7. Verification re-run after remediation

After all review remediation, verification was re-run with the results in §4 (fmt, Clippy,
workspace tests default/no-default, rustdoc, cargo-deny on Rust 1.95.0 and 1.100.1; platform
tests both feature modes; cross-target Clippy/check; real Linux Secret Service test).
Documentation links were checked and Graphify/Obsidian synchronized (see §8).

## 8. Git, Graphify, Obsidian and knowledge records

- **Git:** base `4c5bd3dd1ffb05a6a67e41e63051e08f0849c58e`; all M1-06 code, tests,
  root/platform manifests + lockfile, verbatim licenses, canonical docs and this report are
  staged explicitly and committed as one dedicated conventional commit; the commit hash is
  recorded in chat/`git log` (not embedded in this file to avoid a self-referential rewrite).
  No `git add -A`, no history rewrite, no push (owner handles pushes); pre-existing untracked
  `.commandcode/` and `docs/reviews/GIT_COMMIT_PUSH_REPORT.md` are excluded and preserved.
- **Graphify:** refreshed with `graphify update .` on 2026-12-25 after implementation/docs:
  **3372 nodes, 8039 edges, 208 communities** (30 changed files re-extracted from 179 scanned;
  expected no-SQL-extractor/no-symbol warnings only; generated output remains gitignored
  under `graphify-out/`).
- **Obsidian:** canonical vault is the repository `docs/` tree; updated `Home.md`,
  `agent-context.md`, `CURRENT_STATUS.md`, canonical architecture/storage/security docs and
  this review note with working wikilinks/relative links (668 relative links and wikilinks
  checked, 0 broken). The Obsidian MCP bridge was unavailable (`obsidian_list_vaults` failed:
  missing local `emscripten-module.wasm`), so direct local Markdown updates are the preserved
  source of truth and the bridge limitation is recorded here/chat.
- **M1-06 status:** **COMPLETE WITH CONDITIONS**; **M1 remains incomplete** (D-07/schema
  freeze + conditions); **M2 incomplete**; D-07 not closed; ADR-0011 Proposed; D-22
  implementation remains M6/M7.

## 9. Known limitations and remaining owner decisions

- Owner must push the dedicated M1-06 commit and verify remote CI (especially Windows/macOS
  jobs and supply-chain cargo-deny) before claiming remote verification; owner performs all
  pushes.
- Owner/architecture acceptance or implementation is required for Windows file fallback
  ACL/reparse-point hardening (currently disabled/fail-closed); macOS extended ACL checks;
  native Windows 11/macOS 14+ keychain/fallback evidence; M6-02 passphrase-strength/unlock UX.
- D-22 reset/re-pair/recovery and optional encrypted identity backup remain M6/M7; separate
  key purposes are structurally supported but typed enforcement and host identity lifecycle
  are M6/M7.
- D-07 remains not closed: key-check/hardening design, SQLCipher activation/pin, CI verification
  and M7 native evidence; schema v1 remains unfrozen; no real user data.
- D-06/D-21 remain open; S-2 executed pairing/TLS/local-admin evidence is still required
  before M6.
- Known technical limits: Linux Secret Service session-boundness/headless/WSL limitations;
  KDE Wallet handled via hex encoding; `VYRKEY01` rollback not cryptographically prevented;
  last-writer-wins per key; passphrase strength/retry outside M1-06; no plaintext fallback
  or development unencrypted mode.
- Next recommended milestone/work package: **S-2/WP-R3 executed pairing/TLS/local-admin spike
  evidence** (deferred, not replaced, required before M6/D-06/D-21 closure), or a separately
  authorized owner-approved package to close M1-06 Windows ACL hardening and native evidence
  conditions. Do not begin Wave 1B/M4–M7 or M1-04 schema freeze without their gates.

---

## 10. Subsequent-verification addendum (2026-12-30, WP-R8E)

*This addendum records later evidence without altering the M1-06 implementation snapshot
above.*

- **WP-R8 (2026-12-28; commits `4f1d8db1e40f3f3e376d8eb7ca7a7668f8114041` and
  `ba5c4f14ea6df2efd7558bf7a3852be62b4b6f8f`)** delivered the Windows feature-gated owner-only
  DACL/reparse/path/safe-file hardening and macOS extended-ACL verification described in
  [WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md).
- **WP-R8B (2026-12-30, `5135c28639f6c7d47234f7f367ba7c8288575361`, `Cargo.lock` only)**
  superseded the historical `zbus 6.9.0` advisory-remediation baseline with `zbus 6.10.0`
  (`zbus_macros 6.10.0`, `zbus_utils 6.2.1`; `zocket 0.3.0`/`zruntime 0.3.1` added while
  compatible older versions remain), removing `RUSTSEC-2026-0740` from the active graph;
  `cargo deny check` passes, and Linux dual-toolchain plus real Linux Secret Service
  round-trip validation passed.
- **WP-R8C (2026-12-30; test-only diagnostic branch `diagnostic/macos-root-directory-acl`,
  `c5afc802e1820a9f71439c444ec335998f7e12ee`, unmerged)** confirmed root ACL attachment and
  `acl_get_file()` retrieval while protected root `open()` returned `EACCES` before a
  descriptor existed; the protected key-file ACL path worked.
- **WP-R8D (2026-12-30; `a3cea3accde27ffc9ab3eeab773feda2f6f2d391`, merged by PR #1 as
  `26503a893b5c065f82b831ff2c425f0dd8949221`)** maps `Errno::ACCESS` in `open_existing_root()`
  to `PlatformError::Invalid(UNSAFE_PERMISSIONS_REASON)` while preserving fail-closed
  descriptor ACL validation and existing error mappings. Branch CI run #10 (`52695300023`)
  and post-merge CI run #12 (`52723911801`) succeeded; native macOS 15 log confirms
  `macos_extended_acl_is_rejected_on_root_and_key_files ... ok` (`6 passed; 0 failed;
  1 ignored`; ignored test = `os_keychain_real_integration_round_trip`).
- **Updated status:** M1-06 remains **COMPLETE WITH CONDITIONS**, not fully closed; native
  macOS 15 ACL test **VERIFIED**; native macOS Keychain integration **NOT YET VERIFIED**;
  native Windows 11 runtime **NOT YET VERIFIED** (`windows-2025` proxy is not Windows 11);
  Windows file fallback **DISABLED BY DEFAULT**; M6-02 unlock/passphrase UX **OUTSTANDING**;
  **M1 and M2 remain NOT complete**. Decisions, gates, schema v1 unfrozen status, ADR states
  and authorization are unchanged. See
  [WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md](WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md).
