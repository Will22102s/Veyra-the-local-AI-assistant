# Veyra — Security Decisions Approval Record and SQLCipher Licensing Verification

- **Status:** Owner approvals recorded 2026-12-25 — **D-15 approved**, **D-22 approved**, **D-07 conditionally approved (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed; schema v1 remains unfrozen)**. Governance/compliance task only; **no production encryption implementation is authorized by this record**.
- **Date:** 2026-12-25
- **Prepared by:** Primary agent; independent security-compliance and architecture reviews recorded in §7
- **Authority:** Project owner review and approval of the recommendations in [SECURITY_OWNER_DECISION_BRIEF.md](SECURITY_OWNER_DECISION_BRIEF.md), as recorded on 2026-12-25
- **Related:** [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [ADR_INDEX.md](../ADR_INDEX.md), [ADR-0011](../adr/ADR-0011-encryption-at-rest.md), [PHASE_0_READINESS.md](../PHASE_0_READINESS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [STORAGE_DESIGN.md](../STORAGE_DESIGN.md), [THREAT_MODEL.md](../THREAT_MODEL.md), [RISK_REGISTER.md](../RISK_REGISTER.md), [SECURITY_RESEARCH.md](../SECURITY_RESEARCH.md), [S-3 encryption spike](S-3_ENCRYPTION_SPIKE.md), [WP-R2 storage report](PHASE_1_WP_R2_STORAGE_REPORT.md), [WP-R3A cargo-deny verification](WP_R3A_CARGO_DENY_VERIFICATION.md), [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md), [licenses/README.md](../../licenses/README.md), [NOTICE](../../NOTICE), [deny.toml](../../deny.toml)

**Evidence labels:** `[VERIFIED]` = checked in the repository, Cargo registry sources, crates.io metadata, or official upstream files on 2026-12-25; `[LIMITATION]` = not verified or cannot be verified under this task's restrictions; `[RECOMMENDATION]` = proposed next step.

> **Post-approval implementation update (2026-12-25):** The separately authorized M1-06
> platform secret-storage package implemented D-15 and is **complete with conditions** — see
> [PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md).
> This update does not close D-07, accept ADR-0011, freeze schema v1, or implement D-22
> reset/recovery (M6/M7); the original approval entries and conditions below remain intact.

## 1. Owner approval record

The project owner reviewed [SECURITY_OWNER_DECISION_BRIEF.md](SECURITY_OWNER_DECISION_BRIEF.md) and recorded the following decisions on **December 25, 2026**:

| Decision | Owner approval | Recorded status | Traceability |
|---|---|---|---|
| **D-07 — Database encryption** | **CONDITIONALLY APPROVED**: SQLCipher Community Edition via `rusqlite`'s `bundled-sqlcipher`; XChaCha20-Poly1305 for future retained audio/attachments; existing `VYRARCH1` encrypted backup/export archive remains separate — subject to nine mandatory conditions | **Conditionally approved — NOT closed**; ADR-0011 remains **Proposed**; schema v1 **not frozen**; no encryption implementation authorized | [OPEN_DECISIONS.md](../OPEN_DECISIONS.md) D-07; [ADR-0011](../adr/ADR-0011-encryption-at-rest.md); [ADR_INDEX.md](../ADR_INDEX.md); §2/§5 below |
| **D-15 — Secret storage** | **APPROVED**: OS secure storage primary (Windows appropriate native secure storage, macOS Keychain, Linux Secret Service); versioned Argon2id + XChaCha20-Poly1305 passphrase-wrapped key fallback in an owner-only file outside the database; pairing secrets memory-only; production storage fails closed with no approved key source; plaintext is not an ordinary production fallback; any development-only unencrypted mode explicitly configured and clearly separated from production builds | **Approved (owner, 2026-12-25)** — implementation pending (M1-06/M6-02) | [OPEN_DECISIONS.md](../OPEN_DECISIONS.md) D-15; §3 below |
| **D-22 — Key recovery** | **APPROVED**: no central escrow; no undocumented recovery backdoors; host key mismatch fails closed; explicit local-admin reset creates a new key, HostId and SPKI; previously paired devices revoked and must re-pair; optional user-controlled encrypted identity backup is a future capability; database encryption keys, host identity keys, device identity keys and backup encryption keys kept separate; distinguish data restoration from host identity restoration | **Approved (owner, 2026-12-25)** — implementation pending (M6/M7) | [OPEN_DECISIONS.md](../OPEN_DECISIONS.md) D-22; §4 below |

**Scope and constraints observed:** this task records governance decisions, verifies licensing/notices, and updates canonical documents only. No encryption dependency was added; `Cargo.toml`, `Cargo.lock`, database schemas, `veyra-storage` code, the `VYRARCH1` archive format, milestones/gates unrelated to these decisions, completed spike reports, global OpenCode configuration and the Python Desktop Release Auditor were not modified. Existing implementation and Git history were preserved. ADR-0011 was **not** automatically accepted; the schema v1 freeze restriction remains in force. No unrelated owner decision was changed. Pre-existing uncommitted governance files from the prior brief task (the brief and its links) are included in this record's working set; no code or manifest changes are present.

## 2. D-07 status and remaining conditions

**Status: CONDITIONALLY APPROVED (owner, 2026-12-25) — Option A SQLCipher direction; NOT CLOSED; ADR-0011 remains Proposed; schema v1 is NOT frozen; the live database remains plaintext at rest and no real user data may be stored.**

Approved direction:

- **SQLCipher Community Edition** using `rusqlite`'s `bundled-sqlcipher` integration (intended candidate chain verified in §5).
- **XChaCha20-Poly1305** for future retained audio and attachment files.
- The existing passphrase-encrypted `VYRARCH1` backup/export archive remains separate from database encryption.
- SQLCipher licensing must **not** be treated as compliant merely because a copyright line was added; complete notices, conditions and disclaimers are required (§6).
- If the dependency audit identifies an unresolved licensing conflict, it is reported for owner review; **do not silently switch to Option B**.

Mandatory conditions and current status:

| # | Mandatory condition | Status at 2026-12-25 | Evidence / remaining work |
|---|---|---|---|
| 1 | Verify exact SQLCipher and `sqlcipher-src` dependency licensing | **Verified at candidate level** | `[VERIFIED]` `sqlcipher-src 421.0.0+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2` declares `MIT AND BSD-3-Clause AND blessing AND WTFPL` in Cargo.toml/crates.io metadata; source license files inspected (SQLCipher BSD-3-Clause-style, SQLite public domain/blessing, LibTomCrypt dual public domain/WTFPL, wrapper MIT); `rusqlite 0.44.0`/`libsqlite3-sys 0.41.0` MIT. The optional crate is not in `Cargo.lock` because the feature is not activated; re-verify from the lockfile when activated. |
| 2 | Inventory bundled components and their individual licenses | **Completed for the intended native configuration; provider-dependent caveats recorded** | `[VERIFIED]` SQLCipher 4.21.0 + SQLite 3.54.1 amalgamation in `sqlcipher-src`; LibTomCrypt 1.18.2 sources present in crate (not compiled by native `libsqlite3-sys` OpenSSL/CommonCrypto path); current Linux provider is system OpenSSL 3.5.5 (Apache-2.0); Windows requires `OPENSSL_DIR`/`libcrypto` or `bundled-sqlcipher-vendored-openssl`; Apple falls back to OS CommonCrypto without OpenSSL. See §5. Re-verify exact compiled components from the activated build. |
| 3 | Include required copyright notices, complete license text, conditions and disclaimers | **Notice structure and verbatim texts prepared; binary-distribution inclusion remains a release prerequisite** | `[VERIFIED]` [NOTICE](../../NOTICE) and [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) updated; verbatim upstream files in `licenses/sqlcipher/`, `licenses/openssl/`, `licenses/rusqlite/` with SHA-256 in [licenses/README.md](../../licenses/README.md). Full upstream texts are not abbreviated. SQLCipher is not yet linked/distributed; any binary distribution after activation must include these files and an accessible licensing location/GUI. |
| 4 | Record additional dependency notices | **Recorded for the SQLCipher chain and current wrapper crates** | `[VERIFIED]` wrapper MIT (`sqlcipher-src`), SQLCipher BSD-3-Clause, SQLite blessing, LibTomCrypt dual license, `rusqlite`/`libsqlite3-sys` MIT, and OpenSSL provider reference files; other-crate notice process in `THIRD_PARTY_NOTICES.md`. A complete lockfile-wide notice bundle for future releases remains release-engineering work. |
| 5 | Establish a narrowly scoped `cargo-deny` licensing policy | **Policy corrected and verified locally (WP-R3A); remote CI verification pending** | `[VERIFIED]` [deny.toml](../../deny.toml) now uses the cargo-deny 0.22.x package-spec form `exceptions = [{ crate = "sqlcipher-src@421.0.0", allow = ["blessing", "WTFPL"] }]`; the earlier invalid `version` key was rejected by cargo-deny 0.22.2 and removed; exact-version scope is preserved and global allowlist unchanged (no global `blessing`/`WTFPL`). `[VERIFIED]` [WP-R3A report](WP_R3A_CARGO_DENY_VERIFICATION.md): cargo-deny 0.22.2 (matching CI) installed; `cargo deny check` and action-style invocation pass (`advisories/bans/licenses/sources ok`, exit 0; informational unused-exception and 5 unused-allowance warnings); isolated fixtures confirm exact 421.0.0 accepted, 421.0.1/422.0.0 rejected, GPL-3.0-only rejected, and `blessing`/`WTFPL` on another crate rejected. `[LIMITATION]` remote CI requires the corrected config commit/push; SQLCipher remains inactive so the exception is intentionally unencountered in the actual graph. |
| 6 | Pin the selected dependency version | **Upstream exact pin verified; workspace activation/lockfile pin outstanding** | `[VERIFIED]` `libsqlite3-sys 0.41.0` has optional `[build-dependencies.sqlcipher-src] version = "=421.0.0"`; workspace Cargo.toml uses `rusqlite = { version = "0.44.0", default-features = false, features = ["bundled"] }`; `Cargo.lock` has `rusqlite 0.44.0` and `libsqlite3-sys 0.41.0` and no `sqlcipher-src`. `[LIMITATION]` Manifest/lock edits are prohibited in this task, so the optional crate is not yet recorded in `Cargo.lock`; activation must add the feature and commit the exact resolved lock entry. **S-3 note:** `sqlcipher-src 422.0.0` (SQLCipher 4.22.0/SQLite 3.55.0, published 2026-12-16) exists and may enter a lockfile via optional wasm paths; it is outside the `=421.0.0` exception, is not selected, and would require re-audit (plus a compatible `libsqlite3-sys`). Activation must verify the resolved lockfile and default-feature workspace CI graph contain only `sqlcipher-src 421.0.0+...`. |
| 7 | Complete key-check and cryptographic hardening design | **OUTSTANDING** | Not designed/finalized in this governance task. Must cover: key-check metadata outside the DB to distinguish wrong key from corrupt database (S-3 observed the same `file is not a database` error for both); raw-key handoff/zeroization without logging/argv; evaluation of `cipher_memory_security`; runtime disablement/test of extension loading (`SQLITE_ENABLE_LOAD_EXTENSION=1` is compiled in per S-3); SQLCipher stderr logging handling; `cipher_integrity_check` use; backup staging exposure. Complete and security-review before activation/M7-01. |
| 8 | Resolve D-15 and D-22 before real user data is stored | **Decision prerequisite satisfied 2026-12-25 (both approved); implementation remains pending** | D-15 and D-22 decisions recorded in §3/§4; their secure-storage, reset/re-pair and recovery implementations/tests remain M1-06/M6/M7 work. No real user data may be stored until all D-07 conditions are closed. |
| 9 | Preserve Windows/macOS build verification and M7 native evidence requirements | **Preserved; OUTSTANDING** | `[VERIFIED]` Requirement retained in backlog/readiness/report. S-3 verified Linux x64 only (system OpenSSL 3.5.5); Windows/macOS builds and M7-06 real Windows 11 + macOS 14+ Apple Silicon evidence remain required. Windows provider (`OPENSSL_DIR` vs vendored OpenSSL) and Apple CommonCrypto/OpenSSL behavior must be validated; `macos-15` CI is not M7 native evidence. |

Additional outstanding items not separate numbered conditions but required before D-07 closure/M7-01: supply-chain review of the third-party `sqlcipher-src` repackaging crate and update policy; exact OpenSSL/`openssl-src` version and notice audit if a vendored provider is selected; actual binary packaging/accessibility of notices; remote `cargo-deny` CI pass with the corrected config ([WP-R3A report](WP_R3A_CARGO_DENY_VERIFICATION.md)); key-check/hardening implementation tests; and an explicit owner/architect acceptance of ADR-0011 after conditions are resolved.

**Licensing conclusion:** No unresolved license incompatibility with the Apache-2.0 core was identified at candidate level. The identified issues are attribution/notice obligations, a narrowly scoped license exception for SQLCipher's crate expression, dependency pinning/activation, provider-specific OpenSSL notices, and supply-chain verification — not a conflict requiring a fallback. D-07 therefore remains **conditionally approved and open** until all conditions above are actually satisfied; any future unresolved conflict must be reported for owner review rather than switching to Option B.

## 3. D-15 approval

**Status: APPROVED (owner, 2026-12-25) — implementation pending (M1-06/M6-02).**

The owner approved the following secret-storage policy:

- **Primary secret storage:** Windows — appropriate native secure storage; macOS — Keychain; Linux — Secret Service.
- **Fallback when no approved key source is available:** versioned **Argon2id + XChaCha20-Poly1305** passphrase-wrapped key in an **owner-only file outside the database**.
- **Pairing secrets:** remain memory-only.
- **Failure behavior:** production storage **fails closed** when no approved key source is available.
- **Plaintext storage:** **not** an ordinary production fallback. Any development-only unencrypted mode must be explicitly configured and clearly separated from production builds.

Consequences and remaining work: this resolves the D-15 decision gate for M1-06 and removes the earlier open choice between passphrase-wrapped fallback and an unencrypted-with-warning mode. The current `veyra-platform` implementation remains the non-gated foundation only (`UnavailableSecretStore`, no OS keychain/file fallback); implementing platform backends, capability reporting, the versioned wrapped-key file format, fail-closed behavior, explicit development separation and tests is implementation work for a separately authorized package. No fallback or production plaintext mode was implemented here. D-15's decision resolution satisfies part of D-07 condition 8; the implementation/verification still must precede real user data.

## 4. D-22 approval

**Status: APPROVED (owner, 2026-12-25) — implementation pending (M6/M7).**

The owner approved the following key-recovery/reset policy:

- **No central escrow** and **no undocumented recovery backdoors**.
- **Host key mismatch fails closed.**
- **Explicit local-admin reset** creates a new key, HostId and SPKI.
- **Previously paired devices are revoked** and must re-pair.
- **Optional user-controlled encrypted identity backup** is a future capability.
- **Separate keys:** database encryption keys, host identity keys, device identity keys and backup encryption keys remain separate.
- **Scope distinction:** data restoration is distinct from host identity restoration.

Consequences and remaining work: local-admin authentication (D-21) remains open and must gate the reset/admin flow; host reset/revocation/re-pair, key separation and optional encrypted identity backup remain M6/M7 implementation work; fresh-host data-key recovery/restore remains M7-02 implementation work; no central escrow or recovery backdoor exists. D-22's decision resolution satisfies part of D-07 condition 8; implementation remains pending. The existing `VYRARCH1` backup/export baseline excludes private keys by default and is unchanged.

## 5. SQLCipher dependency inventory

**Current actual workspace state — no SQLCipher activation in this task:**

- Root `Cargo.toml` line 39: `rusqlite = { version = "0.44.0", default-features = false, features = ["bundled"] }`. `crates/veyra-storage/Cargo.toml` uses the workspace feature.
- `Cargo.lock` contains `rusqlite 0.44.0` and `libsqlite3-sys 0.41.0`; it contains **no** `sqlcipher-src`, `openssl-sys` or `openssl-src` entry. `Cargo.toml` and `Cargo.lock` were not modified (`git diff` empty for manifests/lock/code).
- `libsqlite3-sys 0.41.0` is the bridge: it declares optional build-dependency `sqlcipher-src` with **exact version `=421.0.0`**; `rusqlite` exposes `bundled-sqlcipher` and `bundled-sqlcipher-vendored-openssl` features. The intended candidate is therefore pinned in the upstream graph but not currently activated/locked in Veyra.

**Candidate inventory (verified 2026-12-25 from crate source in the local Cargo registry, crates.io API metadata, and official OpenSSL tag files):**

| Component | Version | License expression / files | Bundling / use status | Obligations / notes |
|---|---|---|---|---|
| `rusqlite` | 0.44.0 | MIT; Copyright (c) 2014 The rusqlite developers; verbatim [`licenses/rusqlite/LICENSE`](../../licenses/rusqlite/LICENSE) | Current dependency; Rust wrapper; statically compiled into Veyra | Include MIT copyright/permission notice; enabled feature would be `bundled-sqlcipher` (no longer plain `bundled`) |
| `libsqlite3-sys` | 0.41.0 | MIT; same copyright/text (`licenses/rusqlite/LICENSE`) | Current dependency; build script compiles bundled source; optional `sqlcipher-src = "=421.0.0"` | Include MIT notice; enables SQLCipher compile flags (`SQLITE_HAS_CODEC`, extra init/shutdown) and provider selection when feature activated |
| `sqlcipher-src` | `421.0.0+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2` (crates.io checksum `dbcf02307df45f68565e0dcba007c21db0973d911f1fd5956b24a2cea3f3f899`; yanked: false) | Crate expression **`MIT AND BSD-3-Clause AND blessing AND WTFPL`**; wrapper MIT Copyright (c) 2026 Luca Cappelletti — [`licenses/sqlcipher/LICENSE-sqlcipher-src-MIT`](../../licenses/sqlcipher/LICENSE-sqlcipher-src-MIT) | Optional build-dependency, **not yet in `Cargo.lock`**; pinned `=421.0.0` by `libsqlite3-sys 0.41.0`; contains SQLCipher amalgamation, SQLite header/version, LibTomCrypt sources and `SHA256SUMS` | Include wrapper MIT notice; crate is third-party repackaging (Luca Cappelletti), generated from signed upstream releases; re-audit on update. A `422.0.0` release exists but is not selected. |
| SQLCipher Community Edition | 4.21.0 | BSD-3-Clause-style; Copyright (c) 2025, ZETETIC LLC; verbatim [`licenses/sqlcipher/LICENSE-sqlcipher`](../../licenses/sqlcipher/LICENSE-sqlcipher) | Amalgamation source in `sqlcipher-src`; compiled into native SQLCipher library when activated | Retain copyright/conditions/disclaimer in source redistribution; reproduce copyright notice, conditions list and disclaimer in documentation/materials for binary redistribution; no ZETETIC LLC/contributor endorsement; full warranty disclaimer/liability limitation applies |
| SQLite | 3.54.1 | Public domain; author disclaims copyright; exact SQLite Blessing excerpt from `sqlcipher.c` header in [`licenses/sqlcipher/SQLITE-BLESSING.txt`](../../licenses/sqlcipher/SQLITE-BLESSING.txt) | Embedded in SQLCipher amalgamation | Include public-domain disclaimer and blessing text; no warranty. Note one-minor skew vs plain bundled SQLite (3.55.0 per S-3) when feature switching; validate before activation. |
| LibTomCrypt | 1.18.2 | Dual license: public domain (Tom St Denis) **or** WTFPL v2 (Copyright (C) 2004 Sam Hocevar); both verbatim in [`licenses/sqlcipher/LICENSE-libtomcrypt`](../../licenses/sqlcipher/LICENSE-libtomcrypt) | Sources included in `sqlcipher-src` crate; native `libsqlite3-sys` `bundled-sqlcipher` builds on Linux/Apple/Windows use OpenSSL/CommonCrypto and do **not** compile LibTomCrypt translation units; crate metadata still declares `WTFPL` and builds without a system crypto library use LibTomCrypt | Include both upstream license alternatives verbatim; `deny.toml` exception for `WTFPL` is scoped to `sqlcipher-src =421.0.0` only; do not add WTFPL globally |
| OpenSSL provider (conditional) | Linux S-3 observed **OpenSSL 3.5.5** (`libcrypto`, system) | Apache-2.0; official `openssl-3.5.5` `LICENSE.txt`, `ACKNOWLEDGEMENTS.md`, `AUTHORS.md` verbatim under [`licenses/openssl/`](../../licenses/openssl/LICENSE.txt) | Linked by default native Linux `bundled-sqlcipher` when no `OPENSSL_DIR` is set; not bundled by `sqlcipher-src`; 3.5.5 files are reference provider texts | Preserve OpenSSL copyright/license/acknowledgement/author files for distribution; official tag has no separate `NOTICE.txt`; re-audit exact version/provider if different or vendored |
| `openssl-src` / vendored OpenSSL (conditional) | crates.io candidate `400.1.0+4.1.0` (published 2026-12-09; not in `Cargo.lock`) | crates.io license metadata `MIT/Apache-2.0`; bundles OpenSSL source to be audited at pin time | Only if `bundled-sqlcipher-vendored-openssl` is selected; adds `openssl-sys 0.9.103` (`vendored`); required for Windows without system OpenSSL | Pin exact `openssl-src`/OpenSSL versions; inspect its actual license/NOTICE files and add them to `licenses/`; do not rely on metadata alone |
| CommonCrypto (conditional) | Apple OS framework | OS-provided; not redistributed as source by `sqlcipher-src` | Native Apple fallback when no OpenSSL path is configured (`SQLCIPHER_CRYPTO_CC`, Security/CoreFoundation frameworks) | No bundled third-party source; record platform dependency in build/notice documentation; exact behavior requires macOS verification |
| `sqlite-src`/replacement note | n/a | n/a | Not applicable | Current baseline uses plain bundled SQLite through `rusqlite 0.44.0`/`libsqlite3-sys 0.41.0` |

**Provider/build notes verified from `libsqlite3-sys 0.41.0` `build.rs`:** `bundled-sqlcipher` defines `SQLITE_HAS_CODEC`, `SQLITE_TEMP_STORE=2`, `SQLITE_EXTRA_INIT=sqlcipher_extra_init`, `SQLITE_EXTRA_SHUTDOWN=sqlcipher_extra_shutdown`, and `SQLITE_ENABLE_LOAD_EXTENSION=1` (among the standard bundled flags). It chooses OpenSSL when configured/found, Apple CommonCrypto without OpenSSL, otherwise links system `libcrypto`; Windows panics without `OPENSSL_DIR`/OpenSSL paths unless the vendored-openssl feature is enabled. `bundled-sqlcipher-vendored-openssl` includes `DEP_OPENSSL_INCLUDE` from `openssl-sys/vendored`.

**Limitations:** The SQLCipher feature is not enabled and `sqlcipher-src` is not in Veyra's `Cargo.lock`; this was a source/metadata/license audit, not a new build with SQLCipher. `cargo-deny` 0.22.2 local verification was completed under [WP-R3A](WP_R3A_CARGO_DENY_VERIFICATION.md) after correcting the exception syntax; remote CI with the corrected config remains pending, and no Windows/macOS build or M7 native evidence was produced; no legal advice is provided (engineering/compliance assessment only; legal review before public release remains advisable). Any mismatch found when activating or upgrading must be reported for owner review rather than silently switching options.

## 6. Third-party notice requirements

**Established structure (2026-12-25):**

- Root [`NOTICE`](../../NOTICE) retains Veyra's Apache-2.0 notice and references the third-party notice structure.
- Root [`THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md) is the maintained notice index and distribution rules, with a current inventory and prepared SQLCipher entries.
- [`licenses/README.md`](../../licenses/README.md) documents provenance, exact file mapping and SHA-256 checksums; verbatim texts are in:
  - `licenses/sqlcipher/LICENSE-sqlcipher` (SQLCipher BSD-3-Clause-style, full conditions/disclaimer),
  - `licenses/sqlcipher/LICENSE-sqlcipher-src-MIT` (wrapper MIT),
  - `licenses/sqlcipher/LICENSE-libtomcrypt` (full dual public-domain/WTFPL text),
  - `licenses/sqlcipher/SQLITE-BLESSING.txt` (exact SQLite disclaimer/blessing excerpt from the amalgamation),
  - `licenses/rusqlite/LICENSE` (MIT for `rusqlite` and `libsqlite3-sys`),
  - `licenses/openssl/LICENSE.txt`, `ACKNOWLEDGEMENTS.md`, `AUTHORS.md` (reference OpenSSL 3.5.5 files).
- `LICENSE` remains the full Apache-2.0 core license.

**Required notice obligations:** preserve the SQLCipher copyright notice, conditions list and disclaimer (including no-endorsement clause) in documentation/materials for binary redistribution and source redistribution; include the MIT notices for `sqlcipher-src`, `rusqlite` and `libsqlite3-sys`; include the SQLite public-domain/blessing text; include the full LibTomCrypt dual-license text; include OpenSSL license/acknowledgement/authors notices for whichever provider is linked/bundled; include notices for all other third-party libraries in the exact release `Cargo.lock`. Do not abbreviate or invent upstream texts. A copyright line alone is not compliance.

**Current headless application location:** source distributions retain the root files; binary/release archives and installed headless packages must include `LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md` and `licenses/` in a documented, user-accessible platform-standard location (e.g., `/usr/share/doc/veyra/` on Linux, `Resources/` in a macOS app bundle, installed docs/licenses folder referenced from the Windows Start Menu/About location). Future graphical applications must provide an accessible About/Open Source Licenses screen that displays the notices and complete license texts. No release may ship without them.

**Additional dependency notices:** `rusqlite`/`libsqlite3-sys` are already present and recorded; the SQLCipher wrapper/SQLCipher/SQLite/LibTomCrypt/OpenSSL provider notices are recorded/prepared for activation. Other third-party Rust crates remain governed by `Cargo.lock` + `deny.toml`; a complete release notice bundle for the exact lockfile must be generated/verified before binary distribution. Model weights are not distributed and remain under publisher licenses.

**Not yet complete:** SQLCipher is not linked or distributed yet, so the prepared entries are not yet exercised in a binary release; platform installer/bundle integration, future GUI license screen, and the full lockfile-wide generated notice bundle remain release-engineering work. Local `cargo-deny` 0.22.2 verification of the corrected scoped exception is recorded in [WP-R3A](WP_R3A_CARGO_DENY_VERIFICATION.md); remote CI verification remains required after commit/push.

## 7. Independent review findings

Two independent read-only reviews were performed on 2026-12-25 using actual child sessions; the primary agent owned all edits.

| Review | Agent session | Result | Scope / execution |
|---|---|---|---|
| Security & licensing compliance | specialized-profile attempt returned no repository access (not counted); retry **`bg-12-df238a24`** (general, 25 turns, 54 tool uses) | **PASS — no Blockers, no High**; 2 Medium, 9 Low, 1 informational | Read-only; verified all 8 license SHA-256 values, full license texts, scoped deny exception, decision wording, no Cargo/lock/code/schema changes, no Graphify/Obsidian changes |
| Architecture / governance | specialized-profile attempt returned no repository access (not counted); retry **`bg-13-892761e0`** (general, 18 turns, 51 tool uses) | **CONDITIONAL PASS** (initial report): placeholder §7 (Blocker), stale readiness table (High), link/stale wording (Medium/Low) | Read-only; checked cross-document consistency, ADR-0011 Proposed, gates, milestone table, link resolution, next-task sequencing, boundary |

**Initial delegation attempt:** the configured specialized subagent profiles (`security-reviewer` and `architect`) were invoked through the delegation mechanism but did not have repository read tools in this environment; they returned no substantive findings and were not counted as reviews. The retries above were independent read-only child sessions with repository access; both confirmed no files were modified and no Graphify/Obsidian operations were run.

**Findings and disposition (all fixed in the final artifacts):**

- Security Medium 1: `ADR-0011` context still offered pre-approval D-15 options -> updated to the approved D-15 policy; ADR remains Proposed.
- Security Medium 2: `SECURITY_RESEARCH` "no OpenSSL dependency in the host" contradicted SQLCipher's provider -> qualified the TLS stack versus the conditionally approved SQLCipher OpenSSL/CommonCrypto provider.
- Security Low 3: `ARCHITECTURE` stale D-07 A/B-pending and D-15 fallback wording -> updated to conditional Option A direction and the approved D-15 policy.
- Security Low 4: `DATA_FLOW` claimed conversation messages are encrypted per D-07 -> corrected to currently plaintext at rest, with planned encryption after D-07 conditions close/M7-01.
- Security Low 5: `SECURITY_RESEARCH` D-22 escrow wording and key-location principle -> updated to approved no-escrow policy and the D-15 owner-only fallback-file exception.
- Security Low 6 / Arch M2: `Home` stale "not started"/D-15/D-22 gating status block -> replaced with Wave 1A/2026-12-25 state and gates.
- Security Low 7 / Arch L2: `OPEN_DECISIONS` legend required an ADR for "Approved" -> legend now recognizes a recorded owner approval/decision record (D-15/D-22 have no dedicated accepted ADRs).
- Security Low 8 / Arch L1: `CURRENT_STATUS` M0 cargo-deny result predated the new exception and D-07 condition 8 wording was ambiguous -> clarified (CI re-run required; D-15/D-22 decision prerequisite satisfied 2026-12-25, implementation/tests pending).
- Security Low 9: `THIRD_PARTY_NOTICES` omitted the current plain-bundled SQLite notice -> added the current-baseline SQLite 3.55.0 public-domain/blessing row.
- Security Low 10 / Arch B1: report §7 placeholder and header contradiction -> this section completed; header accurate.
- Security Low 11: S-3 noted `sqlcipher-src 422.0.0` can enter via optional wasm paths -> recorded in condition 6, `deny.toml` comments and `THIRD_PARTY_NOTICES` activation note (422.0.0 is outside the `=421.0.0` exception; verify resolved lockfile and default-feature CI graph).
- Security Low 12: OpenSSL license wording was slightly loose -> adjusted to upstream OpenSSL 3.5.5 `LICENSE.txt` as shipped (no appendix in file) and noted no separate `NOTICE.txt` at that tag.
- Arch H1: `PHASE_0_READINESS` §3/addendum still marked D-07/D-15/D-22 Open or stale -> D-07 conditional, D-15 approved with OS-primary policy, D-22 removed from open-decision sentence and addendum updated to approved policy; conditions text updated for D-15 implementation pending.
- Arch M1: broken `THIRD_PARTY_NOTICES.md` relative link in `docs/status/CURRENT_STATUS.md` -> fixed to `../../THIRD_PARTY_NOTICES.md`.
- Arch M3: `SYSTEM_COMPONENTS` still said M1-06 "blocked on D-15" -> updated to implementation pending under approved D-15; target responsibilities wording updated.
- Arch L3: `INTERFACE_CONTRACTS` and `ASSUMPTIONS` stale D-15 wording -> updated to approved policy/implementation pending.
- Arch L4: next-task sequencing -> §10 now states S-2/WP-R3 is deferred, not replaced, and remains required before M6; M1-06 must not pre-empt D-21/D-06/S-2 design; resolve `host_identity.key_storage` label/key metadata before schema v1 freeze; expanded test list.
- Arch L5: `ADR_INDEX` header date updated; `ROADMAP` wording polished; the pre-existing `veyra-platform/src/secret_store.rs` doc comment remains out of scope by the governance-only restriction and is recorded for the M1-06 package.

**Remaining review limitations:** At the time of this review `cargo-deny` was not installed locally, so the scoped exception had not been executed; subsequent [WP-R3A](WP_R3A_CARGO_DENY_VERIFICATION.md) installed cargo-deny 0.22.2, corrected the exception syntax, and executed local checks plus isolated fixtures successfully (remote CI still pending commit/push). The specialized profiles could not access the repository; no Windows/macOS builds or M7 native evidence were produced; checksum verification relies on the copied verbatim files and crate source metadata/crates.io checksums; no legal advice is asserted. No unresolved Blockers/High findings remain after these fixes.

## 8. Remaining security risks

- **Plaintext provisional storage (until M7-01):** the live database remains plaintext at rest; schema v1 is unfrozen; no real user data may be stored. Same-user process and stolen-disk threats (T-40/T-41) remain unmitigated until encryption is implemented.
- **D-07 outstanding conditions:** key-check and cryptographic hardening design (including wrong-key vs corruption distinction, `cipher_memory_security`, extension-loading disablement/test, SQLCipher stderr handling, key handling/zeroization) is not complete; SQLCipher is not activated/pinned in `Cargo.lock`; `cargo-deny` 0.22.2 local verification passed under [WP-R3A](WP_R3A_CARGO_DENY_VERIFICATION.md) with the corrected exact-version exception, while remote CI and post-activation dependency-graph verification remain; Windows/macOS builds and M7-06 native evidence are missing; vendor/provider notice audit and third-party `sqlcipher-src` repackaging supply chain require review; a future upgrade to `sqlcipher-src 422.0.0` (or provider version changes) requires re-audit.
- **D-15/D-22 implementation gaps:** OS secure-storage backends, versioned Argon2id + XChaCha20-Poly1305 wrapped-key fallback, fail-closed behavior, pairing-secret memory-only handling, local-admin reset (dependent on open D-21), revocation/re-pair, key separation, optional encrypted identity backup and fresh-host restore are approved policies but not implemented/tested. Loss of keys can make encrypted data permanently unrecoverable (inherent; no escrow).
- **Backup staging exposure:** `VACUUM INTO` staging snapshots are temporarily plaintext outside the encrypted archive; hardening and cleanup behavior remain M7-02 follow-up (T-48/backup risk).
- **Licensing/notice/supply-chain compliance:** notice structure and texts are prepared, and local `cargo-deny` 0.22.2 verification passed under WP-R3A, but actual binary distribution notices, complete lockfile-wide notices, remote CI `cargo-deny` verification, provider-specific OpenSSL notices and legal review remain before release. No legal advice is asserted.
- **Other open gates affecting security:** D-06 (transport/pairing crypto, S-2 evidence partial) and D-21 (local-admin auth) remain open; D-05/D-04/D-09/D-18 also remain open at their milestones. D-15/D-22 implementation and schema freeze remain gated.
- **SQLCipher/SQLite version skew:** SQLCipher 4.21.0 amalgamation embeds SQLite 3.54.1 while the current plain bundled SQLite is 3.55.0 (S-3 observation); assess behavior/migration implications when activation is reviewed.
- **Residual limits:** same-user malware and compromised OS remain difficult to defend (T-40/T-44), secure deletion is inherently limited by SSD/backups/snapshots (T-48), and no escrow means lost keys cannot be recovered through Veyra.

## 9. Updated milestone dependencies

| Milestone / gate | Status after 2026-12-25 decisions |
|---|---|
| **M1-04 schema v1 freeze** | **Still blocked.** S-3 complete; D-07 is conditionally approved Option A direction but **not closed** — all mandatory conditions (licensing/notices/cargo-deny verification, activation/lockfile pin, key-check/hardening design, Windows/macOS/M7-06 evidence) and ADR-0011 acceptance remain; D-15/D-22 decisions are resolved (2026-12-25) but their implementation/tests remain pending. Schema v1 remains provisional/unfrozen; no real user data. |
| **M1-06 secure storage** | **D-15 approved 2026-12-25** (decision gate resolved); OS secure storage backends, versioned passphrase-wrapped fallback, fail-closed behavior, capability reporting and tests remain to be implemented. D-22 implementation remains M6/M7. |
| **M1 / M2** | Both remain **NOT complete**; WP-R1 and WP-R2 complete; S-2 evidence partial; ADR-0009/0010/0011 remain Proposed. |
| **S-2 / M6** | S-2 executed pairing/TLS/local-admin evidence remains required before M6; **D-06 and D-21 remain open**; D-15/D-22 approved but implementation pending at M6-02/M6-03/M6-04/M7. |
| **M3 / Wave 1B** | Not authorized; requires M2 plus M1 schema freeze (D-07 conditions closed/ADR-0011 accepted); D-18 provisional constants before M3-08. |
| **M4** | Remains gated by S-1 + D-05 + ADR-0009 acceptance and D-04 packaging; unchanged. |
| **M7 / M7-01 / M7-02** | Requires M6; D-07 closed/ADR-0011 accepted before encryption implementation; D-15/D-22 implementation; key-check/hardening tests; Windows/macOS build verification and M7-06 real Windows 11 + macOS 14+ Apple Silicon evidence; full notices in binary distribution; security review. No unrelated milestone gate changed. |
| **Phase 1 completion** | Not yet authorized; all existing gates and real-OS evidence remain required. |

## 10. Recommended next implementation task

**Recommended next implementation work (requires a separate authorized prompt; not started):** implement **M1-06 secure storage under the approved D-15 policy** — OS `SecretStore` backends for Windows (appropriate native secure storage), macOS Keychain and Linux Secret Service with capability reporting; versioned Argon2id + XChaCha20-Poly1305 passphrase-wrapped key fallback in an owner-only file outside the database; production fail-closed behavior; no ordinary production plaintext fallback; explicit development-only unencrypted mode clearly separated from production builds; pairing secrets memory-only; and tests covering fake-keychain/headless capability paths, fail-closed behavior with no approved key source, wrong-passphrase/tamper rejection, atomic owner-only file permissions, zeroization/redaction, and capability reporting. Dependency/license review for any platform key-store crate is required as part of that task. M1-06 must not pre-empt the still-open D-21/D-06/S-2 design (e.g., local-admin token storage in M6-02); before schema v1 freeze, resolve the schema-visible `host_identity.key_storage` label/key-metadata question for the approved fallback. Do not enable SQLCipher in that task.

**S-2/WP-R3 sequencing note:** the prior WP-R2 recommendation to complete S-2 spike evidence next is **deferred, not replaced**, by the D-15 M1-06 implementation recommendation. S-2 executed evidence remains required before M6 and before D-06/D-21 closure; S-2 is not a prerequisite for M1-06.

**Before subsequent SQLCipher/M7-01 activation**, complete a separate design/review task for D-07 condition 7 (key-check and cryptographic hardening design), then activate and lock the approved candidate (`rusqlite` feature `bundled-sqlcipher`; expect `sqlcipher-src 421.0.0+...` and exact provider/OpenSSL choice; verify `422.0.0` is not graphed by default-feature CI), run `cargo-deny` in CI to verify the scoped exception, validate Windows/macOS builds and provider notice sets, implement key-check/rotation tests, and record M7-06 real-OS evidence. D-21 must resolve before local-admin reset endpoints. Note the pre-existing `crates/veyra-platform/src/secret_store.rs` doc comment still describes storage as gated on D-15; update it in the M1-06 implementation package (code was not changed in this governance task). Do not start Wave 1B/M4–M7 or store real user data until their gates close.

## Readiness assessment

**Readiness verdict (2026-12-25): governance recording complete for this task; security implementation and release compliance are NOT ready.**

- **Owner decisions recorded:** D-15 **approved**, D-22 **approved**, D-07 **conditionally approved (Option A SQLCipher direction; NOT closed)** — all reflected consistently in `OPEN_DECISIONS.md`, `ADR_INDEX.md`, ADR-0011 (still **Proposed**, not accepted), status/readiness/backlog, threat/risk/security/storage docs, agent context, `NOTICE`/`THIRD_PARTY_NOTICES.md`/`licenses/`, and `deny.toml` after the independent review fixes recorded in §7.
- **Independent reviews:** security/licensing review (`bg-12-df238a24`) **PASS with no Blockers/High**; architecture/governance review (`bg-13-892761e0`) initial **CONDITIONAL PASS** findings were all fixed (§7). Initial specialized-profile attempts lacked repository read access and are recorded as not counted.
- **Licensing verification:** exact candidate dependency chain and component licenses verified at source/metadata level; complete verbatim license texts and a narrowly scoped `cargo-deny` exception established, then corrected to the 0.22.x exact package-spec form (`sqlcipher-src@421.0.0`) and verified locally with cargo-deny 0.22.2 under [WP-R3A](WP_R3A_CARGO_DENY_VERIFICATION.md) (`advisories/bans/licenses/sources ok`; fixtures validated exact-version and non-global scope). **Limitations:** SQLCipher is not activated or in `Cargo.lock`; remote CI with the corrected config remains pending commit/push; Windows/macOS builds and provider-specific notice audit remain.
- **No unauthorized implementation:** no encryption dependency, manifest/lock change, schema change, archive-format change, or production encryption/recovery code was introduced; existing plaintext provisional storage baseline and Git history are preserved; schema v1 is **not frozen**; no real user data may be stored.
- **D-07 remains blocked:** condition 7 (key-check/hardening design), activation/lockfile pin, CI cargo-deny verification, Windows/macOS/M7-06 evidence, and ADR-0011 acceptance are still required. **M1/M2 remain incomplete**, **Wave 1B/M4–M7 remain gated**, and **Phase 1 completion is not authorized**.
- **Recommended next step:** implement M1-06 under D-15 in a separately authorized work package; complete D-07 condition 7 and activation requirements before M7-01; S-2 evidence remains required before M6. See §10.
- **Verification and knowledge synchronization:** `git diff --check` clean; 602 local Markdown links checked with 0 broken; license SHA-256 values match `licenses/README.md`; TOML validation confirms the scoped exception only; no `Cargo.toml`/`Cargo.lock`/schema/code/archive/spike-report diffs. Graphify refreshed with `graphify update .` (exit 0; 3,082 nodes, 7,428 edges, 190 communities). Obsidian vault files were updated directly (`docs/Home.md` links the approval record and brief; canonical notes updated); the Obsidian MCP tool was unavailable because of a missing Emscripten WASM module (`ENOENT`), so synchronization was verified by direct vault updates and the Markdown link check.
