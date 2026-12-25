# Veyra — Security Architecture Owner Decision Brief: D-07, D-15 and D-22

- **Status:** Owner decision brief — pre-approval evidence base (2026-12-25); **owner decisions subsequently recorded 2026-12-25: D-15 approved, D-22 approved, D-07 conditionally approved (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed; schema v1 remains unfrozen; no implementation has been performed)** — see [SECURITY_DECISIONS_APPROVAL_RECORD.md](SECURITY_DECISIONS_APPROVAL_RECORD.md). The "Open/remain Open" wording in the body describes the pre-approval snapshot.
- **Prepared for:** Project owner
- **Repository:** Veyra repository at base commit `41bfa89` (`feat(m1): complete M1-04/M1-05 provisional storage baseline (WP-R2)`)
- **Research/verification date:** 2026-12-25
- **Related:** [OPEN_DECISIONS.md](../OPEN_DECISIONS.md) (D-07/D-15/D-22 and related D-06/D-21), [S-3 encryption spike](S-3_ENCRYPTION_SPIKE.md), [S-2 pairing/TLS spike](S-2_DEVICE_PAIRING_TLS_SPIKE.md), [WP-R2 storage report](PHASE_1_WP_R2_STORAGE_REPORT.md), [SECURITY_DECISIONS_APPROVAL_RECORD.md](SECURITY_DECISIONS_APPROVAL_RECORD.md), [STORAGE_DESIGN.md](../STORAGE_DESIGN.md), [THREAT_MODEL.md](../THREAT_MODEL.md), [RISK_REGISTER.md](../RISK_REGISTER.md), [SECURITY_RESEARCH.md](../SECURITY_RESEARCH.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [DATA_FLOW.md](../DATA_FLOW.md), [ADR-0011](../adr/ADR-0011-encryption-at-rest.md), [ADR-0006](../adr/ADR-0006-sqlite-system-of-record.md), [ADR-0019](../adr/ADR-0019-phase1-scope-and-execution-waves.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [PHASE_0_READINESS.md](../PHASE_0_READINESS.md) §5, [ADR_INDEX.md](../ADR_INDEX.md)

> **Owner action recorded 2026-12-25.** This brief remains the pre-approval evidence base;
> the owner approved D-15 and D-22 and conditionally approved D-07 (Option A direction,
> NOT closed; ADR-0011 remains Proposed; schema v1 unfrozen). See
> [SECURITY_DECISIONS_APPROVAL_RECORD.md](SECURITY_DECISIONS_APPROVAL_RECORD.md). The
> statements below that all three decisions remain Open describe the brief's preparation
> state and have been superseded only by that approval record.

> **Decision status and scope.** This is a research, evidence and architecture-governance
> deliverable only. It does **not** change the status of D-07, D-15 or D-22, does **not**
> accept ADR-0011, does **not** freeze schema v1, does **not** implement encryption or add
> cryptographic dependencies, and does **not** modify database schemas, spike reports,
> unrelated ADRs, global OpenCode configuration or the Python Desktop Release Auditor.
> Proposed owner approval wording is provided in §3.13, §4.13 and §5.13 for the owner to adopt
> explicitly; until then all three decisions remain Open and the existing provisional
> plaintext-at-rest storage baseline and fail-closed `UnavailableSecretStore` remain in force.

**Evidence labels used throughout:** `[DOC]` = authoritative repository document (file/section
cited); `[VERIFIED]` = observed in the current repository or in an external source accessed on
2026-12-25; `[MEASURED]` = S-3 spike measurement on Linux x64 only; `[ESTIMATE]` = approximate
or inferred; `[RECOMMENDATION]` = architect/security recommendation for owner consideration;
`[UNCERTAIN]` = requires prototype/build/runtime/legal validation and is not claimed.

---

## 1. Current verified state (what exists today)

- **Storage (WP-R2, M1-04/M1-05):** `veyra-storage` is a **provisional, unfrozen,
  plaintext-at-rest** SQLite baseline. It opens bundled SQLite (`rusqlite 0.44.0`,
  `default-features = false`, `features = ["bundled"]`) with WAL, `foreign_keys=ON`,
  `busy_timeout=5s`, `synchronous=NORMAL`, embedded forward-only migrations with SHA-256
  checksums, repositories, `ExportBundle` in `veyra-core::export`, and a passphrase-encrypted
  backup/export archive (`VYRARCH1` v1: XChaCha20-Poly1305 + Argon2id 64 MiB/t3/p1, header as
  AAD, authenticated manifest, 256 MiB cap, `VACUUM INTO` snapshot in a private staging
  directory, no plaintext backup public API). **There is no SQLCipher dependency/feature, no
  `StorageCipher` implementation, and no database encryption at rest.** No real user data may
  be stored until D-07 is decided. [VERIFIED: `crates/veyra-storage/src/lib.rs`, `storage.rs`,
  `backup.rs`, `migrations/0001_initial.sql`, root `Cargo.toml`, `deny.toml`; DOC: WP-R2
  report §5/§10/§11]
- **Secrets (M1-06 non-gated foundation):** `veyra-core::ports` defines `SecretStore`,
  `SecretKey` (`1..=128` ASCII `[a-z0-9_.-]`), redacted/zeroizing `SecretBytes`, and
  `SecretStoreCapability { OsKeychain, FileFallback, None }`. `veyra-platform` ships only
  `UnavailableSecretStore` (fails closed with `PlatformError::Unsupported`;
  `SecretStoreCapability::None`) and honest capability reporting (`SecureStorage` reported
  `Unsupported` with the D-15 gating reason). No OS keychain integration, file fallback or
  plaintext key file exists; `KeyStorage::FileFallback` is a persisted label only.
  [VERIFIED: `crates/veyra-core/src/ports.rs`, `crates/veyra-platform/src/secret_store.rs`,
  `capabilities.rs`; DOC: WP-R2 report §5]
- **Recovery (D-22):** no host-key backup/escrow, rotation UI, certificate-repair flow,
  data-key recovery, identity-backup archive, restore-to-live or fresh-host restore exists.
  The `host_identity` schema row stores non-secret metadata only (`host_id`, `public_key`,
  `key_fingerprint`, `created_at`, `key_storage` constrained to `os_keychain`/`file_fallback`);
  private keys are never stored in SQLite; the existing backup archive contains a full DB
  snapshot inside ciphertext and excludes private keys/data keys. [VERIFIED:
  `migrations/0001_initial.sql` lines 70–77; `backup.rs`; DOC: WP-R2 §5/§10/§11, STORAGE_DESIGN
  §8, S-2 §5]
- **Decision gates in force (canonical, unchanged):** S-3 + D-07 before M1-04 schema v1 freeze,
  real user data, Wave 1B/M3 and M7; D-15 before M1-06 completion and M6-02; D-22 at
  S-2/M6/M7 (host-key lifecycle before M6-02/M6-03; data-key recovery/fresh-host restore
  before M7-01/M7-02); D-21 local-admin authentication before M6-02/M6-04; D-06/ADR-0010
  before M6. [DOC: ADR-0019; PHASE_1_BACKLOG P1-M1-04/P1-M1-06/P1-M6-02/P1-M7-01/P1-M7-02;
  PHASE_0_READINESS §5; OPEN_DECISIONS; WP-R2 report §10]

### 1.1 Recommended decisions at a glance (all conditional; not approved by this brief)

| Decision | Recommended option | Primary conditions | Blocks |
|---|---|---|---|
| **D-07** | **Option A — SQLCipher full-database encryption** via `rusqlite` `bundled-sqlcipher` (pinned SQLCipher/SQLite build), plus file-level XChaCha20-Poly1305 for future retained audio/attachments and the existing passphrase-encrypted `VYRARCH1` backup/export archive; **fallback Option B** (application-level XChaCha20-Poly1305) only if chosen **before schema v1 freeze** | Reviewed `deny.toml` exception for `blessing`/`WTFPL` + SQLCipher/LibTomCrypt/SQLite/OpenSSL attribution; Windows/macOS builds and M7-06 real-OS evidence; `sqlcipher-src` supply-chain/pinning policy; key-check metadata + hardening; D-15/D-22 resolved before real user data | M1-04 schema v1 freeze, real user data, Wave 1B/M3, M7-01 |
| **D-15** | **OS secure store primary; versioned passphrase-wrapped key fallback (Argon2id + XChaCha20-Poly1305, owner-only file outside DB) in headless/unavailable contexts; encrypted storage fails closed without a key source; explicit opt-in unencrypted/degraded mode only with persistent warning/audit (never silent; stricter refuse-only alternative noted)** | Platform capability detection + honest reporting; versioned KDF profile; atomic 0600/ACL file handling; UX/lockout/retry design; pairing secrets remain memory-only; recovery materials not stored plaintext | M1-06 completion, M6-02 |
| **D-22** | **Default explicit irrecoverability, no escrow/backdoor; host key fail-closed + explicit local-admin reset/re-pair (cert derived from key); optional user-initiated passphrase-encrypted identity backup; passphrase-wrapped data key in backup archives for fresh-host restore (M7-02); no device-to-device/admin recovery in Phase 1** | Data-key recovery semantics coordinated with D-07/D-15; no automatic/standard-backup inclusion of private keys; strong KDF + warnings; reset/revocation/re-pair flows in M6; fresh-host restore validation in M7-02 | Host-key lifecycle before M6-02/M6-03; data-key recovery/restore before M7-01/M7-02 |

---

## 2. Method, delegation and evidence

- **Repository inspection (read-only):** canonical decision/architecture/security documents
  listed under Related, SPIKE reports S-2/S-3, WP-R2 report, ADRs (especially ADR-0011,
  ADR-0006, ADR-0003, ADR-0004, ADR-0019), backlog/readiness gates, and current implementation
  (`crates/veyra-storage`, `crates/veyra-core` ports/secret types, `crates/veyra-platform`,
  root `Cargo.toml`, `deny.toml`, CI workflow).
- **Delegation (verified actual child execution):** two independent read-only review
  assignments were dispatched through the available Command Code background `agent`
  mechanism. `opencode.json` contains only `instructions: ["docs/agent-context.md"]` (no custom
  project agents). The Command Code agent tool exposes general/explore/plan/architect/
  code-reviewer/security-reviewer/test-engineer subagent types; the two assignments ran as
  role-specific security and systems-architecture review prompts on background agents and
  returned completed reports (the background runner reported the `general` agent type; the
  role prompts and independent runs are recorded below). Initial attempts errored without
  findings and were discarded (not used). No subagent modified canonical documents; no agent
  IDs are invented.

| Assignment | Role prompt | Agent ID | Actual status | Used? |
|---|---|---|---|---|
| S1 (attempt 1) | Security reviewer (D-07/D-15/D-22) | `bg-6-464ea93a` | **failed** — stopped early / run errored; no findings returned | No |
| S2 (attempt 1) | Systems architect (D-07/D-15/D-22) | `bg-7-40b751e8` | **failed** — stopped early / run errored; no output | No |
| S1-retry | Security reviewer (D-07/D-15/D-22) | `bg-8-bffc4520` | **completed** — findings returned (read-only, 19 tool uses) | Yes |
| S2-retry | Systems architect (D-07/D-15/D-22) | `bg-9-8f8317a1` | **completed** — findings returned (read-only, 45 tool uses) | Yes |

- **Independent evaluation by the primary agent:** both completed reviews converged on
  SQLCipher full-DB + file-level AEAD for retained media + passphrase archives; OS
  keychain-first with passphrase-wrapped fallback; and default irrecoverability with optional
  user-initiated encrypted identity/data-key recovery and no escrow. Where they differed on
  wording around the explicit unencrypted fallback, this brief recommends the stricter
  formulation: encrypted data fails closed without a key source, and any unencrypted/degraded
  mode is an explicit, visible, local-admin opt-in that is never silent and never represented
  as encrypted-at-rest. The primary agent also added the sensitive-column/backup-staging and
  schema-label considerations from WP-R2.
- **External sources consulted on 2026-12-25** (authoritative documentation; see §9 for URLs):
  Zetetic SQLCipher License page (Community Edition BSD-style, attribution in user-accessible
  interface/materials; notices for SQLite/OpenSSL/LibTomCrypt), SQLCipher API and Design pages
  (`PRAGMA key` passphrase or raw 64-hex 256-bit key, `PRAGMA rekey`,
  `cipher_memory_security` disabled by default, PBKDF2-HMAC-SHA512 default 256,000 iterations,
  unique 16-byte salt, per-page HMAC-SHA512, external crypto providers OpenSSL/LibTomCrypt/
  CommonCrypto), Microsoft Learn `CryptProtectData` (DPAPI: same user/computer decryption
  normally required) and CNG key storage architecture (key storage providers), Apple Platform
  Security Keychain data protection/access controls and Secure Enclave overview, freedesktop
  Secret Service API spec (D-Bus service/collections/items/sessions, locking/unlocking and
  prompts; GNOME Keyring/KWallet authors), NIST SP 800-57 Part 1 Rev 5 (key-management
  functions including key recovery/backup), OWASP Password Storage Cheat Sheet (Argon2id
  minimum 19 MiB/t=2/p=1; benchmark/unique salt; pepper separate), RFC 9106 (Argon2id
  recommended; 64 MiB/t=3/p=4 second-recommended memory-constrained profile vs 2 GiB/t=1/p=4
  first; 128-bit salt, 256-bit tag).
- **Limitations:** S-3 measurements are Linux x64 (Ubuntu 26.04.1, `tmpfs`, shared loaded
  machine; indicative only); no Windows/macOS/mobile builds or runs; no functional keychain
  test; no audio/attachment file-encryption prototype; no restore/rotation prototypes; legal
  license-exception approval is an owner/legal action, not an engineering verification.
  No code/tests were changed or run for this documentation task.

---

## 3. D-07 — Database encryption

### 3.1 Existing status

**Open** — "Open — S-3 findings recorded; ADR-0011 proposed". ADR-0011 is **Proposed**
(not accepted). S-3 is complete as technical investigation with a conditional recommendation
for Option A (SQLCipher) + file-level XChaCha20-Poly1305 + passphrase-encrypted archives;
`sqlcipher-src` fails the current `deny.toml` license allowlist and Windows/macOS were not
verified. D-07 is required before M1-04 schema v1 freeze, real user data, Wave 1B/M3 and M7.
Current live storage is provisional/unfrozen/plaintext-at-rest; no SQLCipher dependency or
feature and no `StorageCipher` implementation exist; the M1-05 `VYRARCH1` archive is separate
from DB encryption. [DOC: OPEN_DECISIONS D-07; ADR-0011; S-3 §3; WP-R2 §5/§10]

### 3.2 Original requirements

- Conversations, memory, tool payloads, settings, profiles, audit summaries, selection/plan
  snapshots and idempotency responses are sensitive; at-rest encryption is required by the
  brief and must work on Windows, Linux, macOS (and accommodate later mobile). [DOC:
  STORAGE_DESIGN §7; INTERFACE_CONTRACTS; THREAT_MODEL A1/A2/A10/A11/A13/A14]
- **Keys never live with the data they protect.** Keys/data keys live in OS secure storage
  (`SecretStore`), never SQLite/config/plaintext files; secrets never enter SQLite (except
  non-secret metadata such as key fingerprint). [DOC: SECURITY_RESEARCH §1.6; STORAGE_DESIGN
  §2.5; ADR-0006; THREAT_MODEL §6]
- **SQLite system of record** (ADR-0006): WAL, foreign keys, forward-only transactional
  migrations with checksum tracking, backup via `VACUUM INTO`/SQLite backup API, export
  JSON/JSONL, explicit delete cascades; at-rest encryption isolated behind a boundary and
  decided separately (ADR-0011 / D-07).
- **Threat expectations:** protect data at rest against stolen disk/laptop without OS FDE
  (T-41), local unprivileged/same-user process reading files (T-40, acknowledged residual is
  medium), database tampering/corruption (T-42), and limit impact of secure deletion
  limitations (T-48); honest limits: no app-level secure erase, no protection against a
  compromised running host/OS/debugger, FDE remains recommended but never assumed. [DOC:
  THREAT_MODEL T-40/T-41/T-42/T-48 §6 assumption 7; STORAGE_DESIGN §7/§8]
- **Gates and compliance:** schema v1 must not freeze and no real user data may be stored
  before S-3 + D-07; M7-01 implements encryption per D-07/S-3, key management, D-15 fallback
  UX and file-level encryption scope for retained audio/future attachments, with
  encryption/wrong-key/rotation tests; ADR-0011 compliance: protected data not present as
  plaintext in the DB file, wrong key fails cleanly, key rotation preserves data, exports
  exclude keys and tokens. [DOC: ADR-0019; PHASE_1_BACKLOG P1-M1-04/P1-M7-01; ADR-0011
  Compliance; STORAGE_DESIGN §7/§11]
- **Backups/exports are distinct:** backups/exports are encrypted with a user-supplied
  passphrase from Phase 1 onward; the M1-05 archive encryption is deliberately isolated from
  database at-rest encryption and does not decide D-07. ADR-0011's "Phase 2" backup sentence
  is stale relative to the Phase 1 baseline and should be reconciled when ADR-0011 is accepted.
  [DOC: STORAGE_DESIGN §7/§8; WP-R2 §5/§11]

### 3.3 Technical alternatives

| Option | Description | Evidence |
|---|---|---|
| **A. SQLCipher full-database encryption** | `rusqlite 0.44.0` `bundled-sqlcipher` (SQLCipher 4.21.0 community / SQLite 3.54.1); page-level encryption/HMAC including FTS5 index, WAL and schema pages; key supplied via `PRAGMA key` (passphrase via PBKDF2-HMAC-SHA512 or raw 64-hex 256-bit data key), using SQLCipher defaults (per-page HMAC-SHA512, 256,000 KDF iterations, 16-byte DB salt); `PRAGMA rekey`, keyed `VACUUM INTO`/backup, `cipher_integrity_check` available. | S-3 §2.1 [MEASURED]; SQLCipher docs [VERIFIED 2026-12-25] |
| **B. Application-level field/row AEAD** | XChaCha20-Poly1305 per sensitive field/row with per-host 256-bit key, random 24-byte nonce, AAD binding table/column/row/key version, envelope columns + typed wrappers; pure Rust (28 packages), license-clean. | S-3 §2.2 [MEASURED] |
| **C. Hybrid** | (i) SQLCipher full DB + file-level chunked XChaCha20-Poly1305 for retained audio/future attachments; (ii) dual DB backends (SQLCipher with AEAD fallback in one binary) is impractical because `libsqlite3-sys` declares `links = "sqlite3"` (one SQLite linkage per binary); would require two formats/export-import. | S-3 §2.3 [VERIFIED metadata/build.rs] |
| **D. File-level authenticated encryption of the SQLite DB file/WAL** | Encrypt/decrypt whole database file externally (or wrapper VFS). Breaks SQLite random-access/WAL/crash recovery unless plaintext is materialized in memory/temp file, reintroducing T-41/T-40 exposure and complicating concurrent access; no standard mature SQLite integration; not prototyped. | [RECOMMENDATION] reject as sole DB control; [UNCERTAIN] no prototype |
| **E. OS-native encryption facilities / FDE only** | Windows BitLocker/EFS, macOS FileVault (plus Keychain/DPAPI/CNG/Secure Enclave for key wrapping), Linux LUKS/fscrypt (plus Secret Service/kernel keyring/TPM). Transparent OS-level confidentiality at rest; does not protect against a local unprivileged/same-user process reading the DB while the OS user is unlocked (T-40), and depends on user enabling FDE (assumption 7); capabilities differ by platform/edition. Platform key stores are key-wrapping/secrets primitives (D-15), not SQLite content encryption. | THREAT_MODEL §6/§7; Microsoft/Apple/freedesktop docs [VERIFIED 2026-12-25] |
| **F. Other** | SQLite SEE/closed commercial extension; third-party SQLCipher forks (e.g., wxSQLite3/SQLite3MultipleCiphers); custom VFS page codec. Not evaluated/prototyped in repository; closed/extra licensing or bespoke crypto code raise supply-chain/maintenance risk. | [RECOMMENDATION] not justified without separate evaluation |

### 3.4 Advantages and disadvantages

- **Option A (SQLCipher):** advantages — encrypts all database pages, WAL, FTS5 index and
  metadata consistently with no schema redesign; repository SQL/domain types unchanged; S-3
  verified WAL/FTS5/backup/rekey/tamper/wrong-key behavior on Linux; ~+6.43% DB size and
  performance within run noise at 10k rows; strong transparent tamper detection (per-page
  HMAC). Disadvantages — native C dependency/OpenSSL (or CommonCrypto on Apple/unverified;
  Windows requires `OPENSSL_DIR` or vendored OpenSSL), cross-platform build/CI/packaging
  complexity (R-05), license allowlist exception + attribution, third-party repackaging crate
  (`sqlcipher-src`) supply-chain/version skew (SQLite 3.54.1 vs plain 3.55.0), wrong-key vs
  corrupt-file indistinguishable without key-check metadata, default `cipher_memory_security`
  disabled, extension loading compiled in (hardening required). [S-3 §2.1; SQLCipher API
  docs; RISK R-05/R-15]
- **Option B (field/row AEAD):** advantages — pure Rust, 28 packages, passes present
  `deny.toml`, fast AEAD (~1,112 MiB/s), no native toolchain, works all targets; can limit
  encryption to sensitive columns. Disadvantages — requires schema v1 envelope/key-id columns
  and typed per-column encryption/AAD/rotation code, breaks FTS5/`LIKE`/`ORDER BY` on
  encrypted columns (note provisional v1 currently has no FTS5; cost is forward-looking),
  leaks row counts/IDs/timestamps/lengths and unencrypted columns, risk of missed-sensitive-
  column bugs, rotation requires full re-encryption, +28.8% storage in S-3 field test.
  [S-3 §2.2]
- **Option C:** natural for out-of-DB files under Option A; dual DB backend portability is
  blocked by single SQLite linkage and duplicate formats; adds complexity only if a platform
  cannot build SQLCipher. [S-3 §2.3]
- **Option D/E/F:** whole-file wrapper and FDE-only do not meet T-40/portable per-row
  protection requirements; FDE remains recommended defense-in-depth; other options lack
  evidence and are not recommended without a separate spike.

### 3.5 Security implications

- **What Option A protects:** offline theft/copy of DB/WAL/backup snapshot (T-41 without OS
  FDE), local *other-user* process read, tampering/HMAC failures, accidental plaintext canary
  in DB/WAL (S-3 verified absent). Protects FTS5/indices, schema metadata, row data and WAL
  uniformly.
- **What it does not protect:** same-user/administrator malware reading process memory or
  calling the host while unlocked (T-40 residual), OS-level keylogger/debugger, plaintext
  `VACUUM INTO` staging snapshot during backup (brief exposure until D-07/M7-02 hardening),
  backup properties before/outside DB encryption (archive protected separately; snapshot
  plaintext in private staging dir is removed best-effort, no secure erase T-48). Key
  compromise = data compromise; losing key = data loss unless D-22 recovery material exists.
- **Option B risks:** missed sensitive column leaves plaintext; encrypted columns are not
  searchable; metadata and length leakage; key/nonce/AAD/envelope bugs; rotation atomicity;
  migration/envelope versioning.
- **Operational:** SQLCipher wrong key and corrupt file can yield the same `file is not a
  database` error (S-3) → key-check/key-version metadata needed to distinguish wrong key from
  corruption before destructive repair. `cipher_memory_security` is disabled by default in
  SQLCipher and should be evaluated (performance/memory-locking trade-off). Extension loading
  is compiled in (`SQLITE_ENABLE_LOAD_EXTENSION=1` in build flags) → ensure runtime
  extension-loading is disabled/tested and SQLCipher stderr logging doesn't leak.
- **Threat-model completeness:** `T-40`/`T-41` assumptions rely on OS account hygiene and FDE;
  add explicit residual for SQLCipher supply chain (`T-44`), key-loss/recovery (`T-61`), backup
  staging plaintext (`T-48`), plaintext fallback downgrade (D-15 interaction), and offline
  guessing of user passphrases wrapping keys. FDE-only cannot be represented as satisfying
  Veyra's at-rest protection against local-process threats.

### 3.6 Cross-platform implications

- **Linux x64 (verified in S-3):** builds with system OpenSSL 3.5.5; SQLCipher 4.21.0
  community runtime; 25-package lockfile; FTS5/WAL/VACUUM/rekey work. Cross-compile/mobile
  unverified; no Android/iOS run.
- **Windows:** `libsqlite3-sys` SQLCipher build source-inspected to require `OPENSSL_DIR` or
  `bundled-sqlcipher-vendored-openssl` (`openssl-src`), i.e., build toolchain/CMake/Perl/OpenSSL
  vendoring decisions; native Windows 11 build/run must be recorded (M7-06). S-2 also notes
  `aws-lc-rs` requires CMake/C build; cross-platform native build load is a known risk (R-05).
- **macOS:** SQLCipher build source-inspected to possibly use CommonCrypto if OpenSSL is
  absent; Apple targets need CI build and real Apple Silicon verification (M7-06); Secure
  Enclave/Keychain are key-storage primitives (D-15), not DB page encryption.
- **Mobile (Phase 3, D-24):** SQLCipher feasibility/dependency/provider and bundling
  unverified; Option B's pure-Rust build is more portable there; decide at D-24/Phase 3
  without treating current Phase 1 choice as a mobile commitment.
- **Option B:** pure Rust builds on all targets; no OpenSSL/provider matrix; still needs real
  OS/perf evidence.
- **CI:** current CI has a manual-only `sqlcipher-optional` placeholder job and `cargo deny`
  runs `--workspace` without `--all-features`; adopting SQLCipher requires a feature-gated
  build (no default `--all-features`), per-OS matrix jobs and supply-chain check coverage.
  [VERIFIED `.github/workflows/ci.yml`; DOC RUST_WORKSPACE_DESIGN §5/§10]

### 3.7 Licensing implications

- **SQLCipher Community Edition** is available under a BSD-style license and **requires
  attribution and reproduction of license grants in the application interface and/or
  materials** (e.g., about/licensing screen or product documentation linked from the app; must
  be user-accessible). Official notices list SQLite (public domain), OpenSSL (Apache-2.0 /
  OpenSSL+SSLeay), LibTomCrypt (public domain/WTFPL) and other components. [VERIFIED:
  Zetetic SQLCipher License page, 2026-12-25]
- **Current blocker:** `sqlcipher-src 421.0.0` declares `MIT AND BSD-3-Clause AND blessing AND
  WTFPL`; `blessing` (SQLite Blessing) and `WTFPL` are not in `deny.toml` `allow`, and
  `exceptions = []`. S-3's `cargo-deny check licenses` fails for both 421.0.0 and 422.0.0.
  Adopting Option A requires a **reviewed `deny.toml` exception/allowlist entry**, NOTICE/About
  attribution text, and supply-chain review of the third-party `sqlcipher-src` repackaging
  crate (pinned 421.0.0 while 422.0.0 exists; SQLCipher 4.21.0 / SQLite 3.54.1 vs plain
  bundled 3.55.0). [DOC: S-3 §2.1; VERIFIED `deny.toml`]
- **OpenSSL/Apache-2.0** is already allowlisted; vendored `openssl-src` (MIT/Apache-2.0) adds
  build-source obligations but not a new license category; CommonCrypto is OS-provided.
- **Option B / existing `VYRARCH1`**: `chacha20poly1305`, `argon2`, `zeroize`, `getrandom`
  are already workspace dependencies with allowed licenses (Apache-2.0 OR MIT / MIT OR
  Apache-2.0); S-3 verified `cargo-deny check licenses` passes with current `deny.toml`;
  `age` 0.13 (147 packages) also passed licenses but was not selected for the archive.
- **No licensing decision is made here:** owner/legal must approve the SQLCipher exception
  path before adding any SQLCipher dependency; this brief does not change `deny.toml`.

### 3.8 Implementation complexity

- **Option A:** Medium. Work items: add `sqlcipher`/`bundled-sqlcipher` feature (off by
  default until approved) and pinned `sqlcipher-src`/provider strategy; per-OS build validation
  (Linux OpenSSL; Windows vendored/system OpenSSL; macOS CommonCrypto/OpenSSL); supply key
  from `SecretStore` (D-15) at connection open **before** migrations/pragmas; key-check and key
  version metadata outside DB; hardening (`cipher_memory_security` evaluation, extension-
  loading disabled test, stderr log policy); rekey/rotation and backup/restore integration;
  M7-01 tests and real-OS evidence. No schema-column redesign for Option A (but settle
  `key_storage` labels/key-check metadata before schema freeze).
- **Option B:** High. Must design schema v1 envelope/key-id/key-version columns and AAD
  scheme before freeze; wrap every sensitive repository field (messages, reasoning, memory,
  profiles, settings, audit summaries, selection/plan JSON, idempotency responses, etc.);
  handle encryption failure/rollback, rotation/re-encryption, search/keyword strategy
  (current Rust keyword filter works over decrypted rows, FTS5 future implications), metadata
  leakage documentation, and extensive tests. Risk of missing a sensitive column.
- **Option C dual-backend:** Very high / not feasible in one binary for the DB layer; file-level
  AEAD for future audio/attachments is a separate, bounded work item under either choice.
- **Option D (file-wrapper):** High and fragile due to SQLite/WAL semantics; not recommended.
- **Option E (FDE-only):** Low implementation cost but fails security requirements as sole
  control; keep as OS recommendation/defense-in-depth.

### 3.9 Compatibility with existing code

- Current `SqliteStorage` uses plain `rusqlite::Connection::open` + pragmas/migrations with
  one `Mutex<Connection>`; repositories issue parameterized SQL and return core domain types;
  architecture rules allow `veyra-storage` to depend only on `veyra-core` (not
  `veyra-platform`), so key retrieval must pass through a core port or caller-provided key
  material, not a direct platform dependency. [VERIFIED `crates/veyra-storage/src/storage.rs`,
  `crates/veyra-core/tests/architecture.rs`]
- There is **no `StorageCipher` trait/implementation** today (the STORAGE_DESIGN §7 sketch is
  illustrative; Option A is connection-level, not field-level encrypt/decrypt; a future
  boundary should be a connection/key provider seam owned by core/storage, with key storage in
  platform/D-15). [VERIFIED storage source; DOC STORAGE_DESIGN §7, WP-R2 §5]
- Option A leaves the provisional schema, repositories, tests, export model and `VYRARCH1`
  archive format largely compatible; every future connection (read pool/M6 worker) must apply
  the key before queries. Under Option A a backup archive contains a SQLCipher-encrypted DB
  snapshot (double protection: archive passphrase + DB key) → fresh-host restore needs D-22
  data-key handling. [DOC S-3 §2.4; S2 architecture review]
- Option B would require pre-freeze changes to `0001_initial.sql` and repository serializers;
  current schema v1 is unfrozen and currently has no FTS5 virtual table (keyword retrieval is
  in Rust), so FTS redesign is forward-looking rather than a retrofit. [VERIFIED migrations;
  DOC STORAGE_DESIGN §4]
- `host_identity.key_storage` CHECK currently permits only `os_keychain`/`file_fallback`; if
  D-15 adds a distinct passphrase-wrapped label or key-check metadata is schema-visible, that
  must be settled before schema freeze (no schema change made here). [VERIFIED
  `migrations/0001_initial.sql` lines 70–77]

### 3.10 Recommended option

**Option A — SQLCipher full-database encryption** via `rusqlite` `bundled-sqlcipher` (pinned
SQLCipher/SQLite build), plus **file-level XChaCha20-Poly1305 AEAD** for future retained
audio/attachments, and the **existing passphrase-encrypted `VYRARCH1` backup/export archive**
for backups/exports; **keep OS FDE as recommended defense-in-depth, never the sole control**.
**Conditional approval** on: (1) owner/legal approval of a reviewed `deny.toml` exception for
`blessing`/`WTFPL` plus NOTICE/About attribution for SQLCipher/LibTomCrypt/SQLite/OpenSSL;
(2) verified Windows and macOS CI builds and recorded real Windows 11/macOS 14+ Apple Silicon
evidence (M7-06), with documented provider choice (system OpenSSL / vendored OpenSSL /
CommonCrypto) and mobile deferred to D-24; (3) `sqlcipher-src` pinning, update and
supply-chain review; (4) key-check metadata/key-version design and hardening
(`cipher_memory_security` evaluation, extension-loading disabled test, stderr logging, WAL/
backup snapshot handling); (5) D-15 and D-22 resolved before storing real user data.
**Fallback:** if the license exception or native cross-platform build is rejected/unmanageable,
choose **Option B** (application-level XChaCha20-Poly1305) **before schema v1 freeze**, with
complete envelope/key-id/rotation design, FTS/search implications and metadata-leakage
documentation. Do not choose file-level DB wrapper or FDE-only as the sole database control.
[RECOMMENDATION, consistent with S-3 conditional recommendation and both reviews]

### 3.11 Reasons for recommendation

- Uniformly protects SQLite pages, WAL, FTS5/indices and sensitive metadata without
  schema-v1 redesign or risk of missing columns; S-3 verified FTS/WAL/VACUUM/rekey/tamper/
  wrong-key behavior on Linux with small size (~6.4%) and negligible tested overhead.
- Preserves current repositories, schema, export model and the independent `VYRARCH1` archive;
  minimal risk to M1-04 tests and M3/M6 development.
- Option B's schema/search/metadata limitations and higher application-code risk are real;
  it remains the coherent fallback if the native/license conditions fail, and must be chosen
  before freeze.
- FDE/keychain alone cannot meet the threat model's local-process requirement (T-40) and
  assumptions; they remain defense-in-depth and key-storage layers (D-15).

### 3.12 Remaining uncertainty

`[UNCERTAIN]` Windows/macOS/mobile SQLCipher builds and provider/toolchain choices; legal
acceptance and wording of the license exception/attribution and `sqlcipher-src` pin/update
policy (421.0.0 vs 422.0.0; SQLite 3.54.1 vs 3.55.0); real-disk/large-DB/crash/concurrency/
rekey behavior and release-build performance beyond S-3's tmpfs scale; exact key-check/key
version metadata design and wrong-key-vs-corruption UX; `cipher_memory_security` and
extension-loading hardening; fresh-host restore/data-key wrapping semantics (D-22); file-level
AEAD format for future audio/attachments (no prototype); D-24 mobile feasibility; potential
user expectation that FDE alone suffices.

### 3.13 Proposed exact owner approval wording (not applied by this brief)

> **D-07 (proposed owner approval):** "Owner approves D-07 in principle in favor of **Option A
> — SQLCipher full-database encryption** via `rusqlite` `bundled-sqlcipher` for the live
> database, together with file-level XChaCha20-Poly1305 AEAD for future retained
> audio/attachments and the existing passphrase-encrypted archive for backups/exports. This
> approval is conditional on: (a) a reviewed `deny.toml` license exception and NOTICE/About
> attribution for SQLCipher, LibTomCrypt, SQLite and OpenSSL; (b) a documented pinned
> `sqlcipher-src` supply-chain policy and provider decision; (c) verified Windows and macOS
> builds plus the real-OS evidence required by M7-06; (d) a key-check/key-version design and
> hardening (including extension-loading and memory-protection review); and (e) resolution of
> D-15 and D-22 before storing real user data. If these conditions cannot be met, the approved
> fallback is application-level XChaCha20-Poly1305 AEAD (Option B), which must be decided
> before schema v1 freeze. This approval records the decision direction only; no encryption
> implementation is claimed to exist, schema v1 is not frozen by this approval, and ADR-0011
> must be updated and accepted before implementation proceeds."

*(If the owner rejects both options, D-07 remains Open and schema v1 must remain unfrozen; the
provisional plaintext store must not be used for real user data.)*

---

## 4. D-15 — Secret-storage fallback

### 4.1 Existing status

**Open** — "Open — S-3 evidence recorded". S-3 measured Argon2id costs (19 MiB/t2/p1 33.4 ms;
64 MiB/t3/p1 166.4 ms; 256 MiB/t3/p1 690.6 ms) and an 88-byte passphrase-wrapped key blob
format; no decision. M1-06 implements only non-gated parts: `SecretStore` port/types and
fail-closed `UnavailableSecretStore`; OS keychain/Secret Service integration and the headless
fallback UX are gated; `PlatformCapabilities` reports `SecureStorage` unsupported. D-15 is
required before M1-06 completion and M6-02; D-21 local-admin token storage depends on it.
[DOC: OPEN_DECISIONS D-15; WP-R2 §5; PHASE_1_BACKLOG P1-M1-06/P1-M6-02]

### 4.2 Original requirements

- **Keys never live with the data they protect:** device private keys, host private key, data
  key, tokens and pairing secrets must not be stored in SQLite, config files, logs, argv or
  exports; OS secure storage is the default; where unavailable, the user is told and chooses
  a fallback. [DOC: SECURITY_RESEARCH §1.6; STORAGE_DESIGN §2.5; DATA_FLOW §5/§7; THREAT_MODEL
  A4/A5/A6 §6.2]
- **Secrets covered:** Hugging Face/API tokens; database data key (D-07); host Ed25519 private
  key; device Ed25519 private key (client-side); pairing secrets/short codes (memory-only,
  never persisted per S-2); local-admin credential/token (D-21, S-2 Option A); recovery
  material (D-22). [DOC: S-2 §2.2/§2.3/§4; S-3 §2.5]
- **Platform reality:** Windows, Linux and macOS must be supported; Linux headless may lack
  an unlocked Secret Service; smallest-platform capability must be honestly reported;
  `SecretStore` trait + capability reporting (`OsKeychain | FileFallback | None`); no plaintext
  key files; pairing secrets stay in memory. [DOC: STORAGE_DESIGN §7; INTERFACE_CONTRACTS §4;
  PHASE_1_BACKLOG P1-M1-06]
- **Options named in the register:** passphrase-wrapped key (Argon2id) vs unencrypted mode
  with visible warning vs refuse to run encrypted; no decision yet. [DOC: OPEN_DECISIONS
  D-15]

### 4.3 Technical alternatives

| Option | Description / platforms | Evidence |
|---|---|---|
| **Native OS credential stores** | **Windows:** DPAPI (`CryptProtectData`, typically same user/computer; user/machine scope), Credential Manager, CNG key storage providers (software or hardware-backed where configured; Windows Hello/TPM where available). **macOS:** Keychain (login keychain on macOS; data-protection Keychain access classes/ACLs with user-presence/passcode/biometric controls; Secure Enclave isolated hardware subsystem for supported keys). **Linux desktop:** Secret Service D-Bus API (GNOME Keyring, KWallet; collections/items/sessions, locking/unlocking/prompts; `plain` or DH session transfer); kernel keyring (ephemeral/session-scoped, not durable); TPM 2.0 (optional hardware-backed, non-uniform). | Microsoft Learn DPAPI/CNG, Apple Platform Security Keychain/Secure Enclave, freedesktop Secret Service spec [VERIFIED 2026-12-25]; S-2 §4; THREAT_MODEL §6 |
| **Application-level encrypted storage with passphrase-wrapped key** | Versioned Argon2id key derivation + XChaCha20-Poly1305 wrapping of a random 256-bit key/secret; wrapped blob (S-3 prototype 88 B = 16 B salt + 24 B nonce + 48 B wrapped) stored in an owner-only (0600/ACL) file outside the DB; atomic writes, AAD binding purpose/key-id/version, generic wrong-passphrase error, zeroized memory; measured KDF 33.4/166.4/690.6 ms at 19/64/256 MiB profiles (Linux x64). Works headless/service/portable; depends on user passphrase strength; offline guessing if blob+DB stolen; lost passphrase = unrecoverable; unlock friction. | S-3 §2.2/§2.5 [MEASURED]; OWASP/RFC 9106 [VERIFIED 2026-12-25] |
| **User-managed passphrase** | Same mechanism as wrapped-key: user supplies passphrase on host start/unlock; no OS keychain; strong passphrase required; can use OS keychain additionally to remember it. | S-3 §2.5; [RECOMMENDATION] |
| **Hardware-backed protection (TPM 2.0, Secure Enclave, Windows Hello, Keychain access control)** | Optional defense-in-depth where available; keys can be generated/wrapped/used with hardware isolation or user-presence policy; availability/API/UX differs per OS; arbitrary-symmetric-key import/storage is not uniformly supported (Secure Enclave is not a general arbitrary-secret store; Keychain remains the app API). Do not assume parity or make it the baseline. | Apple Secure Enclave/Keychain docs, Microsoft CNG/DPAPI docs [VERIFIED 2026-12-25]; S-2 §4; [UNCERTAIN] feature details |
| **Explicit unencrypted mode with visible warning** | Store key material in an owner-only file / no encryption; no OS protection; protection reduces to OS user permissions and same-user malware boundary (T-40/T-59); must be explicit, local-admin opt-in, persistent visible warning/status, audited, never silent, never described as encrypted-at-rest; keys still not placed inside SQLite or beside DB if avoidable. | S-3 §2.5; S-2 §3 residual; THREAT_MODEL T-40 |
| **Refuse to run encrypted mode** | Fail closed when no OS key source and no accepted fallback; safest but poor headless/service UX; permits passphrase fallback if offered; should apply to encrypted DB when no key source exists. | S-3 §2.5; [RECOMMENDATION] |
| **Abstraction** | Existing `SecretStore` port in `veyra-core::ports` (+ `SecretStoreCapability`) with `veyra-platform` OS implementations; platform-specific code only in `veyra-platform` (no `cfg(target_os)` leakage into core/engine/storage); `keyring` 4.2.0 is a candidate dependency (MIT OR Apache-2.0, MSRV 1.88 per S-3 metadata), not yet added. Capability probes + fake keychain tests. | VERIFIED ports/secret_store.rs; S-3 table; RUST_WORKSPACE_DESIGN §5 |

### 4.4 Advantages and disadvantages

- **OS stores (Windows/macOS/Linux desktop):** best UX when available; OS-user-bound and
  integrated with login/keychain; no custom crypto storage; unlocks with user session; blocks
  other OS users remotely depending on ACLs. Limits: same-user process can access under
  unlocked session (T-40/T-59 residual); service/headless/locked keychain may be unavailable;
  per-OS APIs/behaviors differ (Windows service account/machine scope, macOS keychain ACL/user
  presence, Linux Secret Service may be absent/locked or D-Bus unavailable; KWallet/GNOME
  keyring implementation differences); testing requires platform CI/fakes.
- **Passphrase-wrapped fallback:** works everywhere including headless; no native keychain
  dependency; uses already-licensed RustCrypto primitives; measured KDF cost reasonable at
  64 MiB/t3/p1; supports explicit unlock/lock; limits: user must remember passphrase, no
  automatic login integration, offline guessing if wrapped blob + encrypted data stolen
  (mitigated by strong passphrase + Argon2id/memory-hard parameters, but not eliminated),
  lost passphrase = unrecoverable, unlock prompts/UX/automation/service operation, KDF version/
  parameter migration needed, requires careful file permissions/ACL/atomic writes.
- **Explicit unencrypted mode:** zero friction, but offers no meaningful at-rest protection
  against same-user malware or disk theft of plaintext secrets; only acceptable as explicit
  degraded mode with warnings/audit for users who knowingly accept weaker protection; cannot
  be silently selected or mixed with claims of database encryption.
- **Refuse-to-run:** strongest security posture; may block headless deployments unless
  passphrase fallback is offered; should govern encrypted DB startup without key source.
- **Hardware-backed additions:** stronger against offline extraction where supported, but
  uneven availability and complexity; optional enhancement, not baseline requirement.

### 4.5 Security implications

- Applies to all secret categories: HF/API tokens (T-16), DB data key (D-07), host identity
  key (S-2/D-22), device private keys on clients, local-admin token (D-21/T-59), recovery
  materials (D-22); pairing secrets/short codes remain memory-only and zeroized (T-60; S-2).
- Same-user/OS-account compromise remains a residual across all D-15 options (THREAT_MODEL
  assumptions §6.1–6.2); OS keychain and file fallback do not stop it; document honestly.
- Service unlock: DPAPI machine scope/CNG/TPM or passphrase-wrapped key may be needed for
  headless services; Secret Service may be locked/unavailable; capability reporting must be
  truthful and never claim `OsKeychain`/encrypted protection when unavailable.
- Passphrase-wrapped blob security: salt per blob, fresh random nonce, XChaCha20-Poly1305,
  AAD binds purpose/key-id/version, constant/zeroized memory, generic error (no passphrase
  oracle), atomic owner-only file with no symlink following, no key near DB, versioned KDF
  profile allowlist (reject untrusted/oversized parameters), retry/lockout UX (avoid turning
  prompt into a local DoS oracle; limit attempts; document offline-guessing risk). Argon2id
  is the memory-hard KDF recommended by RFC 9106; OWASP minimum 19 MiB/t2/p1; S-3 baseline
  64 MiB/t3/p1 measured 166.4 ms — recommend versioned default 64 MiB/t3/p1 with benchmark
  calibration per platform and explicit constrained profile floor (not below 19 MiB/t2/p1).
  RFC 9106's second-recommended profile uses t=3, p=4 and 64 MiB; S-3 measured p=1/p=4 both
  ~164–166 ms on test host; p=1 is chosen for simplicity and must be benchmarked on all targets.
- Explicit unencrypted mode reduces protection to file/OS-user permissions; must display
  persistent warning, record audit/downgrade, and refuse claims of encryption-at-rest; crash
  dumps/swap/process memory remain unprotected in all modes (honest limitation).
- Recovery material under D-22 should not be stored in plaintext fallback; only in
  user-encrypted recovery/identity backups.

### 4.6 Cross-platform implications

- **Windows:** DPAPI `CryptProtectData` data can normally be decrypted by the same user on
  the same computer; Credential Manager/DPAPI are standard for per-user secrets; CNG key
  storage providers support software/hardware-backed keys; Windows service contexts may use
  machine scope/service account; verify behavior in real Windows 11 CI/runtime (M7-06). TPM/
  Windows Hello availability must not be assumed.
- **macOS:** login Keychain available for user session; data-protection Keychain classes/ACLs
  and Secure Enclave exist on Apple platforms; macOS keychain lock state and app signing/
  entitlements affect access; real Apple Silicon verification required (M7-06); Secure Enclave
  is hardware-isolated for supported key operations, not a general arbitrary-secret vault.
- **Linux:** desktop sessions usually offer Secret Service via GNOME Keyring/KWallet when
  D-Bus session is active and unlocked (specification is a D-Bus API with collections/items/
  sessions, locking/unlocking/prompts; `plain` vs DH session algorithms); headless/minimal/
  service sessions commonly lack a usable Secret Service; kernel keyring is session/ephemeral
  and not durable; TPM 2.0 is optional/ununiform. D-15 exists primarily for this gap.
- **Mobile (Phase 3/D-24):** iOS Keychain/Android Keystore via native PlatformServices boundary
  is future work; keep `SecretStore` port OS-neutral; do not claim mobile support now.
- Cross-platform abstraction: keep `SecretStore` sync port in core and implement OS backends
  in `veyra-platform` behind a feature flag; capability detection must report exact state;
  tests use fake keychain + Linux headless capability path (M1-06 exit criterion).

### 4.7 Licensing implications

- OS credential APIs (Windows DPAPI/Credential Manager/CNG/CNG KSP, macOS Keychain/Secure
  Enclave, Linux Secret Service via D-Bus/GNOME Keyring/KWallet) require no additional Veyra
  license exception (platform OS APIs/implementations). If `keyring` crate 4.2.0 is adopted,
  S-3 metadata lists MIT OR Apache-2.0 (already in allowlist; verify dependency tree/features
  with `cargo deny check` when added; not added now). [DOC: S-3 table; VERIFIED `deny.toml`]
- Passphrase-wrapped fallback reuses already-licensed RustCrypto crates (`argon2`,
  `chacha20poly1305`, `zeroize`, `getrandom`) which are in the workspace/allowlist; no SQLCipher
  license implication for D-15 itself (D-07 Option A still requires its separate exception).
- No new cryptographic dependencies are added by this brief.

### 4.8 Implementation complexity

- **Medium.** Components: OS backends in `veyra-platform` (Windows DPAPI/Credential Manager/
  CNG backend; macOS Keychain; Linux Secret Service via `keyring` or native D-Bus crate; probe/
  capability detection; fallback if locked/unavailable; fake keychain for tests); passphrase-
  wrapped key blob module (format version, Argon2id profile allowlist, salt/nonce generation,
  XChaCha20-Poly1305 encrypt/decrypt with AAD, atomic 0600/ACL file I/O, generic errors,
  zeroization, parameter upgrade path); prompt/unlock UX and local-admin authentication
  integration (D-21/M6-02); capability reporting; tests for set/get/overwrite/delete/redaction,
  wrong passphrase, tamper, missing keychain, headless path, lockout behavior; M1-06 accepts
  Linux headless capability path; M6-02 host identity/local-admin storage.
- **Buildable before D-15 approval:** finished `SecretStore` contract/fakes/capability honesty
  already exist; OS backends/wrapped-blob format could be prototyped behind feature gates but
  must not be wired or claimed until D-15 is approved (M1-06 completion blocked).
- No schema change in storage crate for D-15 except possible pre-freeze `host_identity.key_storage`
  label decision (see §3.9/§6).

### 4.9 Compatibility with existing code

- `SecretStore`, `SecretKey`, `SecretBytes`, `SecretStoreCapability`, `PlatformError` already
  exist in `veyra-core`; `UnavailableSecretStore` implements fail-closed behavior and
  `capability_report` maps `FileFallback`/`None` to `Unsupported`; `PlatformCapabilities::detect`
  reports `SecureStorage` unsupported; fake keychain tests exist in `veyra-platform`.
  [VERIFIED `crates/veyra-core/src/ports.rs`, `crates/veyra-platform/src/secret_store.rs`]
- `host_identity` schema stores `key_storage` with CHECK `('os_keychain','file_fallback')`; if
  passphrase-wrapped keys need a distinct label (or key version/key-check metadata), decide
  before schema v1 freeze; no schema change made here. `KeyStorage::FileFallback` is a label,
  not an implementation. `Storage` crate must remain independent of `veyra-platform`; key
  retrieval needs a core port or caller-supplied key source.
- D-21 local-admin token design (S-2 Option A) expects `SecretStore` and D-15 fallback;
  M6-02 must surface fallback strength honestly. Pairing secrets remain in memory only.
- Existing `VYRARCH1` archive uses the same Argon2id/XChaCha primitives for archive passphrases;
  D-15 wrapped-key format should version/domain-separate artifacts (different salt/AAD/purpose
  labels), not reuse archive ciphertext directly as key storage.

### 4.10 Recommended option

**OS secure storage first** (Windows DPAPI/Credential Manager/CNG-backed; macOS Keychain;
Linux Secret Service/GNOME Keyring/KWallet where available), implemented behind the existing
`SecretStore` port with honest capability reporting; **headless/unavailable/locked fallback =
versioned Argon2id + XChaCha20-Poly1305 passphrase-wrapped key blob** in an owner-only file
outside the database (atomic, 0600/ACL, header/salt/nonce/AAD/version, generic error,
zeroization; KDF profile allowlist with baseline 64 MiB/t3/p1 and documented constrained floor
not below OWASP 19 MiB/t2/p1, benchmark-calibrated); **encrypted storage fails closed when no
key source is available**; **explicit unencrypted/degraded mode** only as a visible,
local-admin-opted fallback with persistent warning and audit (never silent, never described as
encrypted-at-rest) — the owner may tighten this to refuse-only; **pairing secrets remain
memory-only**; local-admin token and host/device keys follow the same policy; recovery
materials only in user-supplied encrypted recovery backups (D-22). Hardware-backed platform
features (TPM/Windows Hello/Secure Enclave/Keychain access controls) are optional
defense-in-depth where available, not baseline parity requirements. [RECOMMENDATION; aligns
S-2/S-3 and both reviews, with stricter fail-closed formulation]

### 4.11 Reasons for recommendation

- Preserves the strongest OS-provided protection and UX where available; gives a deterministic,
  cross-platform headless path with standard audited primitives already in the workspace; avoids
  silent plaintext fallback and honest capability claims; supports service contexts; keeps the
  extension point compatible with future platform features/mobile D-24.
- Directly satisfies existing port/tests/M1-06 architecture and D-21/M6-02 needs without
  forcing identical OS capabilities.
- Passphrase-wrapped KDF profile can be versioned and benchmarked; S-3 measured acceptable
  costs on target hardware and OWASP/RFC 9106 support Argon2id with a clear minimum.

### 4.12 Remaining uncertainty

`[UNCERTAIN]` exact behavior of Windows keychain/DPAPI in service/session contexts; macOS
Keychain ACL/user-presence/Secure Enclave capabilities and signing requirements; Linux Secret
Service availability/locking across GNOME/KWallet/other desktops and headless systems;
`keyring` crate feature set/dependency footprint and CI build; whether hardware-backed keys
(TPM/Hello/Secure Enclave) are in Phase 1 or later; exact KDF profile(s), calibration target,
prompt cadence/retry/lockout, passphrase change/rotation; file fallback path/permissions
Windows ACL details; key label/schema representation before freeze; how recovery material is
excluded from fallback; mobile D-24; user adoption of passphrases.

### 4.13 Proposed exact owner approval wording (not applied by this brief)

> **D-15 (proposed owner approval):** "Owner approves D-15 policy: OS secure storage
> (Windows DPAPI/Credential Manager/CNG, macOS Keychain, Linux Secret Service where available)
> is the primary SecretStore backend. Where OS secure storage is unavailable, locked, or
> unsuitable (including headless Linux/service contexts), the supported fallback is a
> versioned passphrase-wrapped secret using Argon2id and XChaCha20-Poly1305 stored in an
> owner-only file outside the database, with explicit unlock and irrecoverability warnings.
> Encrypted data fails closed when no key source is available. An explicit unencrypted/degraded
> mode is permitted only as a visible, local-admin-opted fallback with a persistent warning
> and audit event, never silently and never described as encrypted-at-rest. Pairing secrets
> remain memory-only. Platform-specific implementations, KDF parameters, UX details and the
> D-21/D-07/D-22 consequences remain subject to those decisions and milestones; this approval
> implies no implementation." *(Stricter alternative: replace the explicit-degraded-mode
> sentence with "Protected operations refuse to run rather than store secrets unencrypted.")*

---

## 5. D-22 — Cryptographic key recovery

### 5.1 Existing status

**Open** — "Open — S-2/S-3 analysis recorded". S-2/S-3 analysis: certificate can be derived
from stored host key; key rotation/recovery and backup fresh-host key recovery semantics
remain open; no escrow designed. No host-key backup/escrow/rotation/certificate-repair or
fresh-host restore exists; backups exclude private/data keys; host key loss/reinstall changes
`HostId`/SPKI and invalidates paired device pins; device key loss requires re-pair. D-22 is
needed at S-2/M6/M7 (host lifecycle before M6-02/M6-03; data-key recovery/fresh-host restore
before M7-01/M7-02). [DOC: OPEN_DECISIONS D-22; S-2 §5; S-3 §2.5; WP-R2 §10]

### 5.2 Original requirements

- **Local-first/no cloud core** (ADR-0004) and **centralized host** (ADR-0003): no hosted
  account/admin recovery service; recovery must be user-controlled/offline. [DOC: ADR-0003/
  ADR-0004]
- **Keys and data separation:** per-host random 256-bit data key in OS secure storage; host
  Ed25519 private key in secure storage; private keys/data keys never in SQLite, exports or
  standard backups; pairings/sessions/tokens not exported. [DOC: STORAGE_DESIGN §2.5/§8;
  S-2 §2.2/§5; S-3 §2.5]
- **Backup/restore & key loss:** backups exclude model files by default and list identities;
  host identity key loss or delete-all/reinstall changes HostId/SPKI and invalidates paired
  device pins — devices must re-pair; host key backup/escrow is open (D-22); backups exclude
  private keys unless user explicitly chooses an encrypted identity backup (D-22); fresh-host
  restore semantics open; delete-all should delete keys so ciphertext is unrecoverable with
  honest limits on backups/snapshots (T-48). [DOC: STORAGE_DESIGN §8; THREAT_MODEL T-48/T-61;
  S-3 §2.4/§2.5]
- **Recovery vs identity distinction:** recovery of encrypted data (data key/archive) and
  recovery of host/device identity are different; no undocumented backdoor; device private
  keys are never backed up (loss = revoke + re-pair); host identity rotation/reset changes
  HostId and requires re-pair; clients hard-fail on pin/HostId change (no TOFU). [DOC: S-2
  §5; THREAT_MODEL T-61]
- **Gate expectations:** M7-02 backup/restore (passphrase-encrypted archive), export archive,
  delete-all confirmation/honest limits, host key loss/re-pair documented; M7-01 key
  management/rotation tests; M7-04 security suite key rotation/repair; ADR-0011 compliance
  key rotation preserves data, exports exclude keys/tokens. [DOC: PHASE_1_BACKLOG P1-M7-01/
  P1-M7-02/P1-M7-04; ADR-0011]

### 5.3 Technical alternatives

| Option | Description | Trade-offs |
|---|---|---|
| **Default explicit irrecoverability (no recovery)** | No automatic backup/escrow; losing host key/data key/archive passphrase = permanent loss (host can be reset, devices re-pair; encrypted data unrecoverable). | Strongest no-backdoor posture, simplest, matches local-first; poor UX/data-loss risk; must be documented honestly; requires high-quality backup guidance and warnings. |
| **User-managed recovery passphrase** | User-supplied passphrase encrypts recovery context/key material (e.g., identity/data key backup) with versioned Argon2id+XChaCha20-Poly1305; independent salt/nonce/AAD. | Works offline/cross-platform; user responsibility; offline brute-force if backup + weak passphrase stolen; lost passphrase unrecoverable; unlock friction; KDF params/versioning. |
| **Recovery key** | High-entropy random key generated/displayed (QR/printable/text file) by host; user stores separately; wraps data/host key. | Strong against guessing; usability/storage risk (lost key); no memorized passphrase; must be output/transfer securely and never logged/argv; optional UX complement to passphrase backup. |
| **Encrypted backups** | Existing `VYRARCH1` archive protects full DB snapshot with user passphrase; for fresh-host restore of an encrypted DB (D-07) it must also carry/passphrase-wrap the DB data key or a backup-specific key; restore validation/migration at M7-02. | Practical user backup path; archive includes sensitive memory/ephemeral tables inside ciphertext; archive passphrase loss = data loss; backup staging plaintext snapshot (T-48) until hardened; restoring to another host must not bypass identity/pinning. |
| **Device-to-device recovery** | Paired device holds copy of host key/data key and transfers to new host/device. | Needs new protocol/authorization/revocation semantics; increases attack surface and expands into distributed architecture; not in Phase 1; future ADR required. |
| **Administrative/cloud escrow** | Hosted service or admin-held recovery key. | Contradicts local-first/no-cloud ADR-0004; escrow holder can impersonate host/decrypt data; requires explicit trust/legal design; **not recommended / rejected for Phase 1** (would be a controlled backdoor risk). |
| **Local-admin reset/re-pair** | Explicit local-admin command discards old host identity/key, generates new key/HostId/SPKI, revokes all devices, emits `host_identity_changed`, requires re-pair; certificate re-derived from stored key; key exists/DB row missing → regenerate row; key missing/row exists → fail closed. | Necessary identity-lifecycle flow regardless of data recovery; does **not** recover old encrypted data or old pins; simple/auditable; no Phase 1 in-place host key rotation (rotation = reset + re-pair). |
| **Data-key rotation/rekey** | SQLCipher `PRAGMA rekey` (Option A, verified ~24–29 ms/3 MB) or full re-encryption (Option B); requires exclusive access/backup coordination; key version/key-check metadata; rotation cadence open. | Needed for compromise/periodic rotation; not in-place host identity rotation; increases recovery-material/backup coordination; not Phase 1 UI. |
| **Certificate repair** | Regenerate host certificate deterministically from stored host Ed25519 key; SPKI pin stable; no re-pair. | Already implied by S-2 design; no recovery of lost key; low complexity. |

### 5.4 Advantages and disadvantages

- **Default irrecoverability:** strongest guarantee/no backdoor/no escrow; requires clear
  warnings and backup guidance; users can lose data after keychain wipe/disk loss.
- **User passphrase-encrypted identity/data backup:** practical user-controlled recovery with
  no server; risks are passphrase weakness/offline guessing, backup file theft (contains host
  key ± data key), forgotten passphrase, version/format drift; must be opt-in, explicit
  local-admin action, excluded from standard backups/exports, audited.
- **Recovery key:** high entropy avoids weak-passphrase guessing; harder for users to store;
  must avoid print/screenshot/log leakage; could be offered as an optional format/export.
- **Encrypted backups/data-key wrap:** makes fresh-host restore feasible; requires clear
  distinction from host identity; double-encryption interactions (archive passphrase + DB
  key) and restore-time key validation; no backdoor.
- **Device-to-device/admin escrow:** not recommended now; device-to-device expands scope;
  escrow creates impersonation/data-access risk and conflicts with local-first.
- **Reset/re-pair & cert repair:** necessary and low-risk when explicit/local-admin/audited;
  does not recover old data; honest UX required.

### 5.5 Security implications

- **Threat mapping:** T-61 host/device key loss/wipe/compromise/cert expiry; T-48 secure
  deletion not guaranteed (delete keys so ciphertext unrecoverable; backups/snapshots cannot
  be recalled); T-40/T-41 physical/local protection assumptions; T-44 recovery backup
  supply-chain/format; T-60 QR/pairing secret handling; T-59 local-admin authorization for
  reset/export/rescue actions.
- **No backdoors:** no automatic escrow, no server recovery, no hidden/master key; every
  recovery path must be explicit, user-controlled, documented, authenticated as local admin
  or originating user, and audited (without secrets). Never derive data keys deterministically
  or store key material in SQLite/logs/exports.
- **Identity security:** host key recovery backup is equivalent to host impersonation + device
  pin compromise if stolen; protect with strong passphrase, offline storage warning, local-
  admin-only creation/restore, and explicit revocation/re-pair if compromised. Losing host key
  must fail closed (no silent new identity under same HostId); clients hard-fail on identity
  change. Host identity reset revokes all devices and emits audit; device key loss revokes/
  re-pairs only that device. Recovery artifact must not bypass pairing or scope checks.
- **Data security:** data key loss = unrecoverable unless user-held recovery copy exists;
  passphrase/recovery key theft = data compromise; recovery artifacts contain sensitive
  database data/key material and need encryption/zeroization/permission hygiene; offline
  guessing depends on Argon2id profile + passphrase/recovery-key entropy; backup archive is a
  full DB snapshot (sensitive memory/ephemeral tables inside ciphertext; excludes keys).
- **Delete-all:** destroy all keys (and tell user backups/copies/snapshots may persist; T-48);
  optional recovery artifacts are user-owned offline files — document that Veyra cannot erase
  them; do not silently retain escrow.
- **Correctness:** distinguish wrong key from corrupt DB (key-check metadata; S-3); validate
  restore schema/migrations/checksums before exposing data; transaction/atomic restore;
  rekey needs quiesce/exclusive access; audit reset/restore/rotation.

### 5.6 Cross-platform implications

- Recovery format/UX can be platform-independent (passphrase prompt, encrypted file/QR/paper
  key); OS credential backup/restore differences (Keychain migration, DPAPI user/machine
  scope, Linux Secret Service lock/absent) mean recovery cannot rely on OS keychain export.
- File permissions/ACL handling differs (Unix 0600 vs Windows ACL/DPAPI); user-selected
  offline location; avoid default cloud-synced folders or warn if chosen; signing/notarization
  not required for data files; mobile (D-24/Phase 3) may need Keychain/Keystore-backed recovery
  UX and platform share sheets; no cloud escrow across platforms.
- Real Windows 11/macOS 14+ Apple Silicon recovery/restore testing remains M7-06; S-3/S-2 were
  Linux/read-only.

### 5.7 Licensing implications

- No new crypto licensing needed if recovery uses existing workspace primitives (Argon2id,
  XChaCha20-Poly1305, zeroize, getrandom, Ed25519 in S-2) and existing `VYRARCH1` framing or a
  new versioned archive format; no cloud escrow service license. SQLCipher license exception
  remains D-07-specific (if Option A). Open format documentation is compatible with
  Apache-2.0 core. No `age` dependency required.
- Any future hardware-backed recovery (TPM/Secure Enclave/Keychain) uses OS APIs; verify
  `keyring`/platform dependency licenses when added (S-3 lists keyring MIT OR Apache-2.0).

### 5.8 Implementation complexity

- **Medium.** Identity reset/re-pair/cert-repair flows integrate with M6-02/M6-03/S-2 work;
  fail-closed detection of key/DB mismatch, explicit local-admin action, revocation/audit.
  Optional encrypted identity backup requires a format/version, Argon2id profile, strong
  warnings, local-admin creation/restore UX, tests for wrong passphrase/tamper/zeroization,
  exclusion from standard backups/exports. Data-key recovery in backups requires a
  passphrase-wrapped data-key record inside authenticated archive (or backup-specific key
  wrap), versioning/key-check, restore validation/migration at M7-02; coordination with
  SQLCipher raw key/rekey (Option A) or field-AEAD key versioning (Option B). Rotation/rekey
  workflow/quiesce/cadence is additional. Device-to-device/admin recovery would be high
  complexity and out of scope.
- **Buildable before D-22 approval:** fail-closed host key reset/re-pair/certificate derive
  design and local-admin flows are part of M6-02/M6-03 (blocked by S-2/D-06/D-21 too);
  backup archive v1 exists; optional identity/recovery artifacts not started; no schema
  changes now.

### 5.9 Compatibility with existing code

- Existing `host_identity` table stores public metadata only; `key_storage` labels; no host
  private key in DB; no reset/recovery implementation. Existing `VYRARCH1` backup archive
  v1 has manifest + encrypted SQLite snapshot; no data-key wrap, no restore API; types
  `ArchiveManifest`/`ArchiveModelIdentity` and `verify_encrypted_backup` are current public
  API; optional recovery artifacts should not silently change v1 format (use versioned new
  kind/format at M7-02 if needed; not now). [VERIFIED `backup.rs`, `migrations SQL`]
- Existing `SecretStore`/`KeyStorage` mapping and D-15 fallback determine where host/data keys
  live; D-22 host-identity reset depends on `SecretStore` behavior; `KeyStorage::FileFallback`
  is a label only; if recovery introduces key-check/key-version metadata or key_storage label,
  settle before schema v1 freeze. [DOC: WP-R2 §5/§11; VERIFIED platform]
- Existing `delete`/export flows exclude keys; delete-all (M7-02) must delete keys and document
  limits; export/backup exclusions remain; no automatic key inclusion.

### 5.10 Recommended option

**Two-track policy (no backdoor/escrow):** [RECOMMENDATION]
1. **Default explicit irrecoverability; no automatic escrow, server recovery or device-to-device
   recovery in Phase 1.** Host identity key lifecycle: fail closed on key/DB mismatch; explicit
   local-admin reset creates new host key/HostId/SPKI, revokes all devices and requires
   re-pair; key exists/DB row missing → regenerate row; cert derived from stored key (cert
   repair keeps SPKI); no in-place host-key rotation in Phase 1; device key loss = revoke +
   re-pair. Document re-pair and honest non-recoverability.
2. **Opt-in, user-initiated recovery artifacts:** (a) fresh-host restore of encrypted data
   requires the user-supplied archive passphrase and a passphrase-wrapped data key carried
   inside the authenticated backup archive (or backup-specific key wrapping), specified in
   M7-02 consistently with D-07/D-15; (b) an optional **user-initiated passphrase-encrypted
   identity backup** (local-admin action, strong KDF, independent salt/nonce/AAD/version,
   explicit warnings, audited) may contain the host identity private key and — only if D-07
   uses a separate data key — that data key; excluded from standard backups/exports and never
   automatic. Recovery keys/passphrases are user-managed; offer high-entropy recovery-key
   option later if UX requires (remaining uncertainty).
3. **Rotation/rekey:** host key rotation = reset + re-pair; data-key rotation/rekey supported
   later via SQLCipher rekey or Option B re-encryption with backup/recovery updates; cadence
   open; delete-all destroys keys (T-48 limits documented).

### 5.11 Reasons for recommendation

- Preserves local-first/no-cloud core and avoids any escrow/backdoor or host-impersonation
  risk; gives users explicit, understandable control over recovery vs irrecoverability; honest
  about T-48/T-61; separates identity recovery (reset/re-pair) from data recovery (backup
  passphrase + wrapped data key); compatible with D-07 Option A/B and D-15; incremental
  implementation fits M6/M7 gates.

### 5.12 Remaining uncertainty

`[UNCERTAIN]` exact contents/format of optional identity backup (host key ± data key; cert
derived; no device/pairing keys), whether recovery key UX is needed in addition to passphrase,
fresh-host backup restore workflow/format/versioning and validation, data-key wrap design
inside archive (passphrase-wrapped data key vs backup-specific key), interplay with SQLCipher
rekey/Option B envelope versions, rotation cadence/triggers, delete-all handling of offline
recovery artifacts, future distributed/device-to-device recovery (requires new ADR), mobile
D-24 recovery policy, legal/privacy copy for irrecoverability warnings, real-OS restore
evidence (M7-06).

### 5.13 Proposed exact owner approval wording (not applied by this brief)

> **D-22 (proposed owner approval):** "Owner approves D-22 policy: default to explicit
> irrecoverability with no automatic escrow, hosted recovery, administrative recovery or
> undocumented backdoor. Host identity key/DB mismatch fails closed and requires an explicit
> local-admin reset that creates a new host key/HostId/SPKI, revokes all devices, requires
> re-pairing and records an audit event; certificates are derived from the stored host key;
> there is no in-place host-key rotation in Phase 1, and device key loss is handled by
> revocation and re-pairing. User-initiated recovery is permitted only as documented opt-in
> artifacts: an optional passphrase-encrypted identity backup containing the host private key
> (and, only if D-07 introduces a separate data key, that key), excluded from standard backups
> and exports; and, for fresh-host restore of encrypted data, a passphrase-wrapped data key in
> the backup archive to be specified in M7-02 consistently with D-07 and D-15. No recovery
> implementation is implied by this approval; exact recovery UX/format and rotation details
> remain M7-02 work and require D-07/D-15 consistency before real user data."

---

## 6. Cross-decision analysis

### 6.1 Interaction matrix (mandatory)

| Combination | Compatibility | Consequences |
|---|---|---|
| **D-07 + D-15** | **Highly compatible if D-15 is key-source-first and fail-closed.** SQLCipher Option A needs a 256-bit key at connection open (raw key via `PRAGMA key = "x'<64 hex>'"` or passphrase KDF); D-15 supplies it from OS secure storage or versioned passphrase-wrapped blob. D-15's explicit unencrypted mode is **incompatible** with claiming D-07 encryption unless treated as a separate, clearly labelled degraded mode (no encrypted DB / visible warning / audit). Option B needs the same key source plus key-version/envelope design. | Deciding D-15's data-key storage policy with D-07 avoids a DB that cannot be opened headlessly or keys stored unsafely. Shared Argon2id/XChaCha20 primitives should use domain-separated formats/KDF contexts (not reuse archive ciphertext). Dependency/schema implications: D-15 key labels/key-check metadata should be settled before schema v1 freeze. Risk if inconsistent: SQLCipher DB created but no usable key source → fail-closed lockout, or silent plaintext fallback contradicting D-07; explicit downgrade without warning would break trust. |
| **D-07 + D-22** | **Compatible with default irrecoverability + opt-in recovery; coupled for data-key/backup semantics.** Option A (SQLCipher) has no recovery backdoor; `VYRARCH1` backup contains an encrypted DB snapshot, so fresh-host restore needs both the archive passphrase and the DB data key (e.g., passphrase-wrapped data key inside the archive/identity backup). Option B needs key-version/envelope metadata and re-encryption; rotations are more complex. D-22 host-identity recovery (fail-closed reset/re-pair/cert derive) is independent of D-07. | Losing the data key makes encrypted data unrecoverable unless user-held recovery material exists; losing archive passphrase loses archive. Key-check metadata is needed so wrong key is not mistaken for corruption/triggering destructive repair. Delete-all must destroy keys (and document backups/snapshots cannot be recalled). Schema freeze must account for key-version/key-check/key-storage label decisions (especially if inside schema; recommend key-check outside DB where possible). Inconsistent choices risk false recovery promises (backup restores without key) or escrow/backdoor. |
| **D-15 + D-22** | **Coupled for "lost/unavailable OS keychain" and recovery-material handling; otherwise separable.** A passphrase-wrapped key (D-15 fallback) can itself serve as user-held recovery material, but if stored next to the DB it is also an offline-guessing target; recovery backups need their own strong passphrase/KDF/salt/AAD and should not be plaintext in the fallback store. D-22 host identity reset/re-pair can be decided without D-15 (though key storage/reset uses SecretStore); D-22 data recovery depends on where D-15 stores the data key. | Lost/wipe/locked OS keychain is simultaneously a D-15 trigger (fallback/unavailable) and D-22 lost-key scenario; must define behavior (passphrase fallback prompts and/or reset/re-pair; no silent plaintext). Unencrypted degraded mode reduces protection of host key and recovery material, so warnings/audit and refusal of recovery claims are needed. Device private keys never recovered (revoke + re-pair). Local-admin token (D-21) strength depends on D-15 mode and gates reset/recovery actions. |
| **All three** | **Must form one coherent key hierarchy:** host Ed25519 private key + optional per-host data key in `SecretStore` (D-15: OS store primary, passphrase-wrapped fallback, fail-closed); DB encrypted with data key (D-07 Option A SQLCipher, or Option B); backups/exports passphrase-encrypted (`VYRARCH1`), with optional passphrase-wrapped data key inside authenticated backup for fresh-host restore; host identity reset/re-pair and optional user-initiated encrypted identity backup (D-22); no escrow. | Inconsistent choices produce one of: (1) "encrypted" DB with plaintext fallback/keys unprotected (T-40/T-59/T-61); (2) encrypted DB/archive that cannot be restored on fresh host or after keychain wipe; (3) wrong-key mistaken for corruption and destructive repair; (4) recovery/escrow paths that silently grant host impersonation/data access; (5) schema freeze with missing key-version/key-check/label representation. Before real user data and M7-01/M7-02, D-07 (schema freeze gate), D-15 (data-key storage/fallback) and D-22 data recovery must be consistent; D-22 host lifecycle part is required for M6-02/M6-03. |

### 6.2 Decisions that must be resolved together vs independently

- **Resolve together (or in explicit sequence D-07 → D-15 data-key → D-22 data recovery):**
  D-07 (encryption option/key format/key-check) + D-15 data-key storage/fallback (and unencrypted
  fallback semantics) + D-22 data-key recovery/fresh-host backup restore. All three affect
  the same data-key hierarchy and must be consistent before any real user data is stored, before
  M7-01/M7-02, and before schema v1 freeze if schema-visible metadata (key labels/key version/
  key-check location) is introduced.
- **Can be decided independently in part:** D-15's OS-platform backend policy, capability
  reporting, and headless prompt/fallback UX (needed for M1-06/M6-02) can be approved without
  choosing the DB cipher, provided its data-key clause is conditional on D-07; D-22's host
  identity reset/re-pair/certificate-derived-from-key lifecycle can be approved and implemented
  via M6-02/M6-03 independent of D-07, though key storage follows D-15. D-21 (local-admin auth)
  and D-06/S-2 (transport/pairing) remain separate decisions (D-21 depends on D-15 strength).
- **Implementation dependencies:**
  - D-07 Option A requires D-15 key source before encrypted DB open and D-22 data-key/restore
    semantics before fresh-host restore; ADR-0011 update/acceptance + license exception +
    cross-platform build verification before implementation/release (M7-01).
  - D-15 requires OS backend implementation/dependency choice and capability tests (M1-06),
    local-admin token integration (D-21/M6-02), passphrase-wrapped format/UX; must surface
    fallback honestly; `host_identity.key_storage` label/key metadata decision before schema
    freeze if changed.
  - D-22 host identity lifecycle requires M6-02/M6-03 pairing/session/reset flows (S-2/D-06/
    D-21), and data-key recovery requires backup archive/restore (M7-02) using D-07/D-15 key
    material; rotation/rekey tests M7-01/M7-04.
- **Migration dependencies:** current provisional plaintext schema v1 unfrozen and no real
  user data; Option A needs no schema redesign but key-check/key-label decisions before
  freeze; Option B requires envelope columns/FTS/search changes before freeze; no plaintext
  production migration is needed if encrypted storage ships from first real-data release; dev
  DB conversion tooling is out of scope/uncertain; backup `VYRARCH1` v1 stays compatible but
  fresh-host restore semantics need a new versioned capability (M7-02); existing provisional
  tests/data are non-sensitive only.
- **Security risks from inconsistent choices:** silent unencrypted fallback while claiming
  encryption; unprotected key storage; unrecoverable backups/data; wrong-key/corrupt confusion;
  identity escrow weakening SPKI pinning; passphrase/recovery key reuse across storage and
  recovery artifacts; D-15 file fallback weakening local-admin auth (D-21); storage of
  sensitive data before D-07; delete-all not deleting keys/offline recovery copies; assuming
  FDE/platform keychain parity across OSes.

### 6.3 Required-before gates (canonical; no new gates invented)

| Gate | Required decision | Canonical basis |
|---|---|---|
| **M1-06 completion / M6-02** | **D-15** (OS secret-store implementations, capability reporting, headless fallback UX); D-21 local-admin auth before M6-02/M6-04; D-06/ADR-0010 before M6 | OPEN_DECISIONS; PHASE_1_BACKLOG P1-M1-06, P1-M6-02; PHASE_0_READINESS §5; WP-R2 §10 |
| **M1-04 schema v1 freeze** | **D-07** (S-3 + D-07 resolved; D-03 condition). If D-07/ D-15 / D-22 metadata touches schema (`key_storage` labels, key-version/key-check columns), settle before freeze; no real user data before D-07 | ADR-0019; PHASE_1_BACKLOG P1-M1-04; PHASE_0_READINESS §5; OPEN_DECISIONS D-03 |
| **Wave 1B / M3** | D-07 (schema freeze prerequisite); D-18 provisional estimator constants before M3-08 (unchanged) | ADR-0019; PHASE_0_READINESS §5 |
| **M6 (host/pairing/SSE/CLI)** | D-06/ADR-0010 accepted (S-2) + D-21; D-15 before M6-02; D-22 host-key reset/re-pair/rotation/cert-repair lifecycle at S-2/M6 (host identity flows needed M6-02/M6-03) | PHASE_0_READINESS §5; OPEN_DECISIONS D-22; S-2 §5 |
| **M7-01 encryption** | D-07 (ADR-0011 accepted/updated), key management, D-15 fallback UX, file-level encryption scope; security tests; real-OS evidence M7-06 | PHASE_1_BACKLOG P1-M7-01/M7-04/M7-06 |
| **M7-02 backup/restore** | D-22 data-key recovery/fresh-host restore + delete-all/host-key-loss docs; D-07/D-15 consistency | PHASE_1_BACKLOG P1-M7-02; S-3 §2.4 |
| **Phase 1 exit** | ADR-0009/0010/0011 accepted (or recorded fallbacks); D-01/D-02/D-03 approved; D-21/D-15 resolved before M6/M1-06; encryption implemented per approved ADR; security review; real Windows/macOS evidence | PHASE_1_BACKLOG §2 exit checklist |

No additional milestone gate is created by this brief. D-22 has two distinct dependency points:
its host-identity lifecycle part feeds M6-02/M6-03, while its data-key/backup-recovery part feeds
M7-01/M7-02; both are consistent with existing S-2/S-3 and backlog text.

---

## 7. Recommended overall decision sequence

1. **Decide D-07 first (or jointly with the D-15 data-key policy).** Choose Option A
   (SQLCipher) conditionally with the license/attribution, cross-platform build, key-check,
   hardening and D-15/D-22 conditions above; if the native/license conditions are rejected,
   record Option B **before schema v1 freeze**. This unblocks planning for the M1-04 schema
   freeze and M7-01, but does not itself implement anything. Update/accept ADR-0011 (including
   fixing its stale "Phase 2 backups" wording) only through the owner decision process.
2. **Decide D-15 with/alongside D-07 (data-key clause aligned).** Approve OS secure store
   primary + passphrase-wrapped fallback + fail-closed encrypted storage + explicit opt-in
   degraded-mode policy (or stricter refuse-only). This unblocks M1-06 OS implementations and
   M6-02 local-admin token storage; ensure `key_storage` label/key metadata decisions are
   settled before schema v1 freeze.
3. **Decide D-22 in two parts:** (a) approve host identity lifecycle (fail-closed reset/
   re-pair/cert derived from key; no in-place rotation Phase 1) to unblock M6-02/M6-03; (b)
   approve default irrecoverability + optional user-initiated encrypted identity backup +
   passphrase-wrapped data key in backup archives for fresh-host restore, to be specified in
   M7-02 consistent with D-07/D-15.
4. **Then implement in canonical milestones:** M1-06 SecretStore OS backends/fallback and
   capability tests; M1-04 schema v1 freeze once D-07 (and schema-visible D-15/D-22 fields)
   are settled; M6-02/M6-03 host identity/local-admin/pairing/re-pair; M7-01 encryption/key
   management/rotation tests; M7-02 backup/restore/delete-all/recovery; M7-04 security suite;
   M7-06 real Windows/macOS evidence. No implementation starts from this brief alone.
5. **Keep honest residual risks documented** throughout: same-user malware (T-40), FDE
   reliance (T-41), no app-level secure erase (T-48), passphrase/recovery-key loss, backup
   staging plaintext, platform keychain/service differences, SQLCipher supply chain, and
   cross-platform evidence gaps.

---

## 8. Final report (owner-facing summary)

### Recommended D-07 decision

Approve **Option A — SQLCipher full-database encryption** via `rusqlite`
`bundled-sqlcipher` for the live database, plus **file-level XChaCha20-Poly1305 AEAD** for
future retained audio/attachments and the existing **passphrase-encrypted `VYRARCH1`
backup/export archive**; keep OS FDE and keychain as defense-in-depth (not the sole DB
control). Conditions: reviewed `deny.toml` license exception for `blessing`/`WTFPL` plus
NOTICE/About attribution; documented pinned `sqlcipher-src` supply-chain policy; verified
Windows/macOS builds and real-OS evidence (M7-06); key-check/key-version and hardening design;
D-15/D-22 resolved before real user data. **Fallback:** application-level XChaCha20-Poly1305
(Option B) selected **before schema v1 freeze** if Option A conditions fail. Do not freeze
schema v1 or store real user data before resolving D-07.

### Recommended D-15 decision

OS secure storage is primary (Windows DPAPI/Credential Manager/CNG; macOS Keychain; Linux
Secret Service/GNOME Keyring/KWallet where available). Where unavailable/locked/headless:
**versioned Argon2id + XChaCha20-Poly1305 passphrase-wrapped key** in an owner-only file
outside the DB (baseline 64 MiB/t3/p1, versioned profile, floor not below OWASP 19 MiB/t2/p1,
benchmark-calibrated; atomic 0600/ACL, AAD/version, generic error, zeroization); **encrypted
storage fails closed without a key source**; **explicit unencrypted/degraded mode only by
local-admin opt-in with persistent warning and audit, never silent/never claimed as
encrypted** (owner may tighten to refuse-only); pairing secrets stay memory-only; local-admin
token/host/device keys follow the same policy; recovery material only in user-encrypted
recovery artifacts.

### Recommended D-22 decision

**Default explicit irrecoverability; no automatic escrow, hosted/admin recovery or
undocumented backdoor.** Host identity key/DB mismatch fails closed; explicit local-admin
reset creates new key/HostId/SPKI, revokes all devices, requires re-pair; certificate derived
from stored key; no in-place host-key rotation in Phase 1; device key loss = revoke + re-pair.
Optional **user-initiated passphrase-encrypted identity backup** (host private key and, only if
D-07 has a separate data key, that key; excluded from standard backups/exports; strong KDF;
explicit warnings; audited); **passphrase-wrapped data key inside authenticated backup
archives** for fresh-host restore, specified in M7-02 consistently with D-07/D-15. No
device-to-device/admin recovery in Phase 1; future distributed architecture requires a new
ADR. Delete-all destroys keys with honest limits on offline backups/snapshots.

### Decision dependencies

- D-07 + D-15 data-key storage + D-22 data-key recovery/restore must be consistent before
  real user data and M7-01/M7-02; recommended order is D-07 → D-15 (data-key clause) → D-22
  data recovery (D-22 host identity lifecycle can proceed independently for M6).
- D-15 is required before M1-06 completion and M6-02; D-22 host lifecycle before M6-02/M6-03;
  D-07 before M1-04 schema v1 freeze, real user data, Wave 1B/M3 and M7-01; D-22 data-key/
  restore before M7-02. D-21/D-06 remain separate gates.
- No new milestone gates are introduced; see §6.3 for canonical citations.

### Immediate implementation consequences (if the owner adopts the proposed wording)

- **Nothing is implemented by this brief.** The current provisional plaintext schema v1,
  `VYRARCH1` archive and fail-closed `UnavailableSecretStore` remain unchanged; no dependencies
  or schemas change; D-07/D-15/D-22 statuses stay Open until the owner records approvals.
- After owner approval/record updates (ADR-0011 update/acceptance, OPEN_DECISIONS/status docs):
  M1-06 can implement OS `SecretStore` backends + passphrase fallback + capability tests; M6
  can implement host identity reset/re-pair/cert-derive and local-admin token storage (D-21
  decision still needed); schema v1 freeze can proceed once D-07 and schema-visible
  D-15/D-22 fields are settled; M7-01/M7-02 implement SQLCipher/key-check/hardening and
  backup/restore/recovery with cross-platform/security tests and real-OS evidence. License
  exception/attribution and Windows/macOS verification must land before relying on SQLCipher
  for real data/release.

### Remaining technical risks

- SQLCipher Windows/macOS/mobile builds, OpenSSL/vendored provider choice, native build/CI
  complexity and binary-size impact; license-exception/attribution and `sqlcipher-src`
  supply-chain trust/pinning (421.0.0 vs 422.0.0, SQLite minor skew); real deployment scale
  and rekey/concurrency/crash behavior; `cipher_memory_security`/extension-loading hardening;
  wrong-key vs corrupt-file UX/key-check design.
- Headless/service OS keychain behavior and `keyring`/D-Bus dependency footprint; passphrase
  UX/strength/offline guessing/loss; explicit unencrypted downgrade weakening T-40/T-59;
  backup staging plaintext snapshot and no secure-erase guarantee (T-48); same-user malware
  and FDE assumptions (T-40/T-41).
- Recovery artifact theft/impersonation if host key included; recovery passphrase/recovery-key
  loss; inconsistent D-07/D-15/D-22 choices causing unrecoverable repositories or false
  recovery promises; future mobile/distributed recoverability (D-24/new ADR); real Windows/
  macOS evidence remains M7-06 and is not yet available.

### Exact owner approvals required

The owner must record three explicit decisions (proposed wording in §3.13, §4.13, §5.13) and
the associated ADR/documentation updates:

1. **D-07** — conditional approval of Option A (SQLCipher + file-level XChaCha20-Poly1305 +
   passphrase archives) with conditions/fallback Option B before schema freeze; requires
   reviewed license exception/attribution and ADR-0011 update/acceptance by the owner.
2. **D-15** — OS secret-store primary + passphrase-wrapped Argon2id/XChaCha20 fallback +
   fail-closed encrypted storage + explicit opt-in degraded mode (or stricter refuse-only) +
   memory-only pairing secrets.
3. **D-22** — default irrecoverability/no escrow + host identity reset/re-pair/cert-repair +
   optional user-initiated passphrase-encrypted identity backup + passphrase-wrapped data key
   in backup archives for fresh-host restore (M7-02), with D-07/D-15 consistency before real
   data and no device-to-device/admin recovery in Phase 1.

Basis for these approvals: S-3/S-2 outcomes recorded in `OPEN_DECISIONS.md`; owner decisions
remain the only authority to move D-07/D-15/D-22 to Approved/recorded; this brief does not
approve them.

---

## 9. Sources and references

### Repository sources (read 2026-12-25 at HEAD `41bfa89`)

- `docs/OPEN_DECISIONS.md` (D-07, D-15, D-22; D-03/D-06/D-21 context)
- `docs/reviews/S-3_ENCRYPTION_SPIKE.md`, `docs/reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md`
- `docs/reviews/PHASE_1_WP_R2_STORAGE_REPORT.md`, `docs/reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md`, `docs/reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md`
- `docs/STORAGE_DESIGN.md`, `docs/THREAT_MODEL.md`, `docs/RISK_REGISTER.md`, `docs/SECURITY_RESEARCH.md`, `docs/INTERFACE_CONTRACTS.md`, `docs/DATA_FLOW.md`, `docs/ARCHITECTURE.md`, `docs/SYSTEM_COMPONENTS.md`, `docs/RUST_WORKSPACE_DESIGN.md`, `docs/PHASE_1_BACKLOG.md`, `docs/PHASE_0_READINESS.md`, `docs/ADR_INDEX.md`
- `docs/adr/ADR-0011-encryption-at-rest.md`, `ADR-0006-sqlite-system-of-record.md`, `ADR-0003-centralized-host-client-architecture.md`, `ADR-0004-local-first-no-cloud-core.md`, `ADR-0010-host-client-transport-discovery-pairing.md` (Proposed), `ADR-0019-phase1-scope-and-execution-waves.md`
- Implementation: `crates/veyra-storage/Cargo.toml`, `src/{lib,storage,backup,migrations}.rs`, `src/migrations/0001_initial.sql`, `crates/veyra-core/src/ports.rs`, `crates/veyra-platform/src/{secret_store,capabilities}.rs`, root `Cargo.toml`, `deny.toml`, `.github/workflows/ci.yml`

### External authoritative sources (accessed 2026-12-25)

- Zetetic — SQLCipher License (Community Edition BSD-style, attribution in user-accessible interface/materials; notices): https://www.zetetic.net/sqlcipher/license/
- Zetetic — SQLCipher API (`PRAGMA key`, raw 64-hex key, `PRAGMA rekey`, `cipher_memory_security` disabled by default, key options): https://www.zetetic.net/sqlcipher/sqlcipher-api/
- Zetetic — SQLCipher Design (PBKDF2-HMAC-SHA512 default 256,000 iterations, 16-byte salt, per-page HMAC, external providers OpenSSL/LibTomCrypt/CommonCrypto, memory locking/wiping claims): https://www.zetetic.net/sqlcipher/design/
- Microsoft Learn — `CryptProtectData` (DPAPI): https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata
- Microsoft Learn — CNG Key Storage and Retrieval: https://learn.microsoft.com/en-us/windows/win32/seccng/key-storage-and-retrieval
- Microsoft Learn — Credential Manager overview: https://learn.microsoft.com/en-us/windows/win32/secauthn/credential-manager
- Apple Platform Security — Keychain data protection: https://support.apple.com/guide/security/keychain-data-protection-secb0694df1a/web
- Apple Platform Security — The Secure Enclave: https://support.apple.com/guide/security/secure-enclave-sec59b0b31ff/web
- freedesktop.org — Secret Service API (0.2 draft, publication date 2026-11-20; D-Bus service/collections/items/sessions/locking/prompts): https://specifications.freedesktop.org/secret-service-spec/latest/
- NIST SP 800-57 Part 1 Rev 5 — Recommendation for Key Management: https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final
- OWASP — Password Storage Cheat Sheet (Argon2id minimum 19 MiB, t=2, p=1; salts/pepper): https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html
- IETF RFC 9106 — Argon2 Memory-Hard Function (Argon2id, recommended parameter profiles): https://www.rfc-editor.org/rfc/rfc9106

*Note: external sources were read for verification of public documentation facts on 2026-12-25;
no external content has been added to code or dependencies, and legal/license acceptance
remains an owner/legal decision.*
