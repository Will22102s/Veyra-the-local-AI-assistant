# Veyra — WP-R8 M1-06 Platform Secret-Storage Closure Report

- **Status:** **COMPLETE WITH CONDITIONS** — macOS extended-ACL verification and Windows feature-gated owner-only DACL/reparse/path/safe-file hardening delivered and verified on Linux plus cross-target compile/clippy; **native Windows 11 and macOS 14+ runtime evidence remains outstanding**, Windows file fallback remains disabled/fail-closed by default pending native verification, and **M1-06 remains complete with conditions, NOT fully closed**. M1 remains NOT complete.
- **Date:** 2026-12-28 (work package); post-implementation A2/A3 review closure recorded 2026-12-29
- **Work package:** WP-R8 — M1-06 Platform Secret-Storage Closure
- **Reviewed repository state:** branch `main`, HEAD `219e4149859b36ca8f5d4ab19a24bdd711479da4` (`docs: record WP-R7 M2 contract integration hardening`), equal to `origin/main`
- **Scope:** Close the remaining M1-06 platform implementation/verification conditions without weakening D-15: macOS extended-ACL inspection, Windows ACL/DACL/reparse/path/safe-file hardening behind an explicit non-default Cargo feature, security/regression tests, dependency/license notices, authoritative document synchronization, Graphify refresh and this report. **No** production pairing/M6, **no** PAKE or TLS provider selection, **no** D-06/D-21 closure, **no** D-15/D-22 change, **no** SQLCipher activation or schema freeze, **no** Wave 1B/M3 or M4–M7 work, **no** M6-02 unlock UX, **no** CI workflow edit, and **no** staging/commit/push.
- **Related:** [OPEN_DECISIONS.md](../OPEN_DECISIONS.md) (D-15), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md) (M1-06), [PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md), [SYSTEM_COMPONENTS.md](../SYSTEM_COMPONENTS.md) §9, [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [STORAGE_DESIGN.md](../STORAGE_DESIGN.md), [ARCHITECTURE.md](../ARCHITECTURE.md), [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md), [THREAT_MODEL.md](../THREAT_MODEL.md), [RISK_REGISTER.md](../RISK_REGISTER.md), [ASSUMPTIONS.md](../ASSUMPTIONS.md), [SECURITY_RESEARCH.md](../SECURITY_RESEARCH.md), [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md), [licenses/README.md](../../licenses/README.md), [status/CURRENT_STATUS.md](../status/CURRENT_STATUS.md)

> **Summary:** WP-R8 implements the platform hardening deferred by M1-06. macOS now rejects extended ACLs via a narrow audited `acl_get_fd_np` check on the root and every opened/created file. Windows receives an owner-only protected-DACL/reparse/path/safe-file implementation compiled only behind the non-default `windows-file-fallback` feature; the default Windows build remains fail-closed (`Unsupported`, capability `None`). The D-15 crypto format (`VYRSMET1`/`VYRKEY01`), AAD, Argon2id profile and zeroization behavior are unchanged. Linux verification passed on both toolchains; Windows and macOS code is cross-target compile/clippy verified only, **not** natively executed, so native Windows 11/macOS 14+ runtime evidence remains a condition.

---

## 1. Executive verdict

| Area | Verdict | Evidence |
|---|---|---|
| macOS extended-ACL verification | **PASS (compile-only on macOS)** | Narrow audited FFI `acl_get_fd_np(fd, ACL_TYPE_EXTENDED)` in `file_fallback.rs`; rejects any non-NULL ACL; `ENOENT` means no ACL; every other lookup error fails closed. Applied to root fd, existing target, temp file before publication and final file checks. New ignored/native test `macos_extended_acl_is_rejected_on_root_and_key_files` (not run locally) |
| Windows file-fallback hardening | **PASS (cross-target compile/clippy only; feature-gated, default fail-closed)** | `file_fallback/windows.rs`: local fixed NTFS only (`GetDriveTypeW`/`GetVolumeInformationW`), existing parent required, ancestor/root/target reparse checks with `FILE_FLAG_OPEN_REPARSE_POINT`, pure cross-platform UTF-16 path validator (`windows_path.rs`), token-derived current-user SID, SDDL protected owner-only DACL via `SECURITY_ATTRIBUTES`, per-handle `GetSecurityInfo` validation (valid SD, owner/SID match, `SE_DACL_PRESENT|SE_DACL_PROTECTED`, `IsValidAcl`, ACE bounds, current-user allow-only, no inherited/foreign/deny ACEs), handle-based `FileRenameInfo` and `FILE_DISPOSITION_INFO` deletion |
| D-15 preservation | **PASS** | No crypto/format/AAD/zeroization changes; no plaintext or development unencrypted mode; fallback selection still fails closed without approved key source; pairing secrets remain memory-only; no new crypto dependency versions |
| Fail-closed default | **PASS** | `windows-file-fallback` is non-default and Windows-only; default Windows build compiles the `Unsupported` implementation and capability `None`; fail-closed fallback test remains active on Windows without the feature; non-Windows non-macOS targets still fail closed |
| Feature/dependency hygiene | **PASS** | Optional Windows-target `argon2`/`chacha20poly1305`/`sha2`/`windows-sys` tied to `windows-file-fallback`; workspace pins `windows-sys = "=0.61.2"` (already transitively locked); `Cargo.lock` gains one dependency edge; verbatim `licenses/windows-sys/` texts and notices added |
| Tests | **PASS on Linux; native Windows/macOS tests compile only** | 4 pure Windows path-validation tests run on Linux (including path/component length bounds); existing fallback/tamper/permission/symlink/FIFO/redaction/fail-closed tests pass; real Linux Secret Service round-trip passed; macOS ACL test and 7 Windows feature tests are written and cross-target type/compile-checked but **not executed natively** |
| Verification (Linux, both toolchains) | **PASS** | Rust 1.95.0 pinned and Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`): fmt/clippy/tests/docs pass — **256 passed, 0 failed, 1 ignored** default and `--no-default-features`; platform-only `-p veyra-platform --no-default-features` **63 passed, 0 failed, 0 ignored**; platform default **64 passed, 1 ignored**; cross-target `cargo clippy` passes for Windows default, Windows `--features windows-file-fallback` and macOS (compile-only, pinned toolchain); `cargo deny check` passes; `git diff --check` exit 0 |
| Independent reviews | **Completed — security PASS WITH REQUIRED FIXES; code PASS WITH FIXES (Low severity)** | Pre-implementation security review A1 completed (F1–F11 addressed); post-implementation security review A2 completed **PASS WITH REQUIRED FIXES** (F1–F4 addressed/accepted — §8); post-implementation code review A3 completed **PASS WITH FIXES** (4 Low findings fixed — §8); both post-implementation reviews are source-only and cannot substitute for native runtime evidence |
| Decision states | **PRESERVED** | D-05 OPEN; D-06 OPEN; D-07 conditionally approved NOT closed; D-15 approved with M1-06 conditions (now platform hardening implemented, native evidence still open); D-21 OPEN; D-22 approved/implementation pending; ADR-0009/0010/0011 Proposed; schema v1 unfrozen; M1/M2 NOT COMPLETE; no later authorization |

**WP-R8 is COMPLETE WITH CONDITIONS.** The implementation/verification conditions that could be closed in this Linux environment are closed. Native Windows 11 and macOS 14+ runtime evidence (including native execution of the feature-gated Windows tests, macOS `chmod +a` ACL test, Windows Credential Manager and macOS Keychain runtime checks) could not be produced locally and remains an explicit M1-06/M7 condition. Windows file fallback remains disabled by default until that evidence exists. No owner decision is required by WP-R8 itself.

---

## 2. Repository state and scope discipline

| Item | Value |
|---|---|
| Branch | `main` |
| HEAD / tracking | `219e4149859b36ca8f5d4ab19a24bdd711479da4` — `docs: record WP-R7 M2 contract integration hardening`; equal to `origin/main` |
| Pre-existing owner-local modifications (preserved untouched) | `.obsidian/app.json`, `.obsidian/appearance.json`, `.obsidian/core-plugins.json` |
| Pre-existing untracked owner files (preserved) | `.commandcode/settings.json`, `.commandcode/taste/taste.md`, `docs/reviews/GIT_COMMIT_PUSH_REPORT.md` |
| Ignored local/generated content | `.opencode/` (including task checkpoint), `graphify-out/`, `target/`, `target/wp-r8-verify/` |
| `.DataByte AI/` | **Absent**; not created or modified |
| Staged changes / commits / pushes | **None**; WP-R8 changes remain unstaged/uncommitted |
| Remote CI | No remote CI evidence exists for HEAD `219e414` or WP-R8 uncommitted changes; remote CI run `52205441715` previously succeeded on `41f201de`. WP-R8 did **not** edit `.github/workflows/ci.yml` and proposes a Windows feature step in `RUST_WORKSPACE_DESIGN.md` §12 |
| Scope discipline | No destructive Git, no owner-local file modification, no global OpenCode configuration or Python Desktop Release Auditor modification, no workflow edit |

**Explicitly not done:** no production pairing/TLS/auth code, no PAKE/TLS provider approval, no D-06/D-21 approval, no D-15 policy change or D-22 implementation, no SQLCipher/schema freeze/real user data, no M3–M7/Wave 1B/Phase 1 authorization, no M6-02 unlock UX, no new crypto format or algorithms, no default Windows fallback activation.

---

## 3. Security design implemented

### 3.1 macOS extended-ACL verification

- POSIX mode/UID checks do not detect macOS extended ACLs; `getxattr(com.apple.system.Security)` was rejected as unreliable/EPERM-prone during design.
- `verify_no_extended_acl(file)` in `crates/veyra-platform/src/secret_store/file_fallback.rs` calls `acl_get_fd_np(fd, ACL_TYPE_EXTENDED)` (`0x100`) through a narrow audited `unsafe extern "C"` block with explicit safety comments.
  - Non-NULL ACL → `UnsafePermissions` (rejected).
  - NULL + `ENOENT` (`ErrorKind::NotFound`) → no extended ACL.
  - Any other lookup error → fail closed (`ReadFailure::Io`).
  - `acl_free` is called exactly once on a returned ACL handle; its return value is ignored and the ACL is still rejected.
- Checks run on the root directory handle and on every regular file handle opened/created by the store (`validate_root_file`/`validate_regular_file`), plus explicit pre-publication checks on temp files before `renameat`/`linkat`.
- Added `macos_extended_acl_is_rejected_on_root_and_key_files` integration test using `/bin/chmod +a` against both a key file and the root directory. **Compiled only for macOS; not executed locally.**

### 3.2 Windows file fallback (`windows-file-fallback`, non-default)

`crates/veyra-platform/src/secret_store/file_fallback/windows.rs` and `windows_path.rs` implement the fallback for Windows only when the feature is enabled. The default Windows build retains the fail-closed `Unsupported` implementation and `SecretStoreCapability::None`.

Controls implemented (addressing pre-implementation security review findings F1–F11):

| Control | Implementation |
|---|---|
| Path safety | Pure UTF-16 `windows_path::validate_root_wide`/`validate_component_wide`: absolute local drive path only; rejects UNC/verbatim/device prefixes, `.`/`..`, empty components, trailing separator, ADS/colons, illegal characters, control chars, NUL, trailing dots/spaces, reserved device names (including `CON .txt`, `COM0`–`COM9`, `COM¹`/`COM²`/`COM³`, `LPT0`–`LPT9`, `LPT¹`/`LPT²`/`LPT³`, `CONIN$`, `CONOUT$`), root paths over 185 UTF-16 units and components over 255 UTF-16 units. The 185-unit root bound leaves room for the longest fixed store file name (`key-<64 hex>.vkey`, 73 units) plus separator within Win32 `MAX_PATH` minus NUL (185 + 1 + 73 = 259). Unit-tested on Linux (4 tests, including length and derived-path boundaries) |
| Volume restriction | `GetDriveTypeW` must be `DRIVE_FIXED` and `GetVolumeInformationW` must report `NTFS`; other volumes/filesystems fail closed |
| Parent/ancestor checks | `create` requires an existing parent directory (missing ancestors are not created; documented in `windows.rs`/`file_fallback.rs`); ancestors are opened with `FILE_FLAG_OPEN_REPARSE_POINT` and reject reparse points/non-directories; creation does not rely on inherited ancestor DACLs or null security descriptors |
| User identity | Current-user SID is obtained from the process token (`OpenProcessToken`/`GetTokenInformation(TokenUser)`); SID string via `ConvertSidToStringSidW`; no environment-variable or username derivation |
| Owner-only DACL creation | `SECURITY_ATTRIBUTES` built from SDDL `O:<sid>D:P(A;OICI;FA;;;<sid>)` for directories or `O:<sid>D:P(A;FA;;;<sid>)` for files (protected DACL, single full-access allow ACE for the current user); `CreateDirectoryW`/`CreateFileW(CREATE_NEW)` use the descriptor atomically |
| Per-handle verification | `GetSecurityInfo(SE_FILE_OBJECT, OWNER|DACL)` on every opened/created handle: `IsValidSecurityDescriptor`, owner matches current user (via both returned owner and descriptor owner), `SE_DACL_PRESENT` and `SE_DACL_PROTECTED`, non-null `IsValidAcl`, `AclSizeInformation` bounds, each ACE pointer/size bounded, only `ACCESS_ALLOWED_ACE_TYPE`, no `INHERITED_ACE`, SID equal to current user; any failure or lookup error fails closed |
| Reparse-point handling | Ancestors, root, existing targets and key files are opened with `FILE_FLAG_OPEN_REPARSE_POINT` and rejected if `FILE_ATTRIBUTE_REPARSE_POINT` is present; root handle is retained and re-verified on every operation (`verify_root` also re-checks ancestors) |
| Atomic writes/publication | Random same-directory `.tmp-*` files created with `CREATE_NEW` + share-none and owner-only DACL; metadata published with handle-based `SetFileInformationByHandle(FileRenameInfo)` and `ReplaceIfExists = false` (no clobber); per-key updates validate existing target, write temp, replace via handle rename; failure paths mark temp handles for delete and clean up; temp handles are validated before publication and no post-publication validation error is reported once the target is live |
| Deletion | Key file is opened with `DELETE` access and `OPEN_REPARSE_POINT`, validated, then deleted via handle-based `FILE_DISPOSITION_INFO` |
| Bounded reads/buffers | File length checked against format bounds and read with a bounded take; aligned buffers with checked sizes/offsets for token/SID/rename structures; null-terminated UTF-16 conversions with embedded-NUL rejection |
| Residual limits documented | Same-user malware, administrator ownership takeover, un-audited ancestor DACLs, path-vs-handle races by a same-user attacker, rollback of valid ciphertext, and lack of native runtime verification are documented residual risks; Windows fallback stays off by default |

`SecretPassphrase::as_bytes` and shared crypto helpers are enabled for the Windows feature build without changing any cryptographic behavior or format.

### 3.3 Feature and dependency gating

- `crates/veyra-platform/Cargo.toml`: new non-default Windows-only feature `windows-file-fallback = ["dep:argon2", "dep:chacha20poly1305", "dep:sha2", "dep:windows-sys"]`; Windows-target `argon2`, `chacha20poly1305`, `sha2` and `windows-sys` are optional and only activated with the feature; existing Linux/macOS dependency set unchanged.
- Workspace `Cargo.toml`: pins `windows-sys = "=0.61.2"` with the narrow feature set used by the audited FFI; `Cargo.lock` adds only the direct `windows-sys` edge to `veyra-platform` (no new package or advisory/license exception).
- Notices/licenses: verbatim upstream `licenses/windows-sys/LICENSE-APACHE` and `LICENSE-MIT` added with SHA-256 entries in `licenses/README.md`; `THIRD_PARTY_NOTICES.md` and `NOTICE` updated. Direct dependency already existed transitively in the locked graph.
- `crates/veyra-platform/src/lib.rs` docs updated: no longer claims the crate contains no `unsafe`; unsafe is confined to narrow audited modules.

---

## 4. Tests added or changed

| Test | Platform/run status |
|---|---|
| `secret_store::file_fallback::windows_path::tests::accepts_local_absolute_drive_paths` | Runs on Linux — passed |
| `...::rejects_non_local_relative_and_ambiguous_forms` (incl. UNC, verbatim/device, ADS, reserved names `CON .txt`, trailing dot/space, control chars) | Runs on Linux — passed |
| `...::component_validation_rejects_illegal_names` | Runs on Linux — passed |
| `...::enforces_path_and_component_length_bounds` (accepted 255-unit component and 185-unit root; rejected 256-unit component, 186-unit root and old 259-unit root; asserted longest derived key path 185 + 1 + 73 = 259 and temp path 185 + 1 + 37 = 223) | Runs on Linux — passed |
| `windows::tests::windows_fallback_roundtrip_reopen_replace_delete_and_no_plaintext` | Windows + feature; compile-checked only, not run locally |
| `windows::tests::windows_rejects_invalid_paths_without_creating_root` | Windows + feature; compile-checked only |
| `windows::tests::windows_requires_existing_parent_and_rejects_directory_as_key` | Windows + feature; compile-checked only |
| `windows::tests::windows_rejects_extra_acl_on_root_and_key_file` (`icacls /grant *S-1-1-0:(R)`) | Windows + feature; compile-checked only |
| `windows::tests::windows_rejects_unprotected_inherited_dacl` (`icacls /inheritance:e`) | Windows + feature; compile-checked only |
| `windows::tests::windows_rejects_reparse_root_and_reparse_key_file` (`mklink /J` junctions) | Windows + feature; compile-checked only |
| `windows::tests::windows_oversize_update_preserves_existing_and_cleans_temp` | Windows + feature; compile-checked only |
| `macos_extended_acl_is_rejected_on_root_and_key_files` (`/bin/chmod +a`) | macOS only; compile-checked only, not run locally |
| `file_fallback_fails_closed_on_platforms_without_owner_only_acl_handling` | Re-gated so it remains active on Windows without `windows-file-fallback`; passed on Linux; compile-checked for Windows default/feature |
| Existing Linux/macOS fallback/tamper/permissions/symlink/FIFO/redaction tests | Passed on Linux |
| `os_keychain_real_integration_round_trip` (ignored native test) | Explicitly run on Linux with GNOME Keyring/D-Bus — **1 passed** |
| Shared contract/selector tests | Passed on Linux |

**Native-execution honesty:** Windows tests invoking `icacls`, `cmd /C mklink /J` and macOS `chmod +a` were **not executed** because no native Windows 11 or macOS 14+ runtime (and no Wine/QEMU) exists in this environment. Their compilation for the respective targets was verified with cross-target `cargo check`/`cargo clippy` (including `--features windows-file-fallback` for Windows).

---

## 5. Verification evidence

Environment: Linux x86_64 (Ubuntu 26.04.1), Rust 1.95.0 pinned (MSRV) and Rust 1.100.1 via `RUSTUP_TOOLCHAIN=stable` (rustc `20ddd0171`, Clippy `0.1.100`, rustfmt `1.11.0-stable`), cargo-deny 0.22.2, GNOME Keyring reachable via session D-Bus. Installed cross-target std for `x86_64-pc-windows-msvc` and `aarch64-apple-darwin` was used for **compile-only** checks. Logs: `target/wp-r8-verify/pinned-1.95.log`, `target/wp-r8-verify/stable-1.100.log` (gitignored).

| Command | Rust 1.95.0 (pinned) | Rust 1.100.1 (`stable`) |
|---|---|---|
| `cargo fmt --all -- --check` | Passed | Passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed | Passed |
| `cargo test --workspace --locked` | **256 passed, 0 failed, 1 ignored** | **256 passed, 0 failed, 1 ignored** |
| `cargo test --workspace --locked --no-default-features` | **256 passed, 0 failed, 1 ignored** (feature-unification caveat documented: workspace composition/dev-deps still enable `keychain`/`mock`/`test-util`) | **256 passed, 0 failed, 1 ignored** |
| `cargo test -p veyra-platform --no-default-features --locked` | **63 passed, 0 failed, 0 ignored** (keyring-free path) | **63 passed, 0 failed, 0 ignored** |
| `cargo test -p veyra-platform --locked` | **64 passed, 0 failed, 1 ignored** | **64 passed, 0 failed, 1 ignored** |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | Passed | Passed |
| `cargo deny check` (0.22.2) | Passed: `advisories ok, bans ok, licenses ok, sources ok` | Passed: `advisories ok, bans ok, licenses ok, sources ok` |
| `git diff --check` | Exit 0 | — |

Cross-target compile/clippy (Linux host; **not native runtime evidence**):

- `cargo clippy -p veyra-platform --target x86_64-pc-windows-msvc --all-targets --locked -- -D warnings` — passed (default build, fallback fail-closed).
- `cargo clippy -p veyra-platform --target x86_64-pc-windows-msvc --features windows-file-fallback --all-targets --locked -- -D warnings` — passed (feature-gated Windows implementation and tests compile).
- `cargo clippy -p veyra-platform --target aarch64-apple-darwin --all-targets --locked -- -D warnings` — passed (macOS ACL check compiles).
- Cross-target checks were run on the pinned 1.95.0 toolchain; `RUSTUP_TOOLCHAIN=stable` lacks the local `aarch64-apple-darwin`/`x86_64-pc-windows-msvc` std targets (stable macOS retry failed with `target may not be installed`/E0463). Compile-only evidence is **not** runtime verification.
- Real Linux Secret Service: `cargo test -p veyra-platform --test secret_store os_keychain_real_integration_round_trip --locked -- --ignored --exact` — **1 passed** on both toolchains.

Non-fatal `cargo deny check` warnings unchanged from WP-R6A/WP-R7: unmatched inactive `sqlcipher-src@421.0.0` exception, five unmatched license allowances, duplicate `windows-link`/`windows-sys`.

**Verification freshness:** logs `target/wp-r8-verify/pinned-1.95.log`, `stable-1.100.log`, `cross-target.log` and `graphify.log` were refreshed after both the A2 and A3 review fixes (path/component length bounds, ACE SID length validation, superscript reserved device names, 185-unit root bound with derived-path assertions, existing-parent documentation, and removal of redundant post-publication validation); all commands above passed on the final working tree.

**Reliability note:** one earlier concurrent workspace `--no-default-features` run showed a single platform lib test failure that did not reproduce in three standalone platform test runs or two subsequent full workspace runs (including the final pinned/stable runs above). It is recorded as an unconfirmed flake, not a known failure; no test was suppressed or ignored.

Graphify refresh: `graphify update .` succeeded after the final structural/review code changes — 3989 nodes, 9492 edges, 234 communities; `graphify-out/graph.json`, `graph.html` and `GRAPH_REPORT.md` updated (gitignored). Non-fatal tooling warnings remain: missing `tree_sitter_sql` extractor (one SQL file contributes nothing), 25 unclassified files skipped, and the community set changed since labeling (no LLM `graphify label` was run).

---

## 6. Documentation and vault synchronization

Updated authoritative documents and cross-references:

- `docs/OPEN_DECISIONS.md` (D-15 status/implementation note; WP-R8 findings section)
- `docs/PHASE_1_BACKLOG.md` (M1-06 status; WP-R8 evidence; conditions retained)
- `docs/PHASE_0_READINESS.md` (security boundaries, D-15 row, milestone table M1/M6/M7, implementation snapshot)
- `docs/status/CURRENT_STATUS.md` (WP-R8 section, verification, native evidence gap, decision states, report link)
- `docs/agent-context.md` and `AGENTS.md` (resume snapshot/status/verification/CI/gates)
- `docs/Home.md` (navigation entry and report link)
- `docs/ARCHITECTURE.md`, `docs/SYSTEM_COMPONENTS.md`, `docs/INTERFACE_CONTRACTS.md`, `docs/STORAGE_DESIGN.md`, `docs/THREAT_MODEL.md`, `docs/RISK_REGISTER.md`, `docs/ASSUMPTIONS.md`, `docs/SECURITY_RESEARCH.md`
- `docs/RUST_WORKSPACE_DESIGN.md` (feature table, dependency list, verification note, WP-R7/WP-R8 CI proposal in §12 — documentation only)
- `docs/reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md` (WP-R8 update pointer)
- `THIRD_PARTY_NOTICES.md`, `NOTICE`, `licenses/README.md`, `licenses/windows-sys/*`

Governance states were not changed by documentation edits: D-05/D-06/D-21 OPEN; D-07 conditionally approved not closed; D-15/D-22 unchanged; ADR-0009/0010/0011 Proposed; schema v1 unfrozen; M1/M2 not complete; no Wave 1B/M3 or M4–M7 authorization.

---

## 7. Files changed (WP-R8)

Tracked modified/new files (excluding pre-existing owner-local `.obsidian/` changes and owner untracked files):

| File | Change |
|---|---|
| `crates/veyra-platform/src/secret_store/file_fallback/windows.rs` | New feature-gated Windows ACL/DACL/reparse/path/safe-file implementation and 7 native-only tests |
| `crates/veyra-platform/src/secret_store/file_fallback/windows_path.rs` | New pure cross-platform UTF-16 path validation and 4 Linux-runnable tests |
| `crates/veyra-platform/src/secret_store/file_fallback.rs` | macOS `acl_get_fd_np` extended-ACL check; cfg expansions; module docs; atomic write checks |
| `crates/veyra-platform/src/secret_store.rs` | `SecretPassphrase::as_bytes` cfg expanded for Windows feature |
| `crates/veyra-platform/src/lib.rs` | Crate docs updated for feature-gated Windows fallback, macOS ACL check and audited unsafe modules |
| `crates/veyra-platform/tests/secret_store.rs` | Fail-closed re-gating; macOS extended-ACL negative test |
| `crates/veyra-platform/Cargo.toml` | `windows-file-fallback` feature; optional Windows-target deps |
| `Cargo.toml`, `Cargo.lock` | Workspace `windows-sys = "=0.61.2"` pin; one direct edge added to lockfile |
| `licenses/windows-sys/*`, `licenses/README.md`, `THIRD_PARTY_NOTICES.md`, `NOTICE` | Verbatim `windows-sys` license texts, checksums and notices |
| `docs/*` (see §6) | Authoritative docs, Obsidian links, status/backlog/readiness/agent context |
| `docs/reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md` | This report |

No file outside `Project_Veyra` was modified; no `.github/workflows/*` change; no schema/migration change; no dependency version bump beyond the direct `windows-sys` edge already present in the lock graph.

---

## 8. Independent review record

**Pre-implementation security review (A1, security-reviewer, session `ses_d432f1a05ffeiN013dwZA0FPr5`): COMPLETED.**

- Directionally sound; no exploitable vulnerability in the existing implementation; required changes F1–F11 identified:
  - F1 restrict to local fixed NTFS volume (`GetDriveTypeW == DRIVE_FIXED`, NTFS);
  - F2 require existing parent (no null-SD ancestor creation);
  - F3 re-verify retained root handle per operation;
  - F4 validate security descriptor/DACL/ACE bounds and owner (`IsValidSecurityDescriptor`, `GetSecurityDescriptorOwner`, `IsValidAcl`, `GetAce`, `EqualSid`);
  - F5 derive current-user SID from process token;
  - F6 separate optional Windows-target crypto/FFI deps tied to the feature;
  - F7 CI proposal for Windows feature compile/test (documentation only);
  - F8 pure UTF-16 path validator shared/testable on Linux;
  - F9 reject inherited/foreign/deny ACEs (single owner allow ACE);
  - F10 handle-based rename/delete (`FileRenameInfo`, `FILE_DISPOSITION_INFO`) and no-clobber metadata publication;
  - F11 preserve verbatim `windows-sys` license texts/notices.
- Findings H1–H3 were hypotheses evaluated during design (xattr unreliability, root-handle races, native evidence gap) and addressed or documented as residual limits.

**Post-implementation security review (A2) and code review (A3) — restarted 2026-12-29:**

- Earlier post-implementation launches failed with provider account-balance errors and produced no report.
- Restarted sessions:
  - security-reviewer: `ses_d4017e8bbffeVCInIbAYaYjT0d`
  - code-reviewer: `ses_d4017e857ffeggaYNGjx3l1rE4`
- **Security review (A2) result — PASS WITH REQUIRED FIXES:** no exploitable vulnerability confirmed; D-15 crypto/format/AAD invariants preserved, Windows fallback non-default/fail-closed, macOS ACL check fail-closed.
  - **F1 (required, fixed; root bound refined by A3):** pure path validator lacked upper length bounds; added root length bound and component limit 255 UTF-16 units with Linux-runnable boundary/overlong tests (`enforces_path_and_component_length_bounds`); A3 reduced the root bound from 259 to 185 so derived store file names stay within `MAX_PATH`.
  - **F2 (advisory, fixed):** hardened ACE SID validation before `EqualSid` with `GetLengthSid` length/bounds checks.
  - **F3 (advisory, accepted residual):** ancestor DACLs not audited and path-based TOCTOU by same-user attacker remain documented residual risks (owner-controlled ancestors assumed; native evidence still required).
  - **F4 (nit, fixed):** corrected module doc comment to describe handle-based `SetFileInformationByHandle(FileRenameInfo)` instead of `MoveFileExW`.

**Post-implementation code review (A3, `code-reviewer`, session `ses_d4017e857ffeggaYNGjx3l1rE4`): PASS WITH FIXES (Low severity only; no blocking defect in Linux-reviewable code).** Findings and resolution:

- **A3-1 (Low, fixed):** reserved device-name validation missed Windows superscript digit forms `COM¹`/`COM²`/`COM³` and `LPT¹`/`LPT²`/`LPT³`; extended matching and added Linux unit cases (`COM¹`, `com¹.txt`, `lpt³.log`, etc.).
- **A3-2 (Low, fixed):** the 259-unit root bound allowed the longest derived key path (`key-<64 hex>.vkey`, 73 units) plus separator to exceed Win32 `MAX_PATH` (259 units excluding NUL); reduced `MAX_ROOT_PATH_UNITS` to 185 and added derived-path boundary assertions (key path total 259, temp path total 223, old 259-unit root rejected).
- **A3-3 (Low/doc, fixed):** documented in `windows.rs` rustdoc/module docs and `file_fallback.rs` module docs that Windows `create` requires an existing parent directory and does not create missing ancestors.
- **A3-4 (Low, fixed):** `write_atomic`/`write_new_atomic` re-validated the file after handle-based publication, which could return an error after the new content was already live; removed the redundant post-publication validation while keeping pre-publication temp-handle validation and handle-based publication.

**Review limitations:** the A2 and A3 post-implementation reviews are read-only source reviews; they cannot substitute for native Windows 11/macOS 14+ runtime testing.

---

## 9. Conditions, residual risks and next actions

### Open conditions (M1-06 remains complete with conditions)

1. **Native Windows 11 runtime evidence required before enabling Windows fallback by default:**
   - Run the feature-gated Windows tests natively (`cargo test -p veyra-platform --features windows-file-fallback --locked`), including `icacls` ACL rejection, inherited-DACL rejection, junction/reparse rejection, roundtrip/reopen/delete/no-plaintext and oversize-cleanup tests.
   - Verify owner-only protected SD/DACL behavior on real Windows 11 NTFS, including any domain/group policy or inherited-ACL edge cases, and Windows Credential Manager primary path (non-roaming local persistence).
   - Only after evidence and owner/architect review may `windows-file-fallback` become default or be enabled in a release; default stays fail-closed until then.
2. **Native macOS 14+ runtime evidence remains required:** run `macos_extended_acl_is_rejected_on_root_and_key_files` and the macOS fallback/Keychain lifecycle tests natively (Apple Silicon primary), including Keychain login/unlock and ACL behavior; CI `macos-15` is not M7 native evidence.
3. **M6-02 unlock/passphrase UX and strength guidance** remains pending (out of WP-R8 scope); **D-22** reset/recovery implementation remains M6/M7.
4. **CI proposal only:** add Windows feature compile/test steps (and previously proposed platform/inference no-default steps) only in an owner-authorized CI change; `.github/workflows/ci.yml` untouched by WP-R8.
5. **Owner actions:** commit/push WP-R8 changes and verify remote CI on the resulting HEAD; review/decide D-06/D-21 and WP-R3C conditions; resolve schema reconciliation/migration `0002` and `host_identity.key_storage` before schema freeze; close M1-06 native evidence and M6-02 UX conditions; no production pairing/TLS/auth code, SQLCipher, schema freeze or real user data before gates.

### Residual risks (documented, not regressions)

- Windows: same-user malware running concurrently, administrators taking ownership, ancestor DACLs not audited, path-vs-handle TOCTOU by same-user attacker, rollback of valid ciphertext, and KDF/cached-memory limitations. Default-off feature and owner-only DACL verification reduce but do not eliminate these; native verification is still required.
- macOS: extended ACL check covers root and store files, not ancestor directories; caller must supply an owner-controlled ancestor path (same as Unix implementation); `VYRKEY01` rollback not cryptographically prevented; Linux Secret Service session/keyring-bound.
- Windows/macOS native tests not executed; compile-only evidence must not be described as runtime verification.
- Cross-target clean/completeness: `cargo check`/`clippy` ran with installed std targets on Linux; linker/runtime behavior on Windows/macOS is unverified.

### Verification after review-driven edits

- After the A2 security and A3 code review fixes (final working tree): Rust 1.95.0 pinned and Rust 1.100.1 stable — `cargo fmt --all -- --check`, workspace `clippy -D warnings`, workspace default/no-default tests (**256 passed/0 failed/1 ignored** each), platform default (**64 passed/1 ignored**), platform no-default (**63 passed/0 ignored**), docs, `cargo deny check`, real Linux Secret Service test (**1 passed**), cross-target Windows default/Windows feature/macOS clippy (pinned), and `git diff --check` all passed. Logs under `target/wp-r8-verify/` (gitignored).

---

## 10. Honest conclusion

WP-R8 closes the implementable M1-06 platform-hardening gaps: macOS rejects extended ACLs fail-closed, and Windows has a feature-gated, local-fixed-NTFS, owner-only protected-DACL, reparse-point-hardened, handle-based file fallback implementation that compiles cleanly but remains **disabled by default** because native Windows 11 runtime evidence does not exist yet. Linux verification is green on both toolchains and the real Linux Secret Service round-trip passed. WP-R8 is therefore **COMPLETE WITH CONDITIONS**; M1-06 remains complete with conditions and is **NOT fully closed**, M1 and M2 remain **NOT complete**, and no gated milestone or decision state was changed.

---

## 11. Subsequent-verification addendum (2026-12-30, WP-R8E)

*This addendum records later evidence without altering the WP-R8 snapshot above.*

- **WP-R8B dependency advisory remediation (2026-12-30, `5135c28639f6c7d47234f7f367ba7c8288575361`, `Cargo.lock` only):** updated `zbus 6.9.0` → `zbus 6.10.0`, `zbus_macros 6.10.0`, `zbus_utils 6.2.1`; added `zocket 0.3.0`/`zruntime 0.3.1` while compatible older versions remain; removed `RUSTSEC-2026-0740` from the active graph; `cargo deny check` passes (`advisories ok, bans ok, licenses ok, sources ok`; non-fatal warnings include duplicate `windows-link`/`windows-sys`/`zocket`/`zruntime`); Linux Rust 1.95.0/1.100.1 validation and real Linux Secret Service round-trip passed.
- **WP-R8C macOS ACL diagnostic (2026-12-30, diagnostic branch `diagnostic/macos-root-directory-acl`, commit `c5afc802e1820a9f71439c444ec335998f7e12ee`, test-only, unmerged):** `chmod +a`/`ls -lde` confirmed the root ACL was attached and `acl_get_file()` retrieved it; protected root `open()` returned `EACCES` before a descriptor existed (old code classified this as generic I/O), while the protected key-file ACL path worked.
- **WP-R8D macOS ACL error-classification fix — COMPLETE AND NATIVE MACOS 15 CI VERIFIED (2026-12-30):** commit `a3cea3accde27ffc9ab3eeab773feda2f6f2d391` maps `Errno::ACCESS` in `open_existing_root()` to `PlatformError::Invalid(UNSAFE_PERMISSIONS_REASON)` while preserving fail-closed descriptor ACL validation, `O_NOFOLLOW`, owner/mode checks and existing error mappings; merged via PR #1 as `26503a893b5c065f82b831ff2c425f0dd8949221`. Branch CI run #10 (`52695300023`, `workflow_dispatch`, branch `fix/macos-root-acl-error-classification`, commit `a3cea3a`) succeeded (six required jobs + Optional SQLCipher manual job passed; Dependency review skipped). Post-merge CI run #12 (`52723911801`, push to `main`, commit `26503a8`) succeeded: six required jobs passed; Dependency review and Optional SQLCipher skipped by design and not claimed as passed. macOS 15 log confirms `macos_extended_acl_is_rejected_on_root_and_key_files ... ok`; platform results `6 passed; 0 failed; 1 ignored`; ignored test is `os_keychain_real_integration_round_trip` (requires an unlocked OS keychain).
- **Status after follow-up:** WP-R8 remains **COMPLETE WITH CONDITIONS**; **native macOS 15 ACL test VERIFIED**; **native macOS Keychain integration NOT YET VERIFIED**; **native Windows 11 runtime NOT YET VERIFIED** (`windows-2025` is a Windows Server 2025 proxy, not Windows 11); **Windows file fallback DISABLED BY DEFAULT**; **M6-02 unlock/passphrase UX OUTSTANDING**; M1-06 remains **COMPLETE WITH CONDITIONS**, NOT fully closed; **M1 and M2 remain NOT complete**; no decision/ADR/schema/authorization change; macOS 15 CI is not M7 native evidence. Full reconciliation: [WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md](WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md).
