# Veyra — Third-Party Notices and Licensing Information

- **Status:** Maintained notice structure established 2026-12-25 (governance/compliance); updated 2026-12-28 for WP-R6A (`zbus-secret-service-keyring-store 2.0.0` / `secret-service 6.0.0` / `zbus 6.9.0` security remediation) and WP-R8 (direct `windows-sys 0.61.2` dependency for feature-gated Windows secret-store ACL/reparse hardening)
- **Related:** [LICENSE](LICENSE) (Apache-2.0), [NOTICE](NOTICE), [licenses/README.md](licenses/README.md), [docs/reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](docs/reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md), [deny.toml](deny.toml)
- **Decision context:** The owner conditionally approved D-07 (SQLCipher Community Edition
  direction) on 2026-12-25 subject to mandatory conditions. **SQLCipher is not yet enabled or
  linked in the current provisional storage baseline**; the SQLCipher entries below are
  required notices prepared for activation, not a claim that the dependency is already
  distributed. [OPEN_DECISIONS.md](docs/OPEN_DECISIONS.md) records D-07 as not closed.

## Distribution requirements

- Every Veyra source distribution and binary distribution must retain `LICENSE`, `NOTICE`,
  this `THIRD_PARTY_NOTICES.md`, and the complete verbatim texts under `licenses/`.
- No upstream notice or license text may be abbreviated, paraphrased or replaced by a
  copyright line alone. Required copyright notices, conditions, disclaimers and attribution
  must be reproduced as provided upstream.
- The current headless application must ship these files alongside its binaries and
  documentation; release/install packaging must place them in a documented, user-accessible
  platform-standard location (for example `/usr/share/doc/veyra/` on Linux, `Resources/` in
  the macOS application bundle, and an installed `licenses`/docs folder referenced from the
  Windows Start Menu/About location). Source archives include the repository root files.
- Any future graphical application must provide an accessible About / Open Source Licenses
  screen that displays the third-party notices and allows the user to read the complete
  license texts under `licenses/` (and any additional dependency notices). The headless CLI
  documentation and `--version`/help documentation must identify the installed notice path.
- Model weights are not distributed with Veyra and remain under their publishers' licenses.
- This file is the index and rule set. A release checklist must generate/verify the complete
  notice inventory for the exact `Cargo.lock` and bundled binaries; the entries below cover
  the current encryption/licensing scope plus the notice process for other third-party
  libraries.

## Current notice inventory (as of 2026-12-25)

| Component | Version / status | License | Required notice / text |
|---|---|---|---|
| Veyra core | repository | Apache-2.0 | `LICENSE`, `NOTICE` |
| `rusqlite` | 0.44.0 (current dependency; MIT) | MIT — Copyright (c) 2014 The rusqlite developers | copyright and permission notice; verbatim `licenses/rusqlite/LICENSE` |
| `libsqlite3-sys` | 0.41.0 (current dependency; MIT) | MIT — Copyright (c) 2014 The rusqlite developers | same verbatim text `licenses/rusqlite/LICENSE` |
| SQLite (current plain bundled baseline) | 3.55.0 per S-3 observation (not SQLCipher) | Public domain; author disclaims copyright; SQLite Blessing | Include public-domain disclaimer + blessing text; the same standard upstream blessing wording is reproduced in `licenses/sqlcipher/SQLITE-BLESSING.txt` |
| `keyring-core` | 1.0.0 (M1-06 keyring ecosystem; direct dependency) | MIT OR Apache-2.0 | copyright/permission/license text; verbatim `licenses/keyring-core/LICENSE-APACHE` and `LICENSE-MIT` |
| `windows-native-keyring-store` | 1.1.0 (M1-06; Windows Credential Manager adapter) | MIT OR Apache-2.0 | verbatim `licenses/windows-native-keyring-store/LICENSE-APACHE` and `LICENSE-MIT` (store-specific upstream copies) |
| `apple-native-keyring-store` | 1.0.2 (`keychain` feature; M1-06 macOS Keychain adapter) | MIT OR Apache-2.0 | verbatim `licenses/apple-native-keyring-store/LICENSE-APACHE` and `LICENSE-MIT` |
| `zbus-secret-service-keyring-store` | 2.0.0 (`crypto-rust`; M1-06/WP-R6A Linux Secret Service adapter; was 1.0.1) | MIT OR Apache-2.0 | verbatim `licenses/zbus-secret-service-keyring-store/LICENSE-APACHE` and `LICENSE-MIT` (identical upstream MIT/Apache-2.0 texts in 2.0.0; SHA-256 unchanged) |
| `rustix` | 1.1.7 (M1-06 Unix directory-fd/permission operations) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | verbatim `licenses/rustix/LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT`; allowlist satisfied by the Apache-2.0/MIT alternatives |
| `windows-sys` | 0.61.2 (WP-R8 direct dependency; feature-gated Windows ACL/DACL/reparse FFI; already in the locked graph transitively) | MIT OR Apache-2.0 | verbatim `licenses/windows-sys/LICENSE-APACHE` and `LICENSE-MIT` (MIT — Copyright (c) Microsoft Corporation) |
| Other third-party Rust crates | recorded in `Cargo.lock` | allowlisted permissive licenses per `deny.toml`; SQLCipher-only exception below | full notice inventory and license texts must be included for binary distributions; update when `Cargo.lock` or features change |

