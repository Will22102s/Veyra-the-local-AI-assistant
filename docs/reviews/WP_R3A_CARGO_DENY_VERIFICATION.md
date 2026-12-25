# Veyra — WP-R3A Cargo-deny Verification

- **Status:** Complete — **VERIFIED WITH CONDITIONS**
- **Date:** 2026-12-25
- **Scope:** Restore local cargo-deny verification, validate the current dependency policy and the narrowly scoped SQLCipher exception, and assess the existing GitHub Actions supply-chain job. Focused tooling/verification task; no encryption or dependency activation.
- **Related:** [AGENTS.md](../../AGENTS.md), [deny.toml](../../deny.toml), [Cargo.toml](../../Cargo.toml), [Cargo.lock](../../Cargo.lock), [.github/workflows/ci.yml](../../.github/workflows/ci.yml), [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md), [licenses/README.md](../../licenses/README.md), [SECURITY_DECISIONS_APPROVAL_RECORD.md](SECURITY_DECISIONS_APPROVAL_RECORD.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md)

## 1. Tool version

- **CI pinned version:** [.github/workflows/ci.yml](../../.github/workflows/ci.yml) uses `EmbarkStudios/cargo-deny-action@bb119f768ea239e765aeaef5769558d4f21213aa` (`v2.1.5`). I verified the tag resolves to that commit SHA and inspected the action's `Dockerfile`: it sets `deny_version="0.22.2"` and downloads the official `cargo-deny-0.22.2-x86_64-unknown-linux-musl.tar.gz` release asset into its container. The workflow runs `command: check` with `arguments: --workspace`.
- **Previously recorded M0 verification:** [PHASE_1_M0_COMPLETION_REPORT.md](PHASE_1_M0_COMPLETION_REPORT.md) records local cargo-deny **0.22.3** and action-style **0.22.2** both passing against `deny.toml`; AGENTS.md previously recommended installing 0.22.3. The M0 report already notes the local/CI difference (0.22.3 vs 0.22.2).
- **Selected local version:** **cargo-deny 0.22.2**, matching CI. I downloaded the official `cargo-deny-0.22.2-x86_64-unknown-linux-musl` release asset (published 2026-11-27), verified its SHA-256 (`9f831cfb5d03a5093c0810091a7bd3b5e4724a1288cbe5718d8ce8cef2590adf`) against the official `.sha256`, verified `cargo-deny --version` → `cargo-deny 0.22.2`, and installed it at `$HOME/.cargo/bin/cargo-deny` so `cargo deny` works on PATH. No global OpenCode configuration was modified. I inspected cargo-deny 0.22.3's exception deserializer source and confirmed it uses the same schema; 0.22.3 was not re-run locally in this task.
- **Guidance updated:** AGENTS.md verification command now recommends `cargo install cargo-deny --locked --version 0.22.2` (CI-aligned; M0 0.22.3 noted as historical). `deny.toml` header updated to record CI 0.22.2 and M0 0.22.3.

## 2. Local verification results

**Initial failure found and remediated (not suppressed):** running `cargo deny check` with the existing `deny.toml` failed:

```text
error[unexpected-keys]: found 1 unexpected keys, expected: ["allow"]
   ┌─ deny.toml:50:32
   │
50 │     { crate = "sqlcipher-src", version = "=421.0.0", allow = ["blessing", "WTFPL"] },
   │                                ───────
[ERROR] failed to deserialize config from 'deny.toml'
DENY_EXIT=1
```

cargo-deny 0.22.2's `Exception` deserializer accepts a `PackageSpec` plus `allow`; a separate `version` table key is invalid. Version constraints belong inside the `crate` package spec: `name@version` applies an **exact** version requirement. I corrected `deny.toml` to `{ crate = "sqlcipher-src@421.0.0", allow = ["blessing", "WTFPL"] }` and documented the schema constraint. This was a real configuration defect that would also have failed the pinned CI action; Cargo.toml/Cargo.lock were not changed.

**Successful rerun:** after the correction, `cargo deny check` with cargo-deny 0.22.2 exited **0**:

```text
warning[license-exception-not-encountered]: license exception was not encountered
  deny.toml:53:16  sqlcipher-src@421.0.0 unmatched license exception
warning[license-not-encountered]: license was not encountered
  BSD-2-Clause, BSD-3-Clause, CC0-1.0, ISC, Zlib unmatched license allowances
advisories ok, bans ok, licenses ok, sources ok
```

Detailed results from `cargo deny check --show-stats`:

