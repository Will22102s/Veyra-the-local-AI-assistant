# Verbatim Upstream License Texts

- **Status:** Maintained third-party license text archive (created 2026-12-25; updated 2026-12-28 for WP-R6A `zbus-secret-service-keyring-store 2.0.0` and WP-R8 direct `windows-sys 0.61.2` hardening dependency)
- **Index and obligations:** [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)
- **Related:** [NOTICE](../NOTICE), [LICENSE](../LICENSE), [docs/reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](../docs/reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md)

These files are verbatim copies of the upstream notice/license files for the SQLCipher
integration candidate and its dependency chain, plus the M1-06 platform secret-storage
dependencies. They are intentionally not paraphrased or abbreviated. Files under
`sqlcipher/` come from the cargo registry source of
`sqlcipher-src 421.0.0+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2`
(`rusqlite 0.44.0` → `libsqlite3-sys 0.41.0`, which pins `sqlcipher-src = "=421.0.0"`).
`rusqlite/LICENSE` is the MIT license of both `rusqlite 0.44.0` and `libsqlite3-sys 0.41.0`
(identical upstream text, `Copyright (c) 2014 The rusqlite developers`). Files under
`openssl/` are verbatim files from the OpenSSL `openssl-3.5.5` tag — the system OpenSSL
version observed during spike S-3 on Linux x64 — and are the reference provider notice set;
any different or vendored OpenSSL version selected for a future build must be re-audited and
its exact upstream files added here before distribution.

| File | Upstream source / component | Notes |
|---|---|---|
| `sqlcipher/LICENSE-sqlcipher-src-MIT` | `sqlcipher-src 421.0.0` crate wrapper (`LICENSE`) | MIT — Copyright (c) 2026 Luca Cappelletti |
| `sqlcipher/LICENSE-sqlcipher` | SQLCipher Community Edition 4.21.0 (`sqlcipher/LICENSE-sqlcipher`) | BSD-3-Clause-style — Copyright (c) 2025, ZETETIC LLC |
| `sqlcipher/LICENSE-libtomcrypt` | LibTomCrypt 1.18.2 (`sqlcipher/LICENSE-libtomcrypt`) | Dual public domain / WTFPL v2 |
| `sqlcipher/SQLITE-BLESSING.txt` | SQLite 3.54.1 amalgamation header in `sqlcipher/sqlcipher.c` | Public-domain disclaimer + SQLite Blessing (exact excerpt, lines prefixed `**` as in source) |
| `rusqlite/LICENSE` | `rusqlite 0.44.0` / `libsqlite3-sys 0.41.0` (`LICENSE`) | MIT — Copyright (c) 2014 The rusqlite developers |
| `openssl/LICENSE.txt` | OpenSSL 3.5.5 (`LICENSE.txt`) | Apache-2.0 |
| `openssl/ACKNOWLEDGEMENTS.md` | OpenSSL 3.5.5 (`ACKNOWLEDGEMENTS.md`) | Reference to OpenSSL acknowledgements page |
| `openssl/AUTHORS.md` | OpenSSL 3.5.5 (`AUTHORS.md`) | OpenSSL copyright purposes authors list |
| `keyring-core/LICENSE-APACHE` | `keyring-core 1.0.0` (`LICENSE-APACHE`) | Apache-2.0; identical text to apple/zbus store Apache files below |
| `keyring-core/LICENSE-MIT` | `keyring-core 1.0.0` (`LICENSE-MIT`) | MIT; identical text to apple/zbus store MIT files below |
| `windows-native-keyring-store/LICENSE-APACHE` | `windows-native-keyring-store 1.1.0` (`LICENSE-APACHE`) | Apache-2.0 (Windows store-specific upstream copy) |
| `windows-native-keyring-store/LICENSE-MIT` | `windows-native-keyring-store 1.1.0` (`LICENSE-MIT`) | MIT (Windows store-specific upstream copy) |
| `apple-native-keyring-store/LICENSE-APACHE` | `apple-native-keyring-store 1.0.2` (`LICENSE-APACHE`) | Apache-2.0 |
| `apple-native-keyring-store/LICENSE-MIT` | `apple-native-keyring-store 1.0.2` (`LICENSE-MIT`) | MIT |
| `zbus-secret-service-keyring-store/LICENSE-APACHE` | `zbus-secret-service-keyring-store 2.0.0` (`LICENSE-APACHE`; byte-identical to 1.0.1) | Apache-2.0 |
| `zbus-secret-service-keyring-store/LICENSE-MIT` | `zbus-secret-service-keyring-store 2.0.0` (`LICENSE-MIT`; byte-identical to 1.0.1) | MIT |
| `rustix/LICENSE-APACHE` | `rustix 1.1.7` (`LICENSE-APACHE`) | Apache-2.0 |
| `rustix/LICENSE-Apache-2.0_WITH_LLVM-exception` | `rustix 1.1.7` (`LICENSE-Apache-2.0_WITH_LLVM-exception`) | Apache-2.0 WITH LLVM-exception alternative |
| `rustix/LICENSE-MIT` | `rustix 1.1.7` (`LICENSE-MIT`) | MIT alternative |
| `windows-sys/LICENSE-APACHE` | `windows-sys 0.61.2` (`license-apache-2.0`) | Apache-2.0; WP-R8 direct Windows ACL/reparse FFI dependency (already transitively locked) |
| `windows-sys/LICENSE-MIT` | `windows-sys 0.61.2` (`license-mit`) | MIT — Copyright (c) Microsoft Corporation; WP-R8 direct Windows ACL/reparse FFI dependency |