## SQLCipher Community Edition integration — prepared notices (effective when D-07 is activated)

**Selected candidate (verified from the actual crate sources on 2026-12-25):**
`rusqlite 0.44.0` → `libsqlite3-sys 0.41.0` → build-dependency `sqlcipher-src` pinned
`=421.0.0` (`sqlcipher-src 421.0.0+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2`),
containing **SQLCipher Community Edition 4.21.0**, **SQLite 3.54.1**, and **LibTomCrypt
1.18.2** sources. The intended native `bundled-sqlcipher` feature uses a crypto provider as
described below; the exact compiled configuration must be re-verified from the activated
`Cargo.lock` before release. Activation must verify the resolved lockfile contains only
`sqlcipher-src 421.0.0+...` (an upstream `422.0.0` exists and can enter via optional wasm
paths, outside the scoped `deny.toml` exception) and that default-feature workspace CI does
not graph `422.0.0`; re-audit before any upgrade.

### 1. SQLCipher Community Edition 4.21.0

- **Copyright notice:** `Copyright (c) 2025, ZETETIC LLC` / `All rights reserved.`
- **License:** BSD-3-Clause-style terms (three conditions, disclaimer and no-endorsement
  clause). The complete upstream text is reproduced verbatim in
  [`licenses/sqlcipher/LICENSE-sqlcipher`](licenses/sqlcipher/LICENSE-sqlcipher).
- **Obligations:** source redistributions must retain the copyright notice, conditions list
  and disclaimer; binary redistributions must reproduce the copyright notice, conditions
  list and disclaimer in the documentation and/or other materials provided with the
  distribution; neither the name of ZETETIC LLC nor the names of its contributors may be
  used to endorse or promote products derived from this software without prior written
  permission. The full disclaimer of warranties and limitation of liability applies.

### 2. `sqlcipher-src` crate wrapper

- **Copyright notice:** `Copyright (c) 2026 Luca Cappelletti`
- **License:** MIT. Complete upstream text:
  [`licenses/sqlcipher/LICENSE-sqlcipher-src-MIT`](licenses/sqlcipher/LICENSE-sqlcipher-src-MIT).
- **Obligation:** include the copyright notice and permission notice in all copies or
  substantial portions of the Software.

### 3. SQLite 3.54.1 (included in the SQLCipher amalgamation)

- **Status:** public domain; the author disclaims copyright to this source code.
- **Required text:** the SQLite Blessing, reproduced verbatim from the upstream amalgamation
  header in [`licenses/sqlcipher/SQLITE-BLESSING.txt`](licenses/sqlcipher/SQLITE-BLESSING.txt)
  (the standard disclaimer + blessing: `May you do good and not evil. May you find
  forgiveness for yourself and forgive others. May you share freely, never taking more than
  you give.`). No warranty is provided.

### 4. LibTomCrypt 1.18.2 (included in the `sqlcipher-src` source crate)

- **License:** dual-licensed, at the user's choice, as public domain (Tom St Denis) or
  WTFPL version 2 (Copyright (C) 2004 Sam Hocevar). Both upstream alternatives are kept
  verbatim in [`licenses/sqlcipher/LICENSE-libtomcrypt`](licenses/sqlcipher/LICENSE-libtomcrypt).
- **Scope note:** native `libsqlite3-sys` `bundled-sqlcipher` builds on this project's Linux
  target compile SQLCipher against OpenSSL/CommonCrypto and do not compile the LibTomCrypt
  translation units; the `sqlcipher-src` crate nevertheless carries LibTomCrypt sources and
  declares `WTFPL` in its package license expression. Include this notice for the crate and
  for any build that uses LibTomCrypt. `deny.toml` grants `blessing` and `WTFPL` only to
  `sqlcipher-src =421.0.0`.

### 5. OpenSSL provider (conditional on linkage/bundling)

- **Observed Linux S-3 provider:** system OpenSSL 3.5.5 (`libcrypto`), Apache-2.0. Reference
  verbatim files are stored under `licenses/openssl/`: `LICENSE.txt` (the upstream OpenSSL
  3.5.5 Apache-2.0 license text with terms and disclaimers, as shipped — no appendix in the
  upstream file), `ACKNOWLEDGEMENTS.md`, and `AUTHORS.md` (OpenSSL authors for copyright
  purposes, including OpenSSL Software Services, Inc., OpenSSL Software Foundation, Inc., and
  Google LLC). The official `openssl-3.5.5` tag has no separate `NOTICE.txt`; these are the
  upstream license/acknowledgement/author files for that version.