| Check | Result | Details |
|---|---|---|
| `advisories` | **ok** | 0 errors, 0 warnings, 0 notes; `[advisories] ignore = []`; advisory database check completed with no reported advisories. |
| `bans` | **ok** | 0 errors, 0 warnings, 0 notes; no denied crates; wildcard policy `deny` has no violations; `multiple-versions = "warn"` produced no warnings for the current graph. |
| `licenses` | **ok** | 0 errors, 6 warnings, 102 notes. All current licenses are allowlisted. The 6 warnings are informational: the intentionally unmatched `sqlcipher-src@421.0.0` exception (SQLCipher is not yet a dependency) and 5 currently unmatched global allowances (`BSD-2-Clause`, `BSD-3-Clause`, `CC0-1.0`, `ISC`, `Zlib`). No license rejections. |
| `sources` | **ok** | 0 errors, 0 warnings, 0 notes; `Cargo.lock` external sources are crates.io registry only (`registry+https://github.com/rust-lang/crates.io-index`); no unknown registry or git sources. |

**CI-equivalent local invocation:** `cargo-deny --log-level warn --manifest-path ./Cargo.toml --workspace check` (the command shape produced by the pinned action's entrypoint/inputs) exited **0** with the same `advisories ok, bans ok, licenses ok, sources ok` summary. It used the updated root `deny.toml`; `--workspace` was passed without `--all-features`, preserving the SQLCipher opt-in boundary.

**Boundary confirmation:** `Cargo.toml`, `Cargo.lock`, `crates/`, `apps/` and `.github/` were unchanged (`git diff` empty). SQLCipher was not activated; no schema or encryption implementation changes were made. The pre-existing uncommitted governance work in the working tree was preserved.

## 3. SQLCipher exception test results

I created isolated temporary fixtures under the session scratchpad (outside the repository), each with a copy of the corrected `deny.toml` and a minimal Cargo package carrying the declared license expression. Tests ran with cargo-deny 0.22.2 using `cargo deny --offline check licenses`. All fixtures were removed after testing; verification confirmed the fixture directory no longer exists.

| Fixture | Package / version / license expression | Expected | Actual | Evidence |
|---|---|---|---|---|
| `pass-421` | `sqlcipher-src` `421.0.0+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2`; `MIT AND BSD-3-Clause AND blessing AND WTFPL` | Allowed via scoped exception | **exit 0 — `licenses ok`** | No `license-exception-not-encountered` warning; the exception matched the real version including build metadata. Warnings were only unused global allowances for the minimal fixture. |
| `fail-421-0-1` | `sqlcipher-src` `421.0.1`; same license expression | Rejected (not exact 421.0.0) | **exit 4 — `licenses FAILED`** | `blessing` and `WTFPL` reported `rejected: license is not explicitly allowed`; exception reported unmatched. Proves `@421.0.0` is exact, not a caret/range. |
| `fail-422` | `sqlcipher-src` `422.0.0+sqlcipher-4.22.0-sqlite-3.55.0-libtomcrypt-1.18.2`; same license expression | Rejected | **exit 4 — `licenses FAILED`** | `blessing` and `WTFPL` rejected; exception unmatched. Proves the next SQLCipher version is not accidentally covered. |
| `fail-gpl` | `gpl-only` `0.1.0`; `GPL-3.0-only` | Rejected | **exit 4 — `licenses FAILED`** | `GPL-3.0-only` reported `rejected: license is not explicitly allowed`; unrelated forbidden licenses remain rejected. |
| `fail-other-license` | `other-blessing-wtfpl` `0.1.0`; `MIT AND blessing AND WTFPL` | Rejected (exception must not be global) | **exit 4 — `licenses FAILED`** | `blessing` and `WTFPL` rejected on an unrelated crate; exception unmatched. Proves the exception did not become a global allowance. |
| `control-no-exception` | `pass-421` package with a temporary copy of config where `exceptions = []` | Rejected without exception | **exit 4 — `licenses FAILED`** | `blessing` and `WTFPL` rejected; confirms the exception (not another global allowance) is what allows exact 421.0.0. |

Additional `deny.toml` checks: `blessing` and `WTFPL` remain absent from the global `allow` list; the exception is scoped to package name `sqlcipher-src` at exact version `421.0.0`; no other license exception was added.

## 4. CI configuration assessment

- **Workflow unchanged:** `.github/workflows/ci.yml` was not modified; its security controls remain intact (least-privilege permissions, `persist-credentials: false`, pinned action SHA, no `--all-features` in the default matrix).
- **Pinned action verified:** `EmbarkStudios/cargo-deny-action@bb119f768ea239e765aeaef5769558d4f21213aa` matches tag `v2.1.5`, whose Dockerfile runs cargo-deny **0.22.2**. Its entrypoint runs `cargo-deny $*`; with workflow inputs the effective invocation is `--log-level warn --manifest-path ./Cargo.toml --workspace check`, matching my local action-style verification. The action runs from the repository root and auto-discovers `deny.toml`, so the corrected root `deny.toml` will be applied once checked out.
- **Important merge requirement:** the corrected `deny.toml` (and the report/related documentation) is currently uncommitted in the working tree. Remote GitHub CI has **not** run against it. CI runs on push to `main`, pull requests, and `workflow_dispatch`; a commit plus push/PR (or manual dispatch of the pushed commit) is required to obtain remote CI evidence. Without committing the fix, the remote `Supply chain (cargo-deny)` job would use the old invalid `version` syntax and fail. I did not commit, push, or attempt any authentication workarounds.
- **Expected CI behavior after push:** the `Supply chain (cargo-deny)` job should pass with the same informational warnings (`license-exception-not-encountered` while SQLCipher is inactive, plus unused global license allowances). Those warnings are non-fatal; no workflow or config changes to suppress them are recommended.

## 5. Remaining licensing concerns

- **SQLCipher is not in the actual dependency graph:** `Cargo.lock` has no `sqlcipher-src`/OpenSSL entry, so the exception is intentionally unencountered and warns. The fixture tests prove policy behavior, but the real crate resolution/license metadata must be re-verified after SQLCipher activation.
- **Other versions can still enter via optional paths:** S-3 noted `sqlcipher-src 422.0.0` may enter a lockfile via optional wasm paths. It is outside the exact `@421.0.0` exception and fails the fixture test. Activation must confirm the resolved lockfile and default-feature workspace graph contain only `sqlcipher-src 421.0.0+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2`; default-feature CI must remain free of `422.0.0`.
- **Unused allowance warnings:** five globally allowlisted licenses are currently unmatched. This predates the SQLCipher work and is informational; the allowlist should not be altered or warnings suppressed merely to remove them.
- **D-07 remains conditionally approved, NOT closed:** ADR-0011 remains Proposed; schema v1 remains unfrozen; no SQLCipher activation or encryption implementation exists. D-07 conditions remain, including key-check/hardening design, actual dependency activation/lockfile pin, Windows/macOS builds and M7-06 native evidence, and provider notice audit (`sqlcipher-src` supply chain and OpenSSL/CommonCrypto provider choice).
- **Historical documentation:** some earlier reports/status entries still record M0's cargo-deny 0.22.3 or the prior local unavailability of cargo-deny; those are historical snapshots. This report records the restored local 0.22.2 verification; any broader status/approval-record update should be made deliberately with the commit, without marking D-07 closed.

## 6. Required remediation

1. **Applied:** fixed `deny.toml` exception syntax from the invalid `version` key to the 0.22.x package-spec form `crate = "sqlcipher-src@421.0.0"`; updated explanatory comments and AGENTS.md install-version guidance to match CI 0.22.2.
2. **Required for remote CI evidence:** commit and push the corrected `deny.toml` plus this report (and any intended related governance changes) to a branch/PR or run the workflow on the pushed commit, then verify the `Supply chain (cargo-deny)` job succeeds. Do not use authentication workarounds. This is the main condition on the verdict.
3. **Required before SQLCipher activation:** activate the dependency only under D-07 conditions, commit the resolved Cargo.lock pin, confirm only `sqlcipher-src 421.0.0+...` is present (not 422.0.0), re-run `cargo deny check` locally and in CI, and update notices for the exact selected provider/version. Do not silently switch to Option B or mark D-07 closed.
4. **Recommended follow-up:** when committing, update historical status/approval-record statements that still say cargo-deny is unavailable locally or recommend 0.22.3 as the install version, pointing to this report; retain the record that D-07 remains open.

## Conclusion

**VERIFIED WITH CONDITIONS** — cargo-deny 0.22.2 (matching CI) is installed and `cargo deny check` plus the action-style invocation pass locally after correcting the invalid exception syntax; isolated fixtures prove exact `421.0.0` matching, rejection of `421.0.1`/`422.0.0`, rejection of unrelated forbidden licenses, and non-global exception scope. Conditions: remote CI must run after the corrected `deny.toml` is committed/pushed (not attempted here), and SQLCipher is not yet active so the real dependency-graph check and remaining D-07 conditions stay open. D-07 is not closed and SQLCipher is not activated.
