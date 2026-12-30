# WP-R8E — Platform Secret-Storage Status Reconciliation Report

- **Work package:** WP-R8E — Platform secret-storage status reconciliation (documentation-only)
- **Date:** 2026-12-30
- **Status / verdict:** **WP-R8E COMPLETE — DOCUMENTATION-ONLY RECONCILIATION.** The
  authoritative status, backlog, roadmap and historical platform secret-storage reports now
  reflect verified WP-R8B, WP-R8C, WP-R8D and GitHub Actions evidence.
  **WP-R8 remains COMPLETE WITH CONDITIONS; WP-R8B COMPLETE; WP-R8C COMPLETE; WP-R8D COMPLETE
  AND NATIVE MACOS 15 CI VERIFIED; WP-R8E documentation-only reconciliation COMPLETE.**
  **M1-06 remains COMPLETE WITH CONDITIONS, NOT fully closed; M1 and M2 remain NOT complete.**
  No production code, test, dependency, lockfile, CI workflow, license, ADR, decision, schema
  or milestone authorization was changed.
- **Branch:** `docs/wp-r8e-platform-status-reconciliation`
- **Starting HEAD / base:** `26503a893b5c065f82b831ff2c425f0dd8949221` (merge of PR #1,
  equal to `main` and `origin/main`)
