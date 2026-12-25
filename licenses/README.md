# Verbatim Upstream License Texts

- **Status:** Maintained third-party license text archive (created 2026-12-25)
- **Index and obligations:** [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)
- **Related:** [NOTICE](../NOTICE), [LICENSE](../LICENSE), [docs/reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](../docs/reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md)

These files are verbatim copies of the upstream notice/license files for the SQLCipher
integration candidate and its dependency chain. They are intentionally not paraphrased or
abbreviated. Files under `sqlcipher/` come from the cargo registry source of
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
```

When dependencies or versions change, replace these files with the exact upstream files for
the selected versions, update the checksums, and update `THIRD_PARTY_NOTICES.md` and
`deny.toml` in the same change.