The M1-06 files were copied verbatim from the cargo registry sources resolved in
`Cargo.lock` for the platform secret-storage dependency set (`keyring-core`,
`windows-native-keyring-store`, `apple-native-keyring-store`,
`zbus-secret-service-keyring-store`, and `rustix`); transitive crates are recorded in
`Cargo.lock` and covered by the release notice-bundle process in `THIRD_PARTY_NOTICES.md`.
WP-R6A (2026-12-28) re-verified the `zbus-secret-service-keyring-store 2.0.0` crate source
and confirmed its `LICENSE-APACHE`/`LICENSE-MIT` files are byte-identical to the preserved
1.0.1 files, so the checksums below remain unchanged; `secret-service 6.0.0` and `zbus 6.9.0`
are transitive and recorded in `Cargo.lock` (MIT OR Apache-2.0 and MIT respectively).
WP-R8 (2026-12-28) added `windows-sys 0.61.2` as a direct dependency for the feature-gated
Windows ACL/DACL/reparse hardening module; its verbatim upstream `license-apache-2.0` and
`license-mit` files were copied from the locked crate source and indexed below.

## Integrity checksums (SHA-256, recorded 2026-12-25)

```
58dee45791f007ced048114717f86672778fe75c551827c57e760861446ce3c3  licenses/openssl/ACKNOWLEDGEMENTS.md
b9f638dfc06b59c2d3b808186c3b30f713805a5db390f5b77b1703ac58acb83e  licenses/openssl/AUTHORS.md
7d5450cb2d142651b8afa315b5f238efc805dad827d91ba367d8516bc9d49e7a  licenses/openssl/LICENSE.txt
c10c1f27337546471e5f7e4e97fdd398b35b9d4e126115dcd22de8d8e65abf6f  licenses/rusqlite/LICENSE
8f196cb13afd271f5e267fd29543fc454596382ad580e7592709492843996ac8  licenses/sqlcipher/LICENSE-libtomcrypt
2a2826f6acf46fa650730cf42cbb22a642be33a7ef119c9c4f4bf6daf3bef48e  licenses/sqlcipher/LICENSE-sqlcipher
413f82e0f4f8191a8624a7b7b2c9809466f7f3d930ad52a74ad29f2dd907881d  licenses/sqlcipher/LICENSE-sqlcipher-src-MIT
8d0691b141d104dc1e5c41f51f835201fad0c9b325d6a0c18a5ec90eea0010fc  licenses/sqlcipher/SQLITE-BLESSING.txt
78ebc2ea2a1cec9cbec2e1a6fc15e73474fe22bdad7575518e7f4628651d49c4  licenses/keyring-core/LICENSE-APACHE
157cc607717b1b372a69f6b4526f6ad18c1279af9f3267835cca2943f37bc07d  licenses/keyring-core/LICENSE-MIT
c50e49cbc9917204c7e1d9c046342069e839c4947ef8c6027d23a3184ae73706  licenses/windows-native-keyring-store/LICENSE-APACHE
1b9916aeb17b63b74372d5493b6c6ce828eef2853e1dc48ac2bba701f148920c  licenses/windows-native-keyring-store/LICENSE-MIT
78ebc2ea2a1cec9cbec2e1a6fc15e73474fe22bdad7575518e7f4628651d49c4  licenses/apple-native-keyring-store/LICENSE-APACHE
157cc607717b1b372a69f6b4526f6ad18c1279af9f3267835cca2943f37bc07d  licenses/apple-native-keyring-store/LICENSE-MIT
78ebc2ea2a1cec9cbec2e1a6fc15e73474fe22bdad7575518e7f4628651d49c4  licenses/zbus-secret-service-keyring-store/LICENSE-APACHE
157cc607717b1b372a69f6b4526f6ad18c1279af9f3267835cca2943f37bc07d  licenses/zbus-secret-service-keyring-store/LICENSE-MIT
a60eea817514531668d7e00765731449fe14d059d3249e0bc93b36de45f759f2  licenses/rustix/LICENSE-APACHE
268872b9816f90fd8e85db5a28d33f8150ebb8dd016653fb39ef1f94f2686bc5  licenses/rustix/LICENSE-Apache-2.0_WITH_LLVM-exception
23f18e03dc49df91622fe2a76176497404e46ced8a715d9d2b67a7446571cca3  licenses/rustix/LICENSE-MIT
c16f8dcf1a368b83be78d826ea23de4079fe1b4469a0ab9ee20563f37ff3d44b  licenses/windows-sys/LICENSE-APACHE
c2cfccb812fe482101a8f04597dfc5a9991a6b2748266c47ac91b6a5aae15383  licenses/windows-sys/LICENSE-MIT
```

When dependencies or versions change, replace these files with the exact upstream files for
the selected versions, update the checksums, and update `THIRD_PARTY_NOTICES.md` and
`deny.toml` in the same change.