- **Vendored builds:** `rusqlite`'s `bundled-sqlcipher-vendored-openssl` feature adds
  `openssl-sys/vendored` (`openssl-src` crate; crates.io metadata for candidate
  `400.1.0+4.1.0` is `MIT/Apache-2.0`, not currently in `Cargo.lock`). Any vendored OpenSSL
  version must be pinned and its exact upstream `LICENSE`, `NOTICE`/acknowledgements and
  authors files added here and distributed with the binary.
- **Apple platform:** when OpenSSL is absent on Apple targets, `libsqlite3-sys` compiles
  SQLCipher against the OS CommonCrypto provider and links the Security/CoreFoundation
  frameworks. CommonCrypto is provided by the OS and is not bundled source.
- **Windows:** `bundled-sqlcipher` requires an explicit OpenSSL installation
  (`OPENSSL_DIR`/`OPENSSL_LIB_DIR` + `OPENSSL_INCLUDE_DIR`, linking `libcrypto`) or the
  vendored-openssl feature. Windows binary distribution must include the exact OpenSSL
  license/notices for whichever provider is selected.

### 6. Other third-party libraries

All other Rust dependencies in `Cargo.lock` must be covered by the license allowlist in
`deny.toml` (MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0, CC0-1.0)
and must have their required notices and license texts included in binary distributions.
MPL-2.0 requires an explicit reviewed exception. When a new dependency or feature is added,
the change must update this notice index, the verbatim texts under `licenses/` where
required, and `deny.toml`; CI must run `cargo deny check licenses`.

## M1-06/WP-R6A platform secret-storage dependencies

M1-06 adds the maintained keyring-rs component crates directly so Veyra controls the native
store per platform: `keyring-core 1.0.0`, `windows-native-keyring-store 1.1.0`
(Credential Manager), `apple-native-keyring-store 1.0.2` with `keychain` (macOS Keychain),
and `zbus-secret-service-keyring-store` with `crypto-rust` (Linux Secret Service), plus
`rustix 1.1.7` for Linux/macOS directory-fd and permission operations. **WP-R6A (2026-12-28)
upgraded `zbus-secret-service-keyring-store` from 1.0.1 to the published maintained 2.0.0
release** to remediate `RUSTSEC-2026-0724` (zbus D-Bus unknown-header-field denial of
service); 2.0.0 uses `secret-service 6.0.0` and `zbus 6.9.0` (patched `>= 6.9.0`) while
retaining `keyring-core ^1` compatibility (pinned 1.0.0 unchanged) and the same
`MIT OR Apache-2.0` license. Direct crates carry `MIT OR Apache-2.0` (rustix also offers
`Apache-2.0 WITH LLVM-exception` and `Apache-2.0`/`MIT` alternatives), already compatible
with the `deny.toml` allowlist; no new license exception was added. The current `Cargo.lock`
graph contains 158 packages (M1-06's initial graph had 190; WP-R6A removed 39 old
async-io/zbus-5/secret-service-5 packages and added 7 packages: `secret-service 6.0.0`,
`zbus 6.9.0`, `zbus-secret-service-keyring-store 2.0.0`, `zbus_macros 6.9.0`,
`zbus_utils 6.2.0`, `zocket 0.2.2`, `zruntime 0.2.5`); metadata audit found all selected
license expressions allowlist-compatible (including `MIT`, `MIT OR Apache-2.0`, `Apache-2.0
OR MIT`, `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`, `Unlicense OR MIT` satisfied
by MIT, `MIT OR Apache-2.0 OR LGPL-2.1-or-later`, and `(MIT OR Apache-2.0) AND Unicode-3.0`;
`cargo deny check licenses` passes with no new exception). WP-R8 added `windows-sys 0.61.2`
as a direct dependency for the feature-gated Windows fallback hardening module; it was
already present in the locked graph, so no new package or license exception was added.
Verbatim upstream license texts for the direct keyring/rustix/windows-sys
dependencies are preserved under `licenses/keyring-core/`,
`licenses/windows-native-keyring-store/`, `licenses/apple-native-keyring-store/`,
`licenses/zbus-secret-service-keyring-store/`, `licenses/rustix/` and (WP-R8)
`licenses/windows-sys/`; `licenses/README.md` records provenance and SHA-256 checksums. The 2.0.0 adapter's `LICENSE-APACHE` and
`LICENSE-MIT` files are byte-identical to the preserved 1.0.1 texts (hashes unchanged).
Local `cargo deny check` on 2026-12-28 (WP-R6A) passes with `advisories ok, bans ok,
licenses ok, sources ok`; remaining informational warnings are the inactive SQLCipher
exception, five unmatched global license allowances, and duplicate `windows-link`/
`windows-sys` (the prior `syn` duplicate was removed with zbus 5). The full lockfile-wide
notice bundle for binary releases remains the release-checklist obligation described above.
SQLCipher is not activated by these dependencies and D-07 remains conditionally approved /
not closed.

## Maintenance

Update this file, `licenses/`, `NOTICE`, and `deny.toml` together whenever dependencies,
feature flags or bundled binaries change. Re-verify the exact crate versions and license
files from the fetched sources/lockfile; do not rely only on metadata or a single copyright
line. See the owner approval record for D-07's outstanding conditions.
