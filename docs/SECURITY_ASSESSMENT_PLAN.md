# Veyra — Security Assessment Plan

- **Status:** **Proposed planning artifact (WP-R9A, 2026-12-30)** — documentation-only;
  **no formal security assessment has been performed**, no assessment tool has been
  installed/configured/integrated/executed by WP-R9A, and the proposed release gates in §8
  require project-owner approval before becoming binding. This plan does not change any ADR,
  owner decision, milestone exit criterion, authorization boundary, or Free/Pro boundary.
- **Date:** 2026-12-30
- **Scope:** Cross-phase, tool-independent security assessment program for Veyra Phases 1–11
  (assessment-planning labels for current and future product surfaces; see §6 preamble for
  the non-authorization rule for Phase 6–11 labels).
- **Related:** [SECURITY_RESEARCH.md](SECURITY_RESEARCH.md),
  [THREAT_MODEL.md](THREAT_MODEL.md), [RISK_REGISTER.md](RISK_REGISTER.md),
  [OPEN_DECISIONS.md](OPEN_DECISIONS.md), [ADR_INDEX.md](ADR_INDEX.md),
  [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md),
  [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md), [ROADMAP.md](ROADMAP.md),
  [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [status/CURRENT_STATUS.md](status/CURRENT_STATUS.md),
  [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md),
  [reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md),
  [reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md](reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md)

> **Status separation:** Completing or updating this document is a **documentation**
> deliverable. It is not evidence that any Veyra capability, phase, release, dependency,
> tool, or environment passed a security assessment. Current verified engineering state is
> recorded in [status/CURRENT_STATUS.md](status/CURRENT_STATUS.md); WP-R8 remains **COMPLETE
> WITH CONDITIONS**, M1-06 remains complete with conditions (native Windows 11/macOS 14+
> runtime evidence outstanding), M1/M2 are **NOT complete**, and no Wave 1B/M3 or M4–M7 work
> is authorized by this plan.

---

## 1. Purpose, scope and principles

### 1.1 Purpose

Define a repeatable, evidence-producing, **tool-independent** security assessment program for
Veyra that:

- verifies that implemented security boundaries behave as specified across every phase;
- supplements — and never replaces — secure design, threat modeling, architecture rules,
  engineering tests, dependency/license governance, and independent review;
- defines when assessment activities occur, who authorizes them, what environment is allowed,
  what evidence is retained, and how findings are tracked to disposition;
- keeps assessment optional with respect to any single tool: the program must work without
  HexStrike or any other named scanner/pentest tool, and every tool remains replaceable;
- defines phased assessment and proposed release gates without silently changing existing
  approved requirements or authorizing future-phase work.

### 1.2 Principles that must be preserved

1. **Local-first and user-controlled data.** Essential functionality must work without a
   Veyra-operated cloud service or user account; there is no silent cloud fallback. The only
   default outbound network access is user-initiated model discovery/download from an
   explicitly configured source.
2. **Deny-by-default permissions and least privilege.** Tools, file paths, network targets,
   clipboard access, microphone, and device capabilities are unavailable until explicitly
   granted, with scoped, per-device, revocable grants.
3. **Explicit device and user authorization.** Pairing, local-admin operations, sensitive
   settings, and destructive actions require explicit authorization; loopback alone is not
   authentication (D-21 remains open).
4. **No unrestricted assistant or tool access.** The model is not a security boundary;
   untrusted model output is data. Tool and permission boundaries, schema validation, and
   sandboxing enforce security, not prompt instructions.
5. **Fail-closed security boundaries.** Missing/ambiguous credentials, keys, ACLs, transport
   verification, or policy decisions fail closed. Secret material stays out of logs, argv,
   exports, backups, and ordinary plaintext storage.
6. **No absolute privacy/security claims.** Report verified facts, estimates, and limitations
   honestly; assessment evidence is scoped to what was actually tested and in which
   environment. Native Windows 11/macOS 14+ evidence cannot be substituted by Linux tests or
   cross-compilation.
7. **Free core boundary.** Essential privacy, security, and core local inference capabilities
   remain in the free open-source core (D-01/D-03 conditions; NFR-PRIV-03 commitment).
   Optional Pro capabilities must not paywall security fixes, weaken core boundaries, or
   introduce mandatory cloud dependencies.
8. **Assessment safety and minimal exposure.** Assessment itself follows least privilege,
   isolation, explicit scope, synthetic data, and cleanup. It never becomes a pretext for
   unauthorized scanning, production testing, or collection of real user data/secrets.
9. **No premature complexity or untrusted extension loading.** No microservices, no plugin
   discovery that loads untrusted code, and no future-phase implementation may be introduced
   to satisfy an assessment requirement.

### 1.3 Scope and non-goals

**In scope:** assessment planning, layered assessment activities, environment and
authorization rules, candidate tool evaluation, vulnerability/finding management, the
cross-phase matrix (Phases 1–11), Phase 1 incremental/comprehensive placement, and proposed
release gates.

**Out of scope for WP-R9A:** running any scanner, penetration test, fuzz campaign, or
benchmark; installing/configuring/launching/integrating HexStrike or any other tool; editing
Rust/Cargo/CI/scripts/tests/workflows; approving a PAKE or TLS provider; closing D-05/D-06/
D-07/D-21 or any other decision; freezing schema v1; authorizing Wave 1B/M3/M4–M7; changing
existing milestone exit criteria or Free/Pro boundaries. Those require separate authorized
work packages and, where applicable, owner decisions.

---

## 2. Assessment layers

All phases use three complementary layers. Layers A and B produce technical evidence;
Layer C provides independent judgment. No single layer, tool, or test type is sufficient
alone, and a tool result is never accepted as a finding solely because a tool reported it.

| Layer | Name | Purpose and triggers | Typical activities | Independence and evidence |
|---|---|---|---|---|
| **A** | Continuous verification | Runs throughout development and CI for every change; mandatory for trust-boundary changes | Unit/contract/integration tests including negative/security cases; architecture guard tests; `fmt`/`clippy`/rustdoc; `cargo-deny` advisories/bans/licenses/sources; lockfile and SBOM checks; dependency review; secret scanning; redaction canary tests; property/fuzz tests for parsers where practical; static analysis; threat-model updates; focused code review | Implementer/CI produced; automated evidence retained in CI logs/repo reports. AI-assisted review may assist but is **not** independent sign-off |
| **B** | Automated assessment | Milestone-level and pre-release, in an authorized isolated staging environment | Staged dynamic/negative testing: protocol abuse, authentication/authorization matrices, permission bypass attempts, path/import containment, malformed/untrusted model or asset parsers, downloader integrity/redirect tests, log/secret exposure checks, configuration exposure review, dependency/config/container scans where applicable, fuzzing, isolated network capture | Run by a maintainer/assessor under §3 rules; each candidate finding is manually reproduced and recorded in the vulnerability register (§5). Tools are optional and replaceable; the layer must be executable manually without any specific tool |
| **C** | Independent review | At every phase exit/release gate and whenever a trust boundary changes; independent of the implementer | Source/design/threat-model review of security boundaries; focused cryptography, authentication/authorization, protocol, parser, permission, or supply-chain review; review of Layer A/B evidence and residual risk; independent retest of fixes where feasible; independent penetration test by a qualified assessor when warranted | Performed by someone who did not implement the change; findings and sign-off recorded in a review report. Source-only review must state its limits and cannot replace required native runtime evidence |

**Layer operating rules:**

- **A is continuous and mandatory.** Phase-specific security tests required by
  [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md) and
  [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md) belong here; security tests are not optional for
  trust-boundary changes.
- **B is risk-based and scoped.** It does not replace A; it probes implemented surfaces in an
  isolated staging build and helps detect integration/configuration failures unit tests miss.
  No B activity may target production, real user data, or third-party systems.
- **C is independent and gate-binding.** Every phase matrix row in §6 identifies the
  independent-review requirement. Independence means not authoring the change under review;
  an independent reviewer may use A/B evidence but must verify critical claims against source
  and runtime evidence where available.
- **Evidence continuity.** Findings from any layer enter the single vulnerability register
  (§5), are retested, and are carried into the relevant phase/release gate. Fixes are
  verified by someone other than the fix author where feasible.

---

## 3. Assessment environment, authorization and rules of engagement

### 3.1 Authorization and target scope

Before any Layer B/C assessment activity:

- Record **explicit written owner authorization** naming the assessment ID, scope, targets,
  time window, authorized activities (read-only vs state-changing/disruptive), and assessor.
- Maintain an **explicit target allowlist**. Only Veyra-owned or explicitly authorized Veyra
  targets (local staging VM/container, designated test device, ephemeral host+CLI instance)
  may be assessed. No third-party hosts, user devices, LAN peers, cloud accounts, or
  production systems without separate explicit authorization.
- **Never assess production** or a real user installation. Use isolated staging builds and
  copies; if a user-like profile is needed, create it fresh in staging.
- **No real user data, developer credentials, signing keys, production secrets, real pairing
  secrets, API tokens, or unrelated project files** may be present in the assessment
  environment. Use dedicated synthetic test accounts and generated test keys/secrets that are
  destroyed after the run.
- State-changing, destructive, disruptive, persistence, privilege-escalation, or
  denial-of-service tests require **specific prior human authorization per test/class** and a
  defined recovery path. Default is read-only/non-destructive.
- Assessment activities must not expand product scope, bypass engineering gates, or install
  tools into the product/project without separate approval.

### 3.2 Environment requirements

| Requirement | Rule |
|---|---|
| Isolation | Disposable VM/container or dedicated test machine, snapshot/restore or clean rebuild between runs; no shared host directories containing real data or credentials |
| Data | Synthetic fixtures only; synthetic models/documents/conversations; dedicated test accounts; no personal or customer data |
| Network | Documented boundary with explicit egress/ingress rules; loopback-only by default for host tests; no LAN exposure unless authorized and scoped; no assessment traffic to the internet unless explicitly authorized; outbound downloads absent or allowlisted |
| Privilege | Run as a dedicated non-admin test user where possible; no access to owner home directories, real keychains, signing keys, browser profiles, or production repositories |
| Secrets | No ambient credentials; test secrets generated per run, stored only in the staging environment, never written to evidence verbatim, and deleted after cleanup |
| Tooling | Provisional tools live outside the product dependency graph; pinned source/version/hash, reviewed license and provenance; no auto-updates during a run; no telemetry/upload enabled |
| Evidence | Stored in an access-controlled assessment location referenced from the report; redact secrets; define retention and deletion at the end of the work package |
| Recovery | Stop conditions and clean-slate restore verified before testing; cleanup verified and recorded after testing |

### 3.3 Tool qualification (including optional security tools)

Any assessment tool — CLI scanner, protocol fuzzer, MCP server, framework, or AI agent
integration — must remain **optional and replaceable**. Before use in an authorized
assessment, record and review:

- official source repository, exact commit/version, integrity/hash, license, dependency
  provenance and lock/reproducibility status;
- tool inventory/capabilities, required privileges, local process boundaries, network
  destinations, credential/config access, logging/evidence retention, and update behavior;
- how it is isolated, how its findings are verified, and how the program proceeds without it;
- advertised features are insufficient evidence; marketing/README claims are not verification;
- approval of any new external tool/network access via the owner process; tools are not
  trusted to define scope or auto-remediate.

### 3.4 Recording and cleanup

Each assessment record includes: assessment ID; authorization reference; repository
commit/build and target OS/architecture; environment description; scope and allowlist;
tool name/source/version/commit/hash/config (if any); operator and reviewer; start/end
times; procedures/commands or test cases; evidence location; findings IDs; deviations;
stop events; cleanup and restoration verification. Evidence must be sufficient for an
independent reviewer to reproduce critical findings without exposing secrets.

**Stop conditions:** scope doubt; unexpected target instability/data corruption; exposure of
real secrets/user data; unexpected network egress; authorization ambiguity; production
impact risk; any tool attempting unauthorized access. On stop: halt activity, preserve
minimal safe evidence, notify owner, restore snapshot, rotate any accidentally exposed test
credential, and record the incident/outcome.

**Prohibited:** unauthorized scanning/exploitation; testing non-Veyra targets; using real
credentials/data; destructive tests without explicit authorization; hiding or editing
findings; bypassing gates or dependency/license controls; uploading project content/private
data to external services; leaving test networks, processes, accounts, or secrets behind;
installing HexStrike or any tool as part of documentation-only work.

---

## 4. HexStrike MCP evaluation (optional candidate only)

### 4.1 Status and method

**Status: unevaluated candidate — NOT approved for Veyra use. Not installed, configured,
launched, integrated, or executed.** WP-R9A performed a **read-only public-source desk
review** on 2026-12-30 to inform an evaluation checklist. Evidence is limited to source and
repository metadata inspection; it is not a runtime test, exhaustive security audit, or
endorsement. The program works without HexStrike, and this plan does not require it.

Inspected official repository: `https://github.com/0x4m4/hexstrike-ai`, branch `master`,
commit `d689933ff579d839c676c82b231f8e98326c5f04` (dated 2026-08-03; latest repository
metadata checked 2026-12-30; no tags or releases exist at that commit; single branch). Files
in the commit tree: `LICENSE`, `README.md`, `requirements.txt`, `hexstrike-ai-mcp.json`,
`hexstrike_mcp.py`, `hexstrike_server.py`, and `assets/`. The README advertises "HexStrike AI
MCP Agents v6.0", 150+ tools, and 12+ agents, and teases a future v7.0; the server `/health`
response reports version `6.0.0`. Advertised version/features are README/API claims, not
independently verified release artifacts.

### 4.2 Evaluation matrix

| Area | Verified read-only findings at the inspected commit | Status / assessment |
|---|---|---|
| Source repository, version, provenance | Public repo `0x4m4/hexstrike-ai`; default/single branch `master`; inspected commit `d689933ff579d839c676c82b231f8e98326c5f04`; no tags/releases; latest commit is a README update; functional code changes concentrated in 2025; README advertises v6.0 and an unreleased v7.0; no provenance/SBOM/artifact signatures in repo | **Verified facts; reproducibility gap** — version provenance is commit-based only (README v6.0 is not an immutable release). Re-evaluation must pin an exact commit plus file hashes |
| License and notices | MIT `LICENSE` ("Copyright (c) 2026 Muhammad Osama (0x4m4)"); README references OTT Cybersecurity LLC; third-party tools are installed separately under their own licenses; no dependency notice bundle in repo | **MIT verified for the repository code**; combined distribution/tool licensing and notices would require separate review before any use |
| Dependency provenance | `requirements.txt` uses loose version ranges: `flask>=2.3,<4`, `requests>=2.31,<3`, `psutil>=5.9,<6`, `fastmcp>=0.2,<1`, `beautifulsoup4>=4.12,<5`, `selenium>=4.15,<5`, `webdriver-manager>=4.0,<5`, `aiohttp>=3.8,<4`, `mitmproxy>=9,<11`, `pwntools>=4.10,<5`, `angr>=9.2,<10`; only `bcrypt==4.0.1` pinned; no lockfile/hashes; `150+` external security tools (e.g., nmap, masscan, sqlmap, hydra, hashcat, ghidra, volatility3, prowler, trivy, kube-hunter, shodan-cli) installed separately with unpinned versions; no tests/CI workflow/Dockerfile in the inspected tree | **Gap** — unconstrained/transitive Python dependencies and external toolchain cannot be reproduced deterministically or audited as a fixed graph; includes offensive/binary-exploitation/browser-automation packages |
| Tool inventory and capabilities | `hexstrike_mcp.py` (~218 KB, 5,470 lines) exposes 151 `@mcp.tool()` functions; `hexstrike_server.py` (~735 KB, 17,289 lines) exposes 156 Flask routes covering command execution, file create/modify/delete/list, process list/terminate/pause/resume, Python package installation, payload/exploit generation, CVE/intelligence, browser and network/web/OSINT/cloud/container/binary/CTF tool orchestration | **Verified inventory from source**; capability surface is broad, offensive, and state-changing; no capability scoping or per-tool isolation observed |
| MCP transport and authentication boundary | `hexstrike_mcp.py` is a FastMCP server using `mcp.server.fastmcp.FastMCP("hexstrike-ai-mcp")` and `mcp.run()`; supplied configs use stdio (`hexstrike-ai-mcp.json`, README VS Code config). It proxies requests over plain HTTP to `--server` default `http://127.0.0.1:8888` via `requests.Session` with no authorization header/token. The Flask server has no authentication middleware/token checks (`X-API-Key` absent; no login/before-request authentication). `app.run(host="0.0.0.0", port=API_PORT, debug=DEBUG_MODE)` binds all interfaces; `HEXSTRIKE_HOST` (default 127.0.0.1) is only printed in the banner, not used to bind. `--debug` enables Flask debug mode. README recommends considering authentication for production | **High-risk gap** — unauthenticated network-reachable API that can execute shell commands/file/process operations; plain HTTP; MCP client trusts server URL without authentication; only safe if never network-exposed and isolated, and still no defense-in-depth |
| Local process and privilege boundaries | Server runs as the invoking OS user with no sandbox/container in source; `subprocess.Popen(..., shell=True)` observed in two executor paths; `/api/command` accepts an arbitrary `command` string; file operations act on caller-supplied paths without visible root confinement; `/api/python/install` installs packages; browser automation launches Chrome with `--no-sandbox`, `--disable-web-security`, `--allow-running-insecure-content`, `--ignore-certificate-errors`, `--ignore-ssl-errors`; README warns it provides "powerful system access" and recommends isolated VMs | **High-risk gap** — effectively arbitrary command/file access under the server account with weak isolation; unsuitable for a normal workstation or any environment containing real Veyra source/keys/data |
| Network and data handling | Can make outbound requests to assessment targets through integrated tools and target checks; queries `services.nvd.nist.gov` and `api.github.com` for CVE/exploit intelligence; cloud tools reference separately configured API keys; results/command output are cached in memory and returned over HTTP/MCP; logs written to stdout and `hexstrike.log` in the working directory; no default TLS or evidence protection observed | **Gap** — broad egress and target interaction; sensitive target data/secrets can appear in command output, logs, caches, and MCP responses; egress allowlisting/redaction/retention not built in |
| Configuration and credential exposure | README configs contain absolute paths and placeholder `http://IPADDRESS:8888`; tool relies on environment/config for server port/host; cloud/API tool credentials come from external tools/config; no secret store, least-privilege credential isolation, or redaction found; MCP proxy has no credential separation | **Gap** — ambient credentials and server URL are unauthenticated trust points; requires dedicated isolated user/VM with no secrets if ever trialed |
| Logging, evidence and retention | Console + `hexstrike.log` in current working directory (PermissionError falls back to console); INFO/debug logging; in-memory cache with TTL; process/telemetry endpoints expose system metrics; no tamper-evident audit trail, defined retention, or export integrity observed | **Gap** — not suitable as authoritative assessment evidence. Veyra must capture its own run records/evidence and protect/redact logs |
| Isolation, reproducibility and maintenance | No container/Dockerfile/CI/tests/lockfile in inspected tree; README suggests isolated security VMs; Python files are commit-pin-able, external tools are not; repository activity shows one primary contributor, sparse 2026 changes (README/license) after 2025 code work, no releases/tags, high issue count (~144 open issues at review date), and a planned commercial v7/desktop direction | **Maintenance/reproducibility risk** — cannot rely on it as a maintained or reproducible control; must be re-evaluated at a pinned commit/hash with dependency lock and SBOM before any trial |
| Advertised features vs evidence | README advertises autonomous pentesting, 150+ tools, AI intelligence, visual reporting, v7 features; inspected source confirms broad tool orchestration but also the gaps above. No independent benchmark/security evaluation reviewed | **Advertised claims insufficient** — not evidence of quality, safety, or suitability |

### 4.3 Disposition and conditions for any future consideration

**Disposition: NOT APPROVED — candidate only; do not install, configure, integrate, launch,
or execute under this plan or WP-R9A.** It must not be attached to an AI agent with access to
Veyra source, real data, credentials, or production networks.

If the owner later wishes to consider a **separate authorized isolated trial**, at minimum:

1. Obtain explicit owner authorization and a dedicated work package with written scope and
   target allowlist; do not mix the trial with a product release gate.
2. Pin the exact source commit and record SHA-256 hashes of every file; build a locked,
   isolated environment with an SBOM and dependency/license review.
3. Run only in a disposable, network-restricted VM/container under a dedicated non-admin
   user with no Veyra source, keys, tokens, personal data, shared mounts, or LAN access;
   allow only explicitly listed targets/egress; disable telemetry/updates.
4. Keep the MCP server and API reachable only inside the isolated environment; never bind
   the API beyond localhost/isolation; never enable debug mode on an exposed interface.
5. Require human authorization for every state-changing/disruptive test; record tool
   version/hash/config, targets, dates, and Veyra-owned evidence/cleanup verification;
   manually triage every finding and recreate it independently.
6. Independently review the tool source/security and the trial results; re-evaluate after
   any update. Trial approval, if ever granted, is not product approval or integration
   approval, and the assessment program must remain fully usable without HexStrike.

**Program stance:** HexStrike is not required, not integrated, not approved, and not part of
Veyra's product, CI, or release dependencies. Layers A/B/C proceed with standard project
tests, manual procedures, and whichever independently reviewed tools are separately
approved.

---

## 5. Vulnerability and finding management

### 5.1 Severity scale

Severity is assessed from verified evidence and impact, not tool labels alone. Use:
**Critical / High / Medium / Low / Informational**.

| Severity | Working definition (examples, not exhaustive) |
|---|---|
| **Critical** | Direct, readily achievable compromise of a trust boundary with severe impact — e.g., unauthenticated remote host control, bypass of authorization/permission gate permitting unrestricted host access, extraction of stored secrets/host identity keys, or silent exfiltration of user data/keys without meaningful preconditions |
| **High** | Serious confidentiality, integrity, or authorization failure with realistic preconditions — e.g., authentication/pairing bypass under limited conditions, scope/origin escalation, path/import containment escape, command/model injection reaching privileged action, downgrade of fail-closed boundary, or exposure of sensitive data in logs/exports |
| **Medium** | Meaningful security weakness requiring significant preconditions or with limited impact — e.g., partial information disclosure, weak validation with contained impact, missing hardening on a restricted surface, denial of service limited to local/staging conditions |
| **Low** | Minor security weakness/hardening gap with low impact or unlikely preconditions — e.g., defense-in-depth improvement, non-sensitive configuration weakness |
| **Informational** | Observation/hardening note with no demonstrated direct security impact, or a candidate finding not reproduced |

Severity may be adjusted with documented rationale. Ambiguous findings stay at the higher
severity until verified.

### 5.2 Required finding record

Every finding — from any layer, tool, dependency advisory, or review — is recorded in one
register with at least:

| Field | Content |
|---|---|
| Identifier | Unique ID (e.g., `VULN-2026-001`) and optional external advisory/CVE/CWE mapping |
| Title / component | Concise description and affected crate, app, protocol, config, dependency, or tool |
| Severity | Critical / High / Medium / Low / Informational with rationale |
| Evidence | Source path/line, test case/command, log excerpt, protocol capture, or advisory reference (redacted of secrets) |
| Reproducibility | Exact steps/environment where reproduced; or reason not reproduced |
| Impact | What boundary/asset is affected and realistic consequence |
| Preconditions | Required user interaction, permissions, network position, configuration, platform |
| Remediation | Required fix/mitigation, acceptance criteria, and links to changes/tests |
| Owner | Accountable person/role and due/review date |
| Retest result | Who retested, when, method, and outcome/evidence |
| Disposition | Open / In Progress / Fixed / Retest Pending / Verified Fixed / Accepted Risk (owner-approved exception) / False Positive / Deferred / Duplicate, with rationale |

### 5.3 Release-blocking rule and exceptions

- **Critical and High findings block release**, including phase completion and the proposed
  release gates in §8, until **Verified Fixed** through retest.
- An exception is permitted only with an **explicit, documented project-owner approval**
  recording the finding ID, rationale, residual risk, compensating controls, affected
  releases/platforms, expiration/review date, and owner signature/record. Exceptions must be
  visible in the assessment report/status; **no silent waivers**, blanket waivers, or
  "accepted" defaults are allowed.
- Medium/Low/Informational findings are tracked to disposition before the relevant gate;
  Medium findings require a documented decision (fix or explicit owner-accepted residual
  risk) before release. Informational notes may be closed with rationale.
- False positives require reproduction attempts and rationale; they stay recorded with
  disposition rather than deletion.
- Dependency advisories (`cargo-deny`, yanked crates, RUSTSEC advisories) use the same
  register with the advisory ID linked; a narrow `deny.toml` exception or owner risk
  acceptance must follow existing governance and must not be silently broadened.
- Fixes that change a trust boundary require Layer A tests plus re-assessment, and may
  require independent Layer C retest. Retest evidence is mandatory before closure.
- Findings in assessment tools themselves are recorded and reported separately from Veyra
  product findings; they do not close or excuse Veyra findings.

---

## 6. Phase assessment matrix (Phases 1–11)

**Non-authorization note:** Phase names below are assessment-planning labels for product
surfaces. Phase 6–11 labels (**Connect Pro**, **Routines Pro**, **Companions Studio Pro**,
**Intelligence Pro**, **Distributed Inference**, **Ecosystem**) describe candidate future
surfaces for assessment planning only. They do not define or approve roadmap phases, Pro
scope (D-11 remains open), architecture, or authorization; future work requires explicit
owner decisions, separate design documents/ADRs, and applicable gates. Where a future
surface differs, this matrix is updated before assessment. **No assessment has been
performed for any phase.**

Recurring rules for every row: Layers A/B/C apply as applicable; all findings enter the §5
register; required evidence includes the vulnerability register dispositions and cleanup
record in addition to the phase-specific evidence listed; Critical/High findings block the
phase/release gate unless an explicit owner-approved documented exception exists.

| Phase / surface | Entry conditions | Security boundaries in scope | Assessment methods | Required evidence | Exit conditions | Independent review requirement |
|---|---|---|---|---|---|---|
| **1 — Host / CLI** | Implemented Phase 1 surface exists and is eligible; incremental during M6 as eligible surfaces become available and gates satisfied; comprehensive during M7 hardening/Phase 1 closure. Pairing/transport only after D-06/D-21/WP-R3C conditions satisfied and M6 authorized. Current state: only foundations exist; no formal assessment yet. | Host API authn/authz and origin binding; local-admin auth; device pairing/TLS/SPKI; network exposure (loopback default, LAN opt-in); storage/schema and encryption gates; secrets (OS keyring, D-15 fallback, zeroization/redaction); model ingestion (hash, path/import containment, redirect strip); permission gate/tool loop; SSE/idempotency/recovery; logging/audit | **A:** unit/contract/integration/security tests, architecture guard tests, redaction canaries, `cargo-deny`/SBOM/dependency review, protocol negative tests. **B:** staging host+CLI protocol/authz/permission abuse matrices, path/import containment, malformed model metadata/parser fuzzing, log/secret leakage, config/network exposure checks, redaction canaries. **C:** independent review of Phase 1 trust boundaries (P1-M7-05), focused authz/crypto/model-ingestion reviews as needed, threat-model update | Layer A/B test results mapped to boundaries; P1-M7-04 security suite completion; P1-M7-05 independent review report; updated threat model; native Windows 11/macOS 14+ runtime evidence for claims (M7-06) or explicit outstanding gap; vulnerability register; cleanup record | All **actually implemented** Phase 1 trust boundaries assessed; findings dispositioned; Critical/High Verified Fixed or explicit owner-approved exception; Phase 1 exit criteria and security review recorded; threat model updated; no claim made for unimplemented surfaces or outstanding native evidence | **Required before Phase 1 completion** (P1-M7-05 and existing ROADMAP Phase 1 exit criterion 11); incremental independent review for gated pairing/transport once eligible |
| **2 — Desktop** | Phase 1 exit criteria met; D-08/ADR-0012 resolved (ADR-0012 is Proposed today); desktop developer build exists with declared capabilities | Tauri v2/WebView CSP and content trust; IPC capability allowlists/commands; local host API loopback/pinning; local file access/import/export/download staging; model metadata/download integrity and resume; settings/storage/secrets access; update mechanism if present (signing/notarization is Phase 3) | **A:** Rust/UI tests, Tauri capability/config review and tests, downloader hash/redirect/corruption tests, dependency/SBOM checks. **B:** staged IPC/command abuse, WebView injection/XSS/CSP checks, path/import containment, downloader integrity/resume tests, local API authz, file permission checks, config review. **C:** independent desktop trust-boundary review (WebView/IPC/local API/downloader); update review when introduced | Capability manifest review; IPC abuse/negative tests; downloader/import integrity evidence; dependency/SBOM results; updated threat model; vulnerability register; cleanup record; independent review report | Desktop boundaries assessed; downloader/import cannot bypass validation/confirmation; Critical/High Verified Fixed or owner-approved exception; Phase 2 security review recorded/updated; no unimplemented update claim | **Required before Phase 2 exit** and whenever IPC/update trust boundaries change; ADR-0012 approval is a separate prerequisite |
| **3 — Mobile** | Phase 2 exit; D-14 (mobile OS/store strategy) and D-24 (platform boundary) resolved; mobile design review and real-device test environment available | Pairing/device identity and secure key storage; local network discovery/transport; client cache/offline conversations; local-only notifications (no FCM/APNs cloud push); platform permissions (microphone only if voice approved); app intents/shortcuts handoff; import/export/delete and backup behavior | **A:** shared protocol/client tests, platform unit/integration tests, storage/cache tests. **B:** on-device pairing/revocation/negative tests, permission grant/deny/revoke, cache/export/delete/backup inspection, network capture (no silent cloud, loopback/LAN scoped), static analysis. **C:** independent mobile/client trust-boundary review; native platform evidence review | Real-device matrix results; permission matrix; pairing/revocation/negative tests; cache/storage/delete/export evidence; network captures; dependency/SBOM; updated threat model; vulnerability register; cleanup; independent review | Boundaries assessed on target platforms; no silent cloud/push; cache and device identity protections evidenced; Critical/High Verified Fixed or exception; Phase 3 security review recorded; store-compliance review separate/not a substitute | **Required before Phase 3 exit**; review native security-sensitive changes and platform key/notification boundaries |
| **4 — Quick Invoke** | Phase 2/3 client foundation stable; owner prioritizes invocation methods; D-16/D-19 resolved where voice/audio is involved; OS permission design and real-hardware test environment available | Microphone/wake-word and activation boundaries; shortcut/App Intents/assistant-role invocation origin and spoofing; foreground vs background limits; permission prompts; audio retention/export exclusion (default discard); invocation payload/content as untrusted input; platform integration privileges | **A:** permission/intent tests, default-off/feature-detection tests, audio retention/export exclusion tests, client tests. **B:** on-device permission denial/revocation, spoofed/duplicate invocation attempts, background/battery behavior, audio capture/retention inspection, native validation. **C:** independent review of activation/microphone/platform-integration boundaries | Per-platform feature/permission evidence; opt-in/default-off proof; spoof/denial/revocation tests; audio discard/retention tests; native device evidence; updated threat model; vulnerability register; cleanup; independent review | Every invocation method optional, opt-in, permission-gated, feature-detected and validated; no unsupported wake-word claim; microphone/audio handling evidenced; Critical/High Verified Fixed or exception; Phase 4 security review recorded | **Required before Phase 4 exit** and when new microphone/OS integration boundaries are added |
| **5 — Companions** | Core/client event APIs stable; owner approves character/presentation/asset licensing scope; client foundations available; synthetic asset corpus available | Imported/third-party asset and content parsing; animation/asset loaders; optional voice packs (D-16/D-19); permission-controlled actions (text, grammar, clipboard, cross-device); isolation from engine (no privileged access); disable switch; asset provenance/licensing | **A:** permission-path/disable tests, asset validation tests, dependency/license checks. **B:** fuzzing asset/content parsers, malformed/altered assets, path traversal/archive tests, clipboard/cross-device action abuse through permission gate, provenance/license audit. **C:** independent review of companion isolation and permission-controlled actions | Permission-flow tests; disable-without-core-impact evidence; asset fuzz/validation results; asset license/provenance inventory; dependency/SBOM; updated threat model; vulnerability register; cleanup; independent review | Companions fully disableable without affecting core; no privileged engine access; all actions flow through the permission model; assets licensed/provenance recorded; Critical/High Verified Fixed or exception; Phase 5 security review recorded | **Required before Phase 5 exit** and when new asset formats/actions are added |
| **6 — Connect Pro (remote connectivity, sync, file transfer, clipboard)** | Explicit future owner decision and accepted design/ADRs; D-11 Pro boundary resolved; threat model updated; earlier phases stable as required; no work or authorization now; staging relays only if separately authorized | Remote connectivity/relay trust and end-to-end authentication/encryption; device authorization/scopes/revocation; sync integrity/conflict behavior; file transfer path/content/size limits; clipboard data boundaries; opt-in remote exposure and no core degradation; no silent cloud fallback; metadata leakage; Pro boundary cannot paywall privacy/security | **A:** crypto/transport/protocol tests, E2E relay tests, sync/file/clipboard tests, permission tests. **B:** staging relay/MITM-style tests on isolated network, authz/revocation/replay, malformed sync/file inputs and path containment, cross-device permission abuse, metadata/log leakage checks, egress verification. **C:** independent architecture/cryptography/threat-model review plus security assessment | Accepted ADRs/threat model; crypto/relay trust review; E2E and revocation/replay evidence; sync/file/clipboard abuse tests; privacy/metadata/no-silent-cloud evidence; permission tests; vulnerability register; cleanup; independent crypto/security review | Remote features opt-in and fail-closed; relay/E2E/authz/revocation verified; core remains local-first and uncompromised; no security/privacy paywall; Critical/High Verified Fixed or exception; independent crypto/security review recorded | **Required before any remote-exposure release**; independent crypto/protocol review mandatory; separate owner/ADR authorization required |
| **7 — Routines Pro (workflows, scheduling, approvals, audit)** | Explicit future owner decision and accepted design/ADRs; tool/permission model stable; storage encryption/retention gates (e.g., D-07/D-15) satisfied for any persisted schedule/audit data; no authorization now | Workflow authorization and scoped tool grants; scheduled/autonomous execution limits; approval checkpoints and origin binding; untrusted model output/input injection; audit log integrity/redaction/retention; background scheduling, clock/timezone/restart; fail-closed when locked/offline; no privilege escalation beyond interactive grants | **A:** authz/approval matrix tests, expiry/revocation/time tests, scheduler/restart tests, audit/redaction tests. **B:** staging replay/expiry/revocation and direct-API approval-bypass attempts, injection through models/tools, clock/race/restart abuse, audit tamper/leakage checks. **C:** independent review of autonomy/permission/approval/audit boundaries | Permission/approval matrix; checkpoint/origin-binding tests; injection/tool-boundary tests; scheduler/restart/clock evidence; audit integrity/redaction evidence; updated threat model; vulnerability register; cleanup; independent review | Scheduled/autonomous actions never exceed granted scope; approval checkpoints enforced; audit records complete/protected; disable/kill path verified; Critical/High Verified Fixed or exception; independent review recorded | **Required before release** and when autonomous execution/approval boundaries change |
| **8 — Companions Studio Pro (custom content, imported packs, voice licensing)** | Explicit future owner decision and accepted design/ADRs; Phase 5 stable; asset/voice licensing policy approved; content validation design accepted; no authorization now | Untrusted imported packs/archives/manifests; no silent code/script execution; path traversal/symlink/zip bombs/resource exhaustion; asset provenance/signatures; voice pack licensing/consent; content validation/output handling; pack update/rollback; licensing compliance | **A:** manifest/validation tests, parser/resource-limit tests, provenance checks. **B:** fuzzing archives/manifests/media parsers, traversal/symlink/zip-bomb/resource-exhaustion tests, malicious pack/update/rollback, provenance/license audit, static scan. **C:** independent review of pack ingestion, provenance, content validation and voice licensing | Pack validation/fuzz results; path/resource containment evidence; provenance/license verification; voice licensing/consent evidence; no-code-execution evidence; updated threat model; vulnerability register; cleanup; independent review | Only validated packs with recorded provenance/licensing accepted; parser/resource limits enforced; no untrusted code execution; Critical/High Verified Fixed or exception; independent review recorded | **Required before release**; focused re-review when new archive/media/codec formats are added |
| **9 — Intelligence Pro (model routing, context isolation, multi-model orchestration)** | Explicit future owner decision and accepted design/ADRs; D-11 Pro boundary resolved; routing/policy and context-handling design accepted; any external provider requires separate explicit decision; no authorization now | Model routing policy and local-vs-opt-in external behavior; context isolation between conversations/profiles/devices; untrusted model output and tool authorization boundary; multi-model orchestration and cross-context leakage; provider credential handling if ever approved; no silent cloud/fallback; logging/redaction; privacy/security parity with free core | **A:** routing/policy/isolation tests, tool-boundary tests, credential-hygiene/redaction tests. **B:** staging injection/multi-model leakage tests, routing-policy bypass attempts, network egress checks for no silent cloud, provider config/credential exposure, log/evidence inspection. **C:** independent model-boundary/privacy/security review; any provider onboarding requires separate decision and review | Routing/isolation evidence; injection/tool-authorization tests; egress/no-silent-cloud evidence; credential/log hygiene; privacy/Free-boundary review; updated threat model; vulnerability register; cleanup; independent review | Routing/context/tool boundaries assessed; no silent cloud fallback; security/privacy capabilities not paywalled or weakened; Critical/High Verified Fixed or exception; independent review recorded | **Required before release**; separate decision + independent review before any external provider |
| **10 — Distributed Inference** | Explicit future owner decision after centralized architecture is stable; separate design documents/ADRs accepted; host/worker identity, transport, crypto, enrollment and key-management decisions closed; isolated staging network available; no authorization now | Host/worker identity and enrollment/revocation; transport authentication/encryption; untrusted worker/host assumptions; task/model/input/output integrity; execution isolation and resource limits; data/context exposure/retention; replay/ordering/clock skew; sidecar/local-runtime constraints preserved | **A:** identity/authz/protocol/crypto/task tests, isolation tests, contract suite. **B:** staging worker abuse/enrollment attempts, replay/revocation/clock tests, malformed protocol/task fuzzing, cross-worker/cross-task data access, resource-exhaustion/DoS, isolated-network transport tests. **C:** independent distributed-systems/crypto/security architecture review plus assessment | Accepted ADRs/threat model; enrollment/identity/revocation tests; transport auth/crypto review; task integrity/isolation evidence; data-handling/retention evidence; fuzz/abuse/DoS results; vulnerability register; cleanup; independent crypto/security reviews | Host/worker identity and transport auth verified; task integrity and execution isolation evidenced; data handling bounded; revocation works; Core local-first/opt-in boundaries preserved; Critical/High Verified Fixed or exception; independent crypto/security review recorded | **Required before any distributed release**; independent crypto/protocol and architecture review mandatory; separate owner authorization/ADRs required |
| **11 — Ecosystem (extensions, third-party integrations, packages, updates)** | Explicit future owner scope/decision; extension/integration architecture, threat model and permission model designed; package signing/provenance/update infrastructure designed; no untrusted plugin loading before decision; no authorization now | Extension/plugin isolation and declared capabilities/permissions; manifest validation; package provenance/signatures/update channel/rollback/revocation; third-party network/data/credential access; dependency and build supply chain; publisher identity; no unrestricted assistant access; no security/privacy paywall; licensing/notices | **A:** manifest/signature/permission/update tests, dependency/SBOM/provenance checks. **B:** sandbox/privilege-abuse and escape tests, malicious package/update/rollback/freeze, signature/provenance verification, dependency-confusion/typosquatting review, fuzzing parsers, network/data-access abuse tests. **C:** independent ecosystem threat-model/security review and supply-chain/provenance audit | Extension architecture/ADRs/threat model; declared-permission review; signing/update/rollback/revocation tests; sandbox/isolation evidence; dependency/SBOM/provenance audit; incident-response/kill-switch procedure; vulnerability register; cleanup; independent review | No extension exceeds declared permissions; signed provenance and update verification enforced; revocation/kill path works; supply-chain evidence recorded; Critical/High Verified Fixed or exception; independent review recorded | **Required before ecosystem/publishing launch** and before any sandbox boundary change; independent supply-chain review required |

**Matrix notes:**

- Phase 1 pairing/transport assessment execution remains **gated** by D-06 (OPEN), D-21
  (OPEN), and WP-R3C conditions (NO-GO for M6/production on current evidence; no approved
  PAKE/TLS provider). The matrix documents what will be assessed once those gates are
  satisfied; it does not authorize implementation or testing of production pairing.
- Existing accepted/approved requirements and engineering rules still apply; §8 separates
  them from new proposed requirements.
- If a phase is never pursued or its scope changes, the matrix row is revised through normal
  documentation governance; no row is evidence that work occurred.

---

## 7. Phase 1 first formal assessment placement

### 7.1 Current state (2026-12-30)

Phase 1 is **in progress**. Only foundations exist: workspace, domain/ports, v1 protocol DTOs
and fixtures, platform secret storage plus feature-gated fallback hardening, provisional
unfrozen plaintext-at-rest storage schema v1, inference abstraction/contract suite/mock, and
host capability/integration test helpers. **No engine, hardware profiler, model-management
pipeline, production runtime adapter, host service, production pairing/TLS/auth, CLI
commands, or UI exists.** `P1-M7-04` (security test suite completion) and `P1-M7-05`
(independent security review) are **not yet executed** and M7 is not authorized. No formal
Phase 1 security assessment has occurred. WP-R8 A2/A3 reviews were focused implementation
reviews of the M1-06 fallback hardening, not a Phase 1 trust-boundary assessment; native
Windows 11/macOS 14+ runtime evidence remains outstanding.

### 7.2 Incremental assessments during M6

When M6 is authorized and host/CLI surfaces are implemented, assess each eligible surface
incrementally as it lands — **do not defer all security testing to M7**:

- Eligible Phase 1 surfaces to assess as implemented: host API routes/limits/timeouts/
  error handling; local-admin authn/authz and origin/device binding; pairing, TLS/SPKI,
  scopes and revocation **only when D-06/D-21/WP-R3C conditions are satisfied and M6
  pairing work is authorized**; loopback default/LAN opt-in network exposure; storage/
  schema boundaries; secret storage/keyring/fallback; model ingestion/import/manifest/
  redirect handling; permission gate and safe-tool loop; SSE resume/idempotency/recovery;
  logging/redaction/audit.
- Each increment records: implemented surface/commit, assessment scope/authorization,
  methods (A/B/C), pass/fail evidence, findings IDs, retest status, and any gate still
  unmet. Incomplete/unimplemented surfaces are explicitly listed as not assessed.
- Findings from increments carry forward into the M7 comprehensive assessment and register.
- Testing of production pairing/transport remains gated by D-06, D-21, and WP-R3C
  conditions; no production PAKE/TLS provider is approved. Planning or isolated research
  does not substitute for gate closure.

### 7.3 Comprehensive assessment during M7 hardening / Phase 1 closure

During M7 (once authorized and eligible), conduct the first formal comprehensive Phase 1
assessment:

1. Build the trust-boundary coverage map against the **actual implemented** host/CLI
   capabilities and updated threat model.
2. Complete Layer A evidence (P1-M7-04 security test suite: pairing, local-admin auth,
   origin binding, authz, permissions, path/import containment, sidecar token never in
   argv, model ingestion/redirect strip, backup plaintext, key rotation/repair, redaction
   canaries) and any needed Layer B isolated staging assessment of the implemented host/
   CLI and relevant platform/secret-storage behavior.
3. Obtain Layer C independent security review of Phase 1 trust boundaries (P1-M7-05) and
   record findings; resolve or track them per §5.
4. Record native Windows 11 x64 and macOS 14+ Apple Silicon evidence for claims that require
   native runtime (M7-06); cross-target compile/Linux CI is not native evidence.
5. Update the threat model, risk register, docs, status and report; confirm all Phase 1 exit
   criteria (including ROADMAP exit criterion 11) and any owner-approved proposed gate (§8)
   are satisfied before claiming completion.

**Honesty rule:** A roadmap reference, plan, or test run does not imply assessment
completion. Phase 1 can claim a completed security assessment only when evidence for the
actual implemented surfaces exists and the gate record states scope and limitations.

---

## 8. Proposed release gates

> **Proposed — awaiting project-owner approval.** These gates supplement — and do not
> replace or weaken — existing approved requirements and existing engineering requirements.
> They are not in force until the owner approves them; approval should be recorded through
> normal governance. Nothing here authorizes a phase, changes an ADR/decision, authorizes
> an exception, or alters the Free/Pro boundary. For future phases, a gate applies only if
> the owner separately authorizes that phase/surface.

### 8.1 Proposed common gate requirements (new, awaiting owner approval)

For every proposed release gate below, the following **new proposed requirements** apply in
addition to phase-specific items:

1. Execute the applicable rows of the §6 assessment matrix on the actual release scope,
   with Layer A/B evidence and any required Layer C independent review recorded.
2. Maintain the §5 vulnerability register for all findings; all Critical/High findings are
   **Verified Fixed**, or have an explicit owner-approved documented exception with
   compensating controls, residual risk, and review/expiry date; no silent waivers.
3. Update [THREAT_MODEL.md](THREAT_MODEL.md) and residual-risk records for the release
   scope; no contradicted ADR or unreviewed trust boundary.
4. Record assessment authorization/scope/environment, tool provenance (if tools used),
   evidence location, and cleanup verification; assessment tools remain optional and
   replaceable.
5. Record explicit gate sign-off in the phase/release report and status, distinguishing
   verified scope from untested/unsupported platforms or features.
6. Preserve Free-core privacy/security guarantees and absence of silent cloud fallback;
   no security fix or core privacy/security capability is paywalled or degraded by Pro.

### 8.2 Per-phase proposed release gates

| Phase / release gate | Existing approved requirements (already governing; not new) | Existing engineering requirements incl. security review (already governing; not new) | New proposed requirements (awaiting owner approval) |
|---|---|---|---|
| **Phase 1 completion** | D-01/D-02/D-03/D-23 (ADR-0013/0014/0019); accepted ADRs 0001–0008/0015/0018; Phase 1 exit criteria 1–11 in ROADMAP; D-15/D-22 approved with recorded conditions; D-07 conditions and ADR-0011 acceptance before schema freeze/real data; D-05 before M4; D-06/D-21/WP-R3C conditions before M6; ADR-0009/0010/0011 acceptance or recorded fallbacks; no Phase 1 completion authorization yet | [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md) verification/testing/security-review rules; existing M7 tasks P1-M7-03 log redaction, P1-M7-04 security test suite completion, P1-M7-05 independent security review, P1-M7-06 native Windows/macOS evidence; ROADMAP exit criterion 11 (security review recorded; threat model updated); WP-R8 native evidence conditions; phase completion checklist | Run the Phase 1 §6 row on actual implemented host/CLI capabilities; incremental M6 assessment records (no deferral of all testing to M7); vulnerability register complete with Critical/High closed or explicit owner-approved exception; independent review findings dispositioned; native evidence for native claims or explicitly tracked gap; sign-off that Phase 1 security assessment is complete for the stated scope; no assessment claim for unimplemented surfaces |
| **Desktop** | Phase 1 exit criteria met; ADR-0012/D-08 approved (currently Proposed); Phase 2 scope/exit in ROADMAP; decisions D-16…D-20 as applicable; no GUI before headless path works (D-03); D-02 platform priorities | Existing engineering security review at every phase changing a trust boundary; Phase 2 exit "security review updated"; tests/evidence/ADR/Obsidian/Graphify/status checklist; WCAG is existing product accessibility requirement (not security evidence); native desktop build/run evidence on target OSes | Desktop row in §6 executed: Tauri/WebView/IPC capability and CSP assessment, local API/file access/download/model handling assessment, parser fuzzing where untrusted inputs exist, updated threat model, vulnerability register gate, independent desktop trust-boundary review recorded; if an update mechanism exists, assess its signing/integrity before enabling; no unresolved Critical/High without owner exception |
| **Mobile** | Phase 2 exit; D-14/D-24 resolved; Phase 3 scope/exit in ROADMAP (Android/iOS clients, offline cache, local/foreground notifications, no FCM/APNs cloud push, permissions, packaging/signing); D-02 platform priorities | Engineering security review for new trust boundaries; tests/evidence; platform capability matrix verified on real devices; store-compliance review recorded (existing but not security proof); native device evidence | Mobile row in §6 executed on real devices: pairing/device-identity/key-store, local-network, cache/offline data, notification privacy, platform-permission and export/delete/backup assessment; static analysis and isolated network capture showing no silent cloud; independent client/mobile trust-boundary review; vulnerability register gate; no Critical/High without owner exception |
| **Quick Invoke** | Phase 2/3 client foundation stable; owner prioritization/scope (ROADMAP Phase 4 entry); D-16/D-19 resolved where voice/audio; existing Phase 4 exit (methods optional, feature-detected, permission-gated, tested on real hardware where available; no unsupported wake-word claim; battery/privacy impact documented; default-off/visible indicator/mic permission; no mobile background wake word); D-03/D-23 preserve scope boundaries | Engineering security review at trust-boundary change; security tests for new microphone/OS integration; tests/verification evidence; docs/ADR/status updates | Quick Invoke row in §6 executed: activation/microphone spoof and permission denial/revocation tests, background/foreground boundary checks, audio discard/retention/export-exclusion evidence, on-device native evidence, threat-model update, independent review, vulnerability register gate, no Critical/High without owner exception |
| **Companions** | Phase 5 entry (core/client event APIs stable; owner approves character/presentation/asset licensing scope); existing Phase 5 exit (fully disableable; no privileged engine access; all actions through permission model; assets documented licenses); D-16/D-19 if voice; D-11 Pro boundary if any Pro aspect later proposed | Engineering security review for asset parsing/actions; security tests for permission-controlled actions; docs/status; dependency/license governance | Companions row in §6 executed: asset/content parser fuzzing, resource/path containment, provenance/license verification, disable-without-core-impact proof, clipboard/cross-device action permission tests, independent review, vulnerability register gate, no Critical/High without owner exception |
| **Connect Pro remote access** | Explicit future owner decision and accepted design/ADRs; D-11 Pro boundary resolved; Phase 6+ entry rule (separate design docs/ADRs after centralized stability); local-first/no-cloud core (ADR-0004); no remote exposure by default; Pro must not paywall privacy/security/core local inference; no current authorization | Engineering security review for remote connectivity/relay crypto/trust boundary; security tests mandatory; docs/ADR/status; threat model updated; native evidence for native claims; no untrusted plugin/service shortcuts | Connect Pro row in §6 executed: independent architecture/cryptography review, E2E relay/transport trust and device-auth/revocation tests, sync/file-transfer/clipboard abuse and containment tests, metadata/log/privacy leakage checks, opt-in/fail-closed and no-silent-cloud evidence, vulnerability register gate, no Critical/High without owner exception; separate owner authorization before any remote exposure |
| **Routines Pro** | Explicit future owner decision and accepted design/ADRs; D-11 Pro boundary; ADR-0007 deny-by-default and scoped permissions; applicable D-07/D-15/D-22 storage/key gates for persisted schedules/audit; no current authorization | Engineering security review for autonomous/scheduled execution and audit trust boundary; security tests for approval/tool boundaries; docs/status; threat model updated | Routines Pro row in §6 executed: approval-checkpoint bypass/replay/expiry tests, least-privilege tool scope and revocation tests, injection-through-model/tool tests, scheduler/restart/clock tests, audit integrity/redaction evidence, fail-closed disabled/locked behavior, independent review, vulnerability register gate, no Critical/High without owner exception |
| **Intelligence Pro** | Explicit future owner decision and accepted design/ADRs; D-11 Pro boundary; ADR-0002 runtime independence, ADR-0004 local-first/no-cloud core, ADR-0005 identity/profile separation, ADR-0007 deny-by-default; any external provider requires separate explicit decision; no silent cloud fallback; no current authorization | Engineering security review for model-routing/context/multi-model trust boundaries; security tests for untrusted model output/tool authorization; docs/status; threat model updated | Intelligence Pro row in §6 executed: routing/context-isolation tests, prompt-injection/tool-boundary tests, credential/log hygiene, isolated egress test proving no silent cloud fallback, privacy/Free-core parity review, vulnerability register gate, independent review, no Critical/High without owner exception; separate provider decision/review if external providers proposed |
| **Distributed inference** | Explicit future owner decision after centralized architecture stable; Phase 6+ entry (separate design docs/ADRs); D-11 boundary; ADR-0003 centralized first and ADR-0002 runtime port constraints; no current authorization | Engineering crypto/security review for host-worker identity, transport and execution trust boundaries; security tests mandatory; docs/ADR/status; threat model updated; native/isolated-network evidence | Distributed row in §6 executed: enrollment/identity/revocation and transport auth tests, task/model/data integrity and isolation tests, worker abuse/replay/malformed protocol/DoS tests, bounded data handling/retention, isolated-network tests, independent crypto/protocol/architecture review, vulnerability register gate, no Critical/High without owner exception; separate owner authorization before implementation/release |
| **Third-party ecosystem** | Explicit future owner scope/decision and accepted design/ADRs; current ADR-0001 no untrusted plugin discovery/premature complexity and no extension loading before design; D-11 Pro boundary; D-01/Apache-2.0 compatibility and licensing/notice rules; Free-core privacy/security guarantees; no current authorization | Engineering security review for extension/permission/package/update trust boundaries; supply-chain/dependency/license governance; security tests; docs/status; threat model updated | Ecosystem row in §6 executed: manifest/permission/capability review, signature/provenance/update/rollback/revocation tests, sandbox isolation/escape and privilege-abuse tests, dependency-confusion/typosquatting/SBOM audit, parser fuzzing, kill-switch/incident procedure, independent security + supply-chain review, vulnerability register gate, no Critical/High without owner exception; separate owner authorization before any extension publishing/loading launch |

**Owner approval needed:** adopting the §8 proposed gates (and the program as binding
engineering requirement) is a project-owner decision. The report
[reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md](reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md)
records the required decisions. Until approved, these are proposals under this planning
artifact, not gate changes.

---

## 9. Status, gaps and next steps

- **What is complete (WP-R9A):** this documented, consistent, tool-independent security
  assessment program, HexStrike candidate desk evaluation, phase matrix, Phase 1 placement,
  proposed release gates, and associated roadmap/scope/status/navigation updates.
- **What is NOT complete:** any actual security assessment, scan, penetration test, fuzzing
  campaign, tool validation/trial, HexStrike installation/integration, gate adoption, or
  decision closure. Existing WP-R8/M1-06 native evidence conditions, M1/M2 gates, D-05/D-06/
  D-07/D-21/D-22/D-15 status, ADR-0009/0010/0011 Proposed status, schema v1 unfrozen status,
  and absence of Wave 1B/M3 or M4–M7 authorization are unchanged.
- **Next steps when authorized:** obtain owner approval/rejection of the proposed program and
  gates; then, as each phase/milestone becomes authorized, execute Layer A continuously,
  Layer B in isolated staging, and Layer C independent reviews at the gates in §6/§8,
  recording evidence and findings in the §5 register. Any HexStrike trial requires a
  separate owner-authorized work package and the §3/§4 conditions.