- **Related:** [status/CURRENT_STATUS.md](../status/CURRENT_STATUS.md),
  [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [ROADMAP.md](../ROADMAP.md),
  [WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md),
  [PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md),
  [WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md](WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md),
  [WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md](WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md),
  [SECURITY_DECISIONS_APPROVAL_RECORD.md](SECURITY_DECISIONS_APPROVAL_RECORD.md)

---

## 1. Summary

WP-R8E reconciles documentation with follow-up work performed after WP-R8:

1. **WP-R8B** updated the dependency lockfile to replace the vulnerable `zbus 6.9.0` graph
   with `zbus 6.10.0`, removing `RUSTSEC-2026-0740` from the active graph.
2. **WP-R8C** produced a test-only, unmerged diagnostic branch confirming the native macOS
   root-directory ACL failure mode (`open()` returning `EACCES` before a descriptor existed).
3. **WP-R8D** implemented the one-line error-classification correction, was merged by PR #1,
   and is verified by native macOS 15 CI.
4. **WP-R8E** (this package) updated the six authoritative documents and added this report,
   preserving historical report snapshots through dated addenda.

The following distinctions are preserved throughout:

| Area | Current status |
|---|---|
| WP-R8 | **COMPLETE WITH CONDITIONS** |
| WP-R8B dependency advisory remediation | **COMPLETE** (`zbus 6.10.0`; `RUSTSEC-2026-0740` removed) |
| WP-R8C native macOS ACL diagnostic | **COMPLETE** (test-only branch `diagnostic/macos-root-directory-acl`, unmerged) |
| WP-R8D macOS ACL error-classification fix | **COMPLETE AND NATIVE MACOS 15 CI VERIFIED** |
| WP-R8E | **COMPLETE — DOCUMENTATION-ONLY RECONCILIATION** |
| M1-06 | **COMPLETE WITH CONDITIONS**, not fully closed |
| M1 / M2 | **NOT complete** |
| Native macOS 15 ACL test | **VERIFIED** in CI |
| Native macOS Keychain integration | **NOT YET VERIFIED** (real round-trip test ignored in CI) |
| Native Windows 11 runtime | **NOT YET VERIFIED** (`windows-2025` is a Windows Server 2025 proxy, not Windows 11) |
| Windows file fallback | **DISABLED BY DEFAULT** (fail-closed) |
| M6-02 unlock/passphrase UX | **OUTSTANDING** |
| WP-R9A security assessment program | **Documentation-only planning**; no formal assessment performed |
| HexStrike MCP | **NOT APPROVED** (unevaluated candidate only) |
| Phase 1 completion | **Not authorized** |
| Wave 1B/M3 and M4–M7 | **Gated / not authorized** |

---

## 2. Scope and non-goals

**In scope (documentation only):**

- Reconcile [status/CURRENT_STATUS.md](../status/CURRENT_STATUS.md),
  [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md) and [ROADMAP.md](../ROADMAP.md) with
  WP-R8B/C/D and remote CI evidence.
- Append dated subsequent-verification addenda to:
  - [WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md)
  - [PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md)
  - [WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md](WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md)
- Add this WP-R8E report.
- Validate relative Markdown links, heading references, cross-document agreement and
  governance assertions; inspect the full diff.

**Non-goals / explicit prohibitions:**

- No production code, test, dependency, Cargo manifest, lockfile, CI workflow, license or
  ADR file changes.
- No decision, approval, gate, schema or milestone authorization changes.
- No rewriting of historical report findings; addenda are dated and preserve original
  snapshots.
- No staging of `.obsidian/`, `.commandcode/`, `docs/reviews/GIT_COMMIT_PUSH_REPORT.md` or
  other owner-local files.
- No push, force operation, history rewrite, `git reset`, `git clean`, `git stash`,
  `git add .` or `git add -A`.

---

## 3. Verified history and evidence

### 3.1 Commit and branch history

| Item | Evidence |
|---|---|
| WP-R8 implementation | `4f1d8db1e40f3f3e376d8eb7ca7a7668f8114041` (`fix(platform): harden native secret storage`) |
| WP-R8 documentation | `ba5c4f14ea6df2efd7558bf7a3852be62b4b6f8f` (`docs(security): add assessment program and reconcile platform status`) |
| WP-R8B dependency remediation | `5135c28639f6c7d47234f7f367ba7c8288575361` (`fix(deps): update zbus to patched release`) — `Cargo.lock` only |
| WP-R8C diagnostic | `c5afc802e1820a9f71439c444ec335998f7e12ee` (`test(platform): diagnose macOS directory ACL detection`) on `diagnostic/macos-root-directory-acl`; test-only, remains intact and unmerged into `main` |
| WP-R8D implementation | `a3cea3accde27ffc9ab3eeab773feda2f6f2d391` (`fix(platform): classify ACL-denied root access as invalid`) — one-line change in `crates/veyra-platform/src/secret_store/file_fallback.rs` |
| PR #1 merge | `26503a893b5c065f82b831ff2c425f0dd8949221` (`Merge pull request #1 from Will22102s/fix/macos-root-acl-error-classification`) — current `main` and `origin/main` |
| WP-R8E base | `26503a893b5c065f82b831ff2c425f0dd8949221`, branch `docs/wp-r8e-platform-status-reconciliation` |
| WP-R8E commit | Documentation-only commit created on `docs/wp-r8e-platform-status-reconciliation`; hash recorded in chat/`git log` (not embedded here to avoid a self-referential rewrite) |

The merged `main` differs from `5135c28` only by the WP-R8D one-line `open_existing_root()`
`EACCES` classification change; no test or other production code changed in that merge.

### 3.2 WP-R8B dependency advisory remediation

- Scope: `Cargo.lock` only (32 insertions, 10 deletions).
- Result: `zbus 6.9.0` → `zbus 6.10.0`; `zbus_macros 6.10.0`; `zbus_utils 6.2.1`; added
  `zocket 0.3.0` and `zruntime 0.3.1` while compatible older versions remain. Lockfile
  package count is 160.
- `RUSTSEC-2026-0740` is removed from the active dependency graph.
- `cargo deny check` passes (`advisories ok, bans ok, licenses ok, sources ok`); non-fatal
  warnings include the inactive `sqlcipher-src@421.0.0` exception, five unmatched license
  allowances, and duplicate `windows-link`/`windows-sys`/`zocket`/`zruntime`.
- Linux Rust 1.95.0 and Rust 1.100.1 validation passed, including the real Linux Secret
  Service round-trip.
- This supersedes the historical `zbus 6.9.0` baseline recorded by WP-R6A; the WP-R6A
  `zbus-secret-service-keyring-store 2.0.0` / `secret-service 6.0.0` upgrade remains current.

### 3.3 WP-R8C native macOS ACL diagnostic

- Branch `diagnostic/macos-root-directory-acl`, commit
  `c5afc802e1820a9f71439c444ec335998f7e12ee`; test-only changes; not merged into `main`.
- Verified diagnostic findings:
  - `chmod +a` and `ls -lde` confirmed the root ACL was attached.
  - `acl_get_file()` retrieved the root ACL.
  - Protected root `open()` failed with `EACCES` before a descriptor existed; the old code
    classified this as generic I/O rather than invalid permissions.
  - The protected key-file ACL path worked as expected.
- Diagnostic changes were not production changes and do not alter M1-06 conditions by
  themselves.

### 3.4 WP-R8D macOS ACL error-classification fix

- Commit `a3cea3accde27ffc9ab3eeab773feda2f6f2d391` changes only
  `crates/veyra-platform/src/secret_store/file_fallback.rs`.
- `open_existing_root()` maps `Errno::ACCESS` to
  `PlatformError::Invalid(UNSAFE_PERMISSIONS_REASON)` while preserving fail-closed
  descriptor ACL validation, `O_NOFOLLOW`, owner/mode checks and existing error mappings.
- The original `macos_extended_acl_is_rejected_on_root_and_key_files` test remains unchanged.

### 3.5 CI evidence

Both runs were verified through the GitHub Actions API and job logs.

**Branch CI run #10 — `52695300023`:**

- URL: <https://github.com/Will22102s/Veyra-the-local-AI-assistant/actions/runs/52695300023>
- Event/branch/SHA: `workflow_dispatch`, `fix/macos-root-acl-error-classification`,
  `a3cea3accde27ffc9ab3eeab773feda2f6f2d391`
- Conclusion: **success**
- Required quality jobs passed: Ubuntu 24.04 Rust 1.95.0, Ubuntu 24.04 Rust 1.100.1,
  Ubuntu 22.04 Rust 1.100.1, `windows-2025` Rust 1.100.1, `macos-15` Rust 1.100.1, and
  Supply chain (`cargo-deny`).
- Optional SQLCipher manual job passed; Dependency review was skipped.

**Post-merge CI run #12 — `52723911801`:**

- URL: <https://github.com/Will22102s/Veyra-the-local-AI-assistant/actions/runs/52723911801>
- Event/branch/SHA: `push`, `main`,
  `26503a893b5c065f82b831ff2c425f0dd8949221`
- Conclusion: **success**
- Required quality jobs passed: Ubuntu 24.04 Rust 1.95.0, Ubuntu 24.04 Rust 1.100.1,
  Ubuntu 22.04 Rust 1.100.1, `windows-2025` Rust 1.100.1, `macos-15` Rust 1.100.1, and
  Supply chain (`cargo-deny`).
- **Dependency review and Optional SQLCipher were skipped by design and are not claimed as
  passed.**
- `.github/workflows/ci.yml` triggers on `push` to `main`, `pull_request` and
  `workflow_dispatch`; no CI workflow changes were made by WP-R8B/C/D/E.

---

## 4. Native macOS 15 test evidence and limitations

- The post-merge `macos-15` platform job log records:

  ```text
  test macos_extended_acl_is_rejected_on_root_and_key_files ... ok
  ```

- The macOS platform test binary reported: **`6 passed; 0 failed; 1 ignored`**.
- The ignored test is `os_keychain_real_integration_round_trip`; it is ignored because it
  requires an unlocked OS keychain. Therefore:
  - **Native macOS 15 ACL rejection test: VERIFIED.**
  - **Native macOS Keychain credential/integration round-trip: NOT YET VERIFIED.**
- The macOS 15 ACL result does not verify Keychain login/unlock/lifecycle behavior and does
  not complete every macOS 14+ runtime requirement; it is **not M7 native evidence** for
  the broader platform matrix.
- The `windows-2025` job is a Windows Server 2025 proxy. It is **not native Windows 11
  verification**; Windows Credential Manager and Windows fallback native runtime evidence
  remain outstanding.
- Dependency review and Optional SQLCipher were skipped in post-merge run #12 by design;
  no pass is claimed for either.

---

## 5. Updated M1-06 conditions and remaining work

M1-06 remains **COMPLETE WITH CONDITIONS**, not fully closed. Remaining conditions/items:

1. **Native macOS Keychain integration:** real credential round-trip and login/unlock
   lifecycle remain unverified in standard CI (the relevant test is ignored in CI).
2. **Native Windows 11 runtime evidence:** run the Windows Credential Manager primary path
   and feature-gated `windows-file-fallback` tests natively on Windows 11; verify owner-only
   protected DACL, inherited-DACL/junction/reparse rejection, round-trip/reopen/delete/no-
   plaintext and cleanup behavior. `windows-2025` proxy evidence is not a substitute.
3. **Windows file fallback remains disabled by default** (fail-closed) pending native
   Windows 11 evidence and owner/architect review; it must not become default or be enabled
   in a release yet.
4. **M6-02 unlock/passphrase UX and strength guidance** remains outstanding.
5. **D-22** reset/recovery/re-pair implementation remains M6/M7.
6. **Schema reconciliation / `host_identity.key_storage` label** remains to be resolved
   before schema freeze; schema v1 remains unfrozen and the live database remains plaintext
   at rest (no `StorageCipher`/SQLCipher; no real user data until D-07 conditions close).
7. **Owner/CI actions:** push the local WP-R8E commit and verify remote CI on the resulting
   HEAD; WP-R7/WP-R8 CI feature/test-step proposals remain documentation-only until an
   owner-authorized workflow change.

---

## 6. Decisions, gates and authorization boundaries (unchanged)

| Item | State after WP-R8E |
|---|---|
| D-01, D-02, D-03, D-23 approvals | Unchanged (recorded 2026-12-24) |
| D-15, D-22 approvals | Unchanged (recorded 2026-12-25); D-22 implementation pending M6/M7; M6-02 UX outstanding |
| D-05 | OPEN |
| D-06, D-21 | OPEN |
| D-07 | Conditionally approved 2026-12-25, **NOT closed**; mandatory conditions outstanding; ADR-0011 remains Proposed; schema v1 unfrozen; no SQLCipher activation |
| ADR-0009, ADR-0010, ADR-0011 | Proposed |
| Production PAKE/TLS/pairing | Not approved/not implemented; WP-R3C **NO-GO for M6 production pairing** on current evidence; CONDITIONAL GO only for RFC 9382 P-256 research direction |
| M1-06 | COMPLETE WITH CONDITIONS |
| M1 / M2 | NOT complete |
| Wave 1B/M3 | Not authorized |
| M4–M7 | Gated / not authorized |
| Phase 1 completion | Not authorized |
| WP-R9A | Documentation-only planning; no formal security assessment performed; proposed release gates await owner approval |
| HexStrike MCP | NOT APPROVED; not installed/configured/integrated/launched/executed |
| Free/Pro boundary | Unchanged |

---

## 7. Documents updated by WP-R8E

Modified:

- `docs/status/CURRENT_STATUS.md`
- `docs/PHASE_1_BACKLOG.md`
- `docs/ROADMAP.md`
- `docs/reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md` (dated addendum)
- `docs/reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md` (dated addendum)
- `docs/reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md` (dated addendum)

Created:

- `docs/reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md` (this report)

No other tracked paths were intentionally modified. Owner-local files (`.obsidian/`
modifications, `.commandcode/`, `docs/reviews/GIT_COMMIT_PUSH_REPORT.md`) were preserved
and not staged.

---

## 8. Verification performed

Documentation-only verification was executed on 2026-12-30 (no runtime, Rust, Cargo or CI
execution claimed by WP-R8E).

- **Validator:** `python3 /tmp/opencode/wp_r8e_validate.py` (script outside the repository)
  — **PASS** (exit 0). It checked all seven WP-R8E documentation paths:
  - relative Markdown links: **207 checked**, 0 broken; anchor links: **0** (none in the
    checked set);
  - required governance assertions, status distinctions and exact evidence identifiers;
  - stale current-state claims in `CURRENT_STATUS.md`, `PHASE_1_BACKLOG.md` and
    `ROADMAP.md`;
  - historical report addenda markers and links to this report.
- **`git diff --check`:** exit 0 (no whitespace errors).
- **Historical snapshot preservation:** `git diff --numstat` for the three historical reports
  showed additions only (36/0, 20/0, 11/0 lines); no original historical text was removed.
- **Full diff inspection:** reviewed all WP-R8E documentation edits and the new report; only
  the seven documentation paths in §7 are included. No source, test, Cargo manifest,
  lockfile, CI workflow, license or ADR file is in the diff.
- **Staged-path verification:** only the six modified documentation files and this new report
  were staged explicitly with `git add <path>` (no `git add .`/`git add -A`); owner-local
  `.obsidian/` modifications, `.commandcode/` and `docs/reviews/GIT_COMMIT_PUSH_REPORT.md`
  were excluded. `git diff --cached --name-only` listed exactly those seven paths.
- **No push:** the WP-R8E commit remains local on `docs/wp-r8e-platform-status-reconciliation`;
  the owner handles pushing and remote CI verification.

---

## 9. Honest conclusion

WP-R8B removed the remaining `zbus` advisory from the active graph, WP-R8C diagnosed the
macOS root ACL failure mode, and WP-R8D fixed the error classification and is verified by
native macOS 15 CI. WP-R8E reconciles the authoritative documents with that evidence while
preserving historical snapshots and all governance boundaries.

**WP-R8E is documentation-only and complete after validation.** M1-06 remains **COMPLETE
WITH CONDITIONS**; native macOS Keychain integration and native Windows 11 runtime evidence
remain unverified/outstanding, Windows file fallback remains disabled by default, and
M6-02 unlock/passphrase UX remains outstanding. **M1 and M2 remain NOT complete**, and no
decision, gate, schema, ADR or milestone authorization was changed.
