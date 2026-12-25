# Veyra — S-3 Spike Report: Encryption at Rest

- **Status:** Spike complete — **conditional recommendation** for Option A (SQLCipher) + file-level AEAD + passphrase-encrypted archives; **D-07 and ADR-0011 remain Open/Proposed** (owner-controlled)
- **Date:** 2026-12-25
- **Milestone / task:** P1-S3 (M2); blocks M1-04 schema v1 freeze and informs D-07, D-15 and D-22
- **Prepared by:** Subagent A1 (`general`) evidence; integrated into the repository by the primary agent
- **Child session:** `ses_d56f252c2ffeFGLf68t6v1NXR9` (read-only; scratch experiments under `/tmp/opencode/wave1a-a1/`, outside the repository)
- **Related:** [ADR-0011](../adr/ADR-0011-encryption-at-rest.md), [STORAGE_DESIGN.md](../STORAGE_DESIGN.md), [THREAT_MODEL.md](../THREAT_MODEL.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [PHASE_1_WP_R2_STORAGE_REPORT.md](PHASE_1_WP_R2_STORAGE_REPORT.md)

> Spike evidence only. No SQLCipher/OpenSSL dependency or schema-freeze decision was made
> in the repository. A schema v1 freeze remains blocked until S-3 is reviewed **and** D-07
> is decided; D-15 (headless fallback) and D-22 (key recovery) remain open. M1-04 (WP-R2)
> implements a provisional, unfrozen plaintext-at-rest baseline SQLite schema; no
> `StorageCipher` implementation exists yet (planned/pending D-07/M7-01).

- **Date:** 2026-12-25. **Repo:** `/home/rin9111/Documents/Project_Veyra` @ `30bcd2d9ae8c9a144788189afbf61b17ec4893ca`. **Read-only:** no repo files modified (working tree had concurrent changes by another agent in `Cargo.toml`, `Cargo.lock`, `crates/veyra-core/`). Scratch only under `/tmp/opencode/wave1a-a1/`.
- **Labels:** `[V]` verified in this session, `[E]` estimate, `[O]` architectural opinion. **Windows/macOS/mobile were not built or run** — all such items are unverified/source-inspected only.

---

## 1. Environment, versions, commands

### Environment [V]
| Item | Value |
|---|---|
| OS / kernel | Ubuntu 26.04.1 LTS, `x86_64`, kernel `7.0.0-48-generic` |
| CPU / RAM | 8 logical CPUs, 18 GiB RAM |
| Rust | pinned `1.95.0` (`rustc 1.95.0 (59807616e 2026-04-14)`), stable `1.100.1`; only target `x86_64-unknown-linux-gnu` installed |
| C toolchain | `gcc 15.2.0`, `make 4.4.1`, `perl 5.40.1`, `pkg-config 2.5.1`; `cmake` absent |
| OpenSSL | `OpenSSL 3.5.5 27 Jan 2026`; headers `/usr/include/openssl/evp.h` present; `pkg-config --cflags --libs openssl` → `-lssl -lcrypto` |
| System SQLCipher | none (`sqlcipher` binary and `libsqlcipher` absent) |
| Scratch FS | `/tmp` is `tmpfs` (9.4 GiB) — RAM-backed, not real disk |
| Secret service | GNOME Wayland session, `DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus`, `/usr/bin/gnome-keyring-daemon` present; `secret-tool` absent; no functional keychain test run |

### Crate metadata (crates.io API queried 2026-12-25) [V]
| Crate | Version | License (metadata) | MSRV | Published |
|---|---|---|---|---|
| `rusqlite` | 0.44.0 | MIT | 1.89.0 | 2026-12-10 |
| `libsqlite3-sys` | 0.41.0 | MIT | 1.88.0 | 2026-12-10 |
| `sqlcipher-src` | 421.0.0 (`+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2`), pinned `=421.0.0`; 422.0.0 exists | `MIT AND BSD-3-Clause AND blessing AND WTFPL` | 1.81 | 2026-12-01 / 422.0.0 on 2026-12-16 |
| `chacha20poly1305` | 0.11.0 | Apache-2.0 OR MIT | 1.85 | 2026-06-28 |
| `argon2` | 0.6.0 | MIT OR Apache-2.0 | 1.85 | 2026-08-27 |
| `zeroize` | 1.9.2 | Apache-2.0 OR MIT | 1.85 | 2026-11-17 |
| `getrandom` | 0.4.4 | MIT OR Apache-2.0 | 1.85 | 2026-12-07 |
| `secrecy` | 0.10.3 | Apache-2.0 OR MIT | 1.60 | 2024-10-09 |
| `age` | 0.13.0 | MIT OR Apache-2.0 | 1.87 | 2026-12-01 |
| `aead` | 0.6.1 | MIT OR Apache-2.0 | 1.85 | 2026-06-17 |
| `keyring` | 4.2.0 (stable; 5.0.0-alpha.1 exists) | MIT OR Apache-2.0 | 1.88 | — |
| `openssl-src` | 400.1.0+4.1.0 | MIT/Apache-2.0 | — | 2026-12-09 |

Feature mappings [V]: `rusqlite 0.44.0` `bundled-sqlcipher = ["libsqlite3-sys/bundled-sqlcipher","bundled","codec"]`, `bundled-sqlcipher-vendored-openssl = ["libsqlite3-sys/bundled-sqlcipher-vendored-openssl","bundled-sqlcipher"]`; `libsqlite3-sys 0.41.0` `bundled-sqlcipher = ["bundled","dep:sqlcipher-src","sqlite-wasm-rs?/sqlcipher"]`, `bundled-sqlcipher-vendored-openssl = ["bundled-sqlcipher","openssl-sys/vendored"]`.

### Commands run [V]
- Metadata: `curl -sS -A "Veyra-S3-spike/0.1 (research)" https://crates.io/api/v1/crates/<crate>` for all crates above; downloaded/inspected `libsqlite3-sys-0.41.0.crate` `build.rs` and `sqlcipher-src` license files.
- `sqlcipher-probe`: `rusqlite = { version = "=0.44.0", features = ["bundled-sqlcipher","backup"] }`; `cargo build --release` → success 1m17s (stable); `RUSTUP_TOOLCHAIN=1.95.0 cargo build --release` → success 1m53s; ran probe twice; ran `pragmas` bin; `cargo-deny check licenses` with copied repo `deny.toml`.
- `plain-probe`: `rusqlite = { version = "=0.44.0", features = ["bundled","backup"] }`; builds 1m09s / 1m21s (1.95.0); ran probe twice.
- `aead-probe`: `chacha20poly1305 = { version = "=0.11.0", features = ["zeroize"] }`, `argon2 = { version = "=0.6.0", features = ["zeroize"] }`, `zeroize = "=1.9.2"`, `getrandom = "=0.4.4"`, `secrecy = "=0.10.3"`; `RUSTUP_TOOLCHAIN=1.95.0 cargo build --release` → success; ran probe; `cargo-deny check licenses` → `licenses ok`.
- `age-probe`: `age = { version = "=0.13.0", default-features = false }`, `secrecy = "=0.10.3"`; `RUSTUP_TOOLCHAIN=1.95.0 cargo build --release` → success 47.97s; ran probe; `cargo-deny check licenses` → `licenses ok`.
- `cargo tree --edges normal`, `git status --short`, `git rev-parse HEAD`, `rustup target list --installed`, env probes.

---

## 2. Experiment results

### 2.1 Option A — SQLCipher via `rusqlite` `bundled-sqlcipher`

**Build & resolution [V]:** resolved `rusqlite 0.44.0` → `libsqlite3-sys 0.41.0` → build-dep `sqlcipher-src 421.0.0`; lockfile **25 packages** (plain: 23). Built on Linux against system OpenSSL 3.5.5. `libsqlite3-sys` `build.rs` compiles SQLCipher with `-DSQLITE_ENABLE_FTS5`, `-DSQLITE_ENABLE_LOAD_EXTENSION=1`, `-DSQLITE_HAS_CODEC`, `-DSQLITE_TEMP_STORE=2`, `-DSQLITE_THREADSAFE=1`, etc.; declares `links = "sqlite3"` (one SQLite linkage per binary; plain and SQLCipher cannot both be linked in one binary). Linux finds OpenSSL via env or defaults to `-lcrypto`. **Source-inspected only (unverified):** Apple targets fall back to CommonCrypto (`-DSQLCIPHER_CRYPTO_CC`, Security/CoreFoundation) if OpenSSL is not found; Windows panics without `OPENSSL_DIR` unless `bundled-sqlcipher-vendored-openssl` is enabled (`openssl-src` build); Android gets `-DSQLITE_TEMP_STORE=3`.

**Runtime [V]:** `PRAGMA cipher_version` = `4.21.0 community`; provider `openssl` / `OpenSSL 3.5.5`; `SELECT sqlite_version()` = `3.54.1` (plain bundled = `3.55.0`, one-minor skew). 54 compile options; `FTS5=true`, `TEMP_STORE=2=true`, `HAS_CODEC=true`, `LOAD_EXTENSION=true`. Pragmas: `journal_mode=WAL` works; `synchronous=1`, `foreign_keys=1`, `busy_timeout=5000`; `temp_store=0` (DEFAULT; compile-time memory); `kdf_iter=256000`; `cipher_page_size=4096`; `cipher_hmac_algorithm=HMAC_SHA512`; `cipher_kdf_algorithm=PBKDF2_HMAC_SHA512`; `cipher_memory_security=0`; `cipher_plaintext_header_size=0`; `cipher_use_hmac=1`; random 16-byte `cipher_salt` per created DB.

**Encryption / WAL / FTS / failure behavior [V]:**
- Canary `VEYRA_S3_CANARY_PLAINTEXT_9f3a2c7d` + memory canary: SQLCipher DB and WAL contain **no plaintext canary and no `SQLite format 3\0` header** before or after `wal_checkpoint(TRUNCATE)`; first 16 bytes are random salt hex (e.g. `ec3ec2485f75025ce24141bd1d415033`). Plain control: canary present in WAL pre-checkpoint and in DB post-checkpoint, header `53514c69746520666f726d6174203300`.
- WAL pre-checkpoint size 2,653,312 B; DB post-checkpoint 2,981,888 B (WAL 0).
- FTS5 external-content table + triggers works on encrypted DB; canary token searchable (`MATCH '9f3a2c7d'` count 1); all FTS index pages encrypted.
- Raw 256-bit key reopen: 7.20 ms (Run 1) / 9.08 ms (Run 2). Passphrase key default KDF: reopen 157.60 / 194.43 ms; create+insert 168.93 / 191.92 ms.
- Wrong key and no key → `ERROR: file is not a database` (SQLCipher logs `hmac check failed for pgno=1` to stderr). Tampered byte (offset `len/2`) → `ERROR: database disk image is malformed`. `PRAGMA cipher_integrity_check` on clean DB → 0 rows.
- Rekey to new 256-bit key: 23.93 ms / 28.98 ms (~3 MB DB); old key then fails, new key reads 10,000 rows and canary.
- `VACUUM INTO`: success, 2,629,632 B, encrypted, no canary/header, same salt/header as source, opens with key, wrong key fails. `rusqlite::backup::Backup` with keyed destination: success, 2,981,888 B encrypted. Unkeyed destination: `ERROR backup is not supported with encrypted databases` (fails safely).

**Performance vs plain SQLite control [V]** (10,000 rows, FTS5, WAL, `synchronous=NORMAL`, release; medians; Run 1 stable 1.100.1, Run 2 Rust 1.95.0; `/tmp` tmpfs + shared loaded machine → indicative only):

| Metric | SQLCipher R1 | SQLCipher R2 | Plain R1 | Plain R2 |
|---|---|---|---|---|
| Insert 10k rows + FTS triggers | 260.40 ms | 348.30 ms | 281.60 ms | 289.34 ms |
| FTS common `count(*)` | 0.401 ms | 0.658 ms | 0.413 ms | 0.519 ms |
| FTS top-20 | 0.036 ms | 0.081 ms | 0.058 ms | 0.050 ms |
| FTS rare token | 0.034 ms | 0.060 ms | 0.054 ms | 0.035 ms |
| Full scan `sum(length)` | 1.353 ms | 1.925 ms | 1.566 ms | 1.744 ms |
| Point lookup | 0.004 ms | 0.012 ms | 0.005 ms | 0.005 ms |
| Update 1,000 rows + FTS | 6.759 ms | 7.914 ms | 6.406 ms | 7.078 ms |
| DB size post-checkpoint | 2,981,888 B | 2,981,888 B | 2,801,664 B | 2,801,664 B |

- **Size overhead:** +180,224 B = **+6.43%** [V]. Performance overhead within run-to-run noise at this scale [V/O]; real-disk/large-DB unmeasured [E].

**License failure details [V]:**
- `cargo-deny check licenses` with repo `deny.toml` → **`licenses FAILED`**. `sqlcipher-src` license expression `MIT AND BSD-3-Clause AND blessing AND WTFPL`; `blessing` (SQLite Blessing) and `WTFPL` are not in the allowlist (`deny.toml` lines 25–34). Both `sqlcipher-src 421.0.0` (actual build dep) and `422.0.0` (in lockfile via optional wasm path) rejected.
- Source licenses inspected in crate: `LICENSE-sqlcipher` = BSD-3-Clause-style, `Copyright (c) 2025, ZETETIC LLC` (binary redistribution must reproduce notice/conditions/disclaimer; no endorsement); `LICENSE-libtomcrypt` = dual public domain / WTFPL; SQLite public domain/blessing; OpenSSL 3.5.5 Apache-2.0. Needs `deny.toml` exception + `NOTICE`/About-screen attribution. Supply chain [V/O]: third-party repackaging crate `sqlcipher-src` pinned to 421.0.0 while 422.0.0 exists.

### 2.2 Option B — XChaCha20-Poly1305 application-level AEAD

**Build/license [V]:** pure Rust, **28 packages** in lockfile, builds and runs on Rust 1.95.0, no native dependency; `cargo-deny check licenses` → **`licenses ok`** with current `deny.toml` (no exception needed).

**Functional [V]:** 32-byte key, 24-byte nonce, 16-byte tag; round-trip OK; wrong AAD, tampered ciphertext, wrong key all rejected; 1,000 random nonces all distinct; `SecretBox<[u8;32]>` debug prints `[REDACTED]`; `Zeroizing`/`zeroize` yields all zeros; passphrase-wrapped key blob = 16 B salt + 24 B nonce + 48 B wrapped = **88 bytes**, unwrap matches, wrong passphrase rejected.

**Performance [V]:** 10,000 fields (~173 B each): encrypt **23.44 ms**, decrypt **21.77 ms**; stored 1,790,433 B vs 1,390,433 B plaintext = **+400,000 B (+28.8%, 40 B/field)**. 1 MiB payload: **0.899 ms/op, 1,112.2 MiB/s**. Argon2id (32-byte output, `parallel` feature not enabled): 19 MiB/t2/p1 median **33.4 ms** (min 25.8); 64 MiB/t3/p1 **166.4 ms**; 64 MiB/t3/p4 **164.2 ms** (serial lanes); 256 MiB/t3/p1 **690.6 ms**.

**Limitations [O]:** encrypted columns cannot use FTS5/`LIKE`/`ORDER BY`; breaks `STORAGE_DESIGN.md` §4 FTS5 `memory_fts(content)` unless decrypt-and-filter or in-memory decrypted index is used; embeddings must be decrypted in Rust for cosine; metadata (schema, row counts, IDs, timestamps, lengths, unencrypted columns) leaks; needs envelope/versioning/AAD binding/typed wrappers to avoid missed columns; key rotation = full re-encryption; **changes schema v1** (envelope columns + FTS redesign), so cannot freeze schema before D-07.

### 2.3 Option C — hybrid

- **(i) SQLCipher + file-level AEAD for out-of-DB files** (retained audio/attachments): natural and recommended within Option A; matches `STORAGE_DESIGN.md` §7 requirement [O].
- **(ii) SQLCipher with AEAD DB fallback:** not a runtime fallback in one binary because `libsqlite3-sys` declares `links = "sqlite3"` and features are additive (verified from metadata/build.rs) [V]. Would require two backends/formats and export-import migration; if Option B ever used, schema needs envelope columns anyway. Higher complexity; not recommended unless a platform cannot build SQLCipher [O].

### 2.4 Backup / age

- `age 0.13.0` (`default-features=false`) [V]: 5 MiB encrypt **1,225.5 ms**, decrypt **1,250.4 ms** (scrypt work factor auto-calibrated to ~1 s; calibration adds overhead); 70-byte manifest encrypt 2,686.2 ms / decrypt 2,705.8 ms; wrong passphrase and tampered ciphertext rejected; canary absent; overhead 1,446 B for 5 MiB. Lockfile **147 packages**; `cargo-deny` licenses ok.
- Alternative custom XChaCha20-Poly1305 + Argon2id archive: 28-package footprint, ~166 ms KDF, ~1.1 GiB/s AEAD [V], but requires designing chunked archive framing/AAD/header [O]. `STORAGE_DESIGN.md` §8 names age/XChaCha20-Poly1305.
- **Restore/key-recovery issue [O]:** `age(passphrase, SQLCipher_DB)` cannot be restored on a fresh host/lost keychain without the host data key; options are logical export encrypted with age, backup-specific SQLCipher key wrapped by passphrase, or including a passphrase-wrapped data key in the archive. Must be decided for M7-02 / D-22.
- **File-level scope [O]:** chunked XChaCha20-Poly1305 envelope (version/key_id/random 24 B nonce, chunk counter nonce, AAD binding header+chunk index+final flag) under same data-key policy; excluded from logs/default exports; deleted by TTL/conversation delete; no prototype built in this spike.

### 2.5 D-15 and D-22 analysis (not decided)

**Common key hierarchy [O]:** per-host random 256-bit data key (`getrandom` verified); stored via `SecretStore` (OS keychain); never in SQLite/logs/argv; key version + key-check value (needed because SQLCipher gives same `file is not a database` for wrong key and corrupt file [V]); wrapped-key blob 88 B in 0600/ACL file outside DB; backups use independent passphrase key material.

**D-15 (headless fallback) [V/O]:**
- *Passphrase-wrapped key (Argon2id + XChaCha20-Poly1305):* works headless; measured KDF 33 ms (19 MiB/t2/p1), 166 ms (64 MiB/t3/p1), 691 ms (256 MiB/t3/p1); wrong passphrase rejected; risks: user unlock friction, lost passphrase = unrecoverable, offline guessing if DB + wrapped blob both stolen; KDF params must be versioned.
- *Explicit unencrypted mode with visible warning:* zero friction, but plaintext exposure verified in control probe; must be explicit, persistent warning/status, never silent, never store key beside DB.
- *Refuse to run encrypted:* safest, poor headless UX; converges to passphrase path if offered.
- Environment has GNOME keyring/D-Bus present [V], but headless Linux commonly lacks unlocked Secret Service [E]. D-15 remains open.

**D-22 (key recovery/loss) [V/O]:** SQLCipher has no recovery backdoor; losing keychain entry and wrapped copy/backup = permanent data loss. Delete-all should delete keys so ciphertext is unrecoverable (T-48), with honest limits on backups/snapshots. Backup recovery semantics tie into §2.4.

---

## 3. Recommendation and unresolved decisions

**Conditional recommendation [O]: Option A (SQLCipher full-DB via `rusqlite 0.44.0` `bundled-sqlcipher`) + file-level XChaCha20-Poly1305 AEAD for retained audio/future attachments + passphrase-encrypted archives (age or XChaCha20-Poly1305+Argon2id) for backups/exports.** Rationale: encrypts FTS5/WAL/metadata consistently, schema v1 unchanged, FTS5 verified working, backup/rekey/tamper behavior verified, small size/performance impact. **Conditions:** (1) Windows/macOS build verification in CI + real Windows 11/macOS 14+ Apple Silicon evidence (M7-06), provider choice per OS (Linux OpenSSL vs vendored; macOS CommonCrypto/OpenSSL; Windows vendored OpenSSL or `OPENSSL_DIR`), mobile feasibility Phase 3; (2) `deny.toml` exception for `blessing`/`WTFPL` + SQLCipher/LibTomCrypt/SQLite/OpenSSL attribution in `NOTICE`/About; supply-chain review of `sqlcipher-src`; (3) decide backup restore/key-recovery semantics (D-22); (4) resolve D-15; (5) hardening: evaluate `cipher_memory_security=1`, keep SQLite extension loading disabled (`SQLITE_ENABLE_LOAD_EXTENSION=1` compiled in), key-check metadata.

**Fallback [O]:** if Windows/macOS/mobile SQLCipher builds prove unmanageable or owner rejects native C/OpenSSL dependency, Option B is viable and license-clean (verified build/MSRV/allowlist/perf) but must be chosen before schema v1 freeze and requires FTS/search redesign and metadata-leakage documentation.

**Unresolved decisions (not decided here):**
1. **D-07 / ADR-0011** — option choice; ADR-0011 remains `Proposed`, not accepted by this spike.
2. **D-15** — headless fallback UX (passphrase vs explicit unencrypted warning vs refuse).
3. **D-22** — data-key recovery/escrow/lost-key behavior; backup restore semantics on fresh host.
4. Backup archive format: age 0.13.0 (147 packages) vs custom XChaCha20-Poly1305+Argon2id (28 packages).
5. SQLCipher per-platform provider/build distribution and vendored OpenSSL toolchain; real Windows/macOS/mobile evidence.
6. `sqlcipher-src` supply-chain trust/update policy (421.0.0 vs 422.0.0; SQLite 3.54.1 vs 3.55.0).
7. Exact `deny.toml` exception/allowlist and attribution wording; acceptability of native OpenSSL in host.
8. Hardening defaults (`cipher_memory_security`, key-check design, extension-loading disablement test, SQLCipher stderr logging).
9. Argon2id parameters/`parallel` feature, passphrase retry/lockout/change flow.
10. Key rotation cadence/triggers, concurrent-reader behavior during rekey.
11. Option B schema/FTS design if chosen; Option C interpretation (SQLCipher + file AEAD vs dual DB backends); mobile D-24; FTS5 compile-flag maintenance test.

**Unverified/limitations:** no Windows/macOS/Android/iOS builds or runs; no vendored-OpenSSL build; tmpfs + loaded shared machine (indicative timings, run variance); no large-DB/concurrent-connection/crash tests; no functional keychain test; no audio/file-encryption prototype; `cargo-deny` advisories/bans/sources not run (licenses only on scratch projects); repo verification suite not run. Scratch artifacts and raw outputs were in `/tmp/opencode/wave1a-a1/` (`sqlcipher-result*.txt`, `sqlcipher-pragmas.txt`, `sqlcipher-deny.txt`, `plain-result*.txt`, `aead-result.txt`, `age-result.txt`), outside the repository.
