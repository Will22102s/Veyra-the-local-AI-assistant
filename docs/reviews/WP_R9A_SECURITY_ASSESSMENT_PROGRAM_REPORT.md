# WP-R9A — Security Assessment Program Report

- **Work package:** WP-R9A — Security assessment program (documentation-only)
- **Date:** 2026-12-30
- **Status / verdict:** **WP-R9A COMPLETE — DOCUMENTATION-ONLY PLANNING.** This work package
  created the tool-independent security assessment program and reconciled the roadmap,
  product-scope, navigation and status documents. **No formal security assessment has been
  performed**, no scanner/penetration tool/test infrastructure was installed or executed,
  HexStrike MCP remains an **unevaluated, unapproved candidate**, and the proposed release
  gates await project-owner approval.
- **Related:** [SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md),
  [ROADMAP.md](../ROADMAP.md), [PRODUCT_SCOPE.md](../PRODUCT_SCOPE.md),
  [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [THREAT_MODEL.md](../THREAT_MODEL.md),
  [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [ADR_INDEX.md](../ADR_INDEX.md),
  [ENGINEERING_CONVENTIONS.md](../ENGINEERING_CONVENTIONS.md),
  [status/CURRENT_STATUS.md](../status/CURRENT_STATUS.md),
  [Home.md](../Home.md), [agent-context.md](../agent-context.md), [AGENTS.md](../../AGENTS.md),
  [WP-R8 M1-06 closure report](WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md)

> **Status separation (critical):** Completion of WP-R9A means only that the assessment
> program is documented consistently. It is **not** evidence that Veyra, any phase, any
> release, any crate, any dependency, or any assessment tool passed or underwent a security
> assessment. Current engineering state is recorded in
> [status/CURRENT_STATUS.md](../status/CURRENT_STATUS.md).

---

## 1. Executive summary

WP-R9A was authorized as a documentation-only work package. It adds
[SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md) as a canonical planning artifact
covering:

1. purpose, scope, principles and non-goals;
2. three complementary assessment layers — Layer A continuous verification, Layer B automated
   assessment in authorized isolated staging, and Layer C independent review;
3. assessment environment, explicit authorization/allowlist, synthetic-data, evidence,
   stop-condition and cleanup rules;
4. a read-only public-source desk evaluation of HexStrike MCP as an **optional, replaceable
   candidate only**;
5. vulnerability/finding management, including required record fields and release-blocking
   rules for Critical/High findings;
6. a complete Phase 1–11 assessment matrix (entry conditions, boundaries, methods, evidence,
   exit conditions and independent-review requirements);
7. Phase 1 first formal assessment placement — incremental during M6 as eligible implemented
   surfaces appear and gates are satisfied, comprehensive during M7 hardening/Phase 1 closure;
8. proposed release gates that separate existing approved requirements, existing engineering
   requirements and **new proposed requirements awaiting owner approval**.

The plan is tool-independent and works without HexStrike or any other named tool. The
roadmap, product-scope quality requirement, Obsidian/agent navigation and status documents
were updated to reference it without changing scope, authorization, exits or decisions.
[PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md) received a planning-only placement note aligning
M6 incremental and M7 comprehensive assessment with existing P1-M7-04/P1-M7-05/P1-M7-06
without changing tasks, exit criteria, gates or authorization.

**Not done / not claimed:** no security assessment, scan, penetration test, fuzzing,
benchmark, tool validation, HexStrike installation/configuration/launch/execution, Rust/Cargo/
CI edit, production code edit, ADR edit, decision closure, schema freeze, or new authorization.
See [status/CURRENT_STATUS.md](../status/CURRENT_STATUS.md) and §11–§13 below.

---

## 2. Documents created and changed

### 2.1 Created

| Document | Purpose |
|---|---|
| [docs/SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md) | Canonical WP-R9A security assessment program: principles, Layers A/B/C, environment/authorization, HexStrike candidate desk evaluation, vulnerability management, Phase 1–11 matrix, Phase 1 placement, proposed release gates, status/gaps |
| [docs/reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md](WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md) | This execution report: documents changed, principles, HexStrike status, phase matrix, gates, requirements split, owner decisions, verification, working-tree status and verdict |

### 2.2 Updated (WP-R9A edits)

| Document | WP-R9A change | Governance boundary preserved |
|---|---|---|
| [docs/ROADMAP.md](../ROADMAP.md) | Added cross-phase security assessment program section and related reference; status/date note | No phase order/scope/exit/gate/authorization change; Phase 6–11 labels explicitly non-authorizing; no assessment claim |
| [docs/PRODUCT_SCOPE.md](../PRODUCT_SCOPE.md) | Added §7 product-wide security assessment quality requirement and Free/Pro boundary statement; status/date/related note | Requirement explicitly **proposed**; D-11 remains open; no scope/authorization change; no assessment or gate approval implied |
| [docs/Home.md](../Home.md) | Added `[[SECURITY_ASSESSMENT_PLAN]]` governance navigation, WP-R9A report entry and status bullet | Planning-artifact status only; HexStrike not installed/configured/executed; no state change |
| [docs/status/CURRENT_STATUS.md](../status/CURRENT_STATUS.md) | Added planning-artifact status bullet, table row, related links and Next steps item 8; updated last-updated note | WP-R8 COMPLETE WITH CONDITIONS, M1-06 conditions, M1/M2 NOT complete, CI/native-evidence status, decision states and authorization preserved verbatim |
| [docs/agent-context.md](../agent-context.md) | Added resume-snapshot sentence, canonical-doc links and next-action paragraph | Navigation/resume only; no engineering-state or decision change |
| [AGENTS.md](../../AGENTS.md) | Added authoritative-doc-map row, report-list mention and concise status note | Minimal navigation/context only; no plan duplication or state change |
| [docs/PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md) | Added planning-only M6/M7 security-assessment placement note after M6 exit | Tasks, exit criteria, gates and authorization unchanged; M6/M7 remain gated; no assessment performed |

### 2.3 Not changed by WP-R9A

WP-R9A made **no** edits to Rust sources, Cargo manifests/lockfile, `deny.toml`, CI/release
workflows, scripts, tests, licensing/notice files, ADR files/`ADR_INDEX.md`, decision states,
or `docs/OPEN_DECISIONS.md`. Pre-existing uncommitted WP-R8 changes in shared documents
(`AGENTS.md`, `Home.md`, `status/CURRENT_STATUS.md`, `agent-context.md`,
`PHASE_1_BACKLOG.md`, etc.) were preserved; WP-R9A added only the planning updates above.

---

## 3. Principles preserved

The plan and all updates preserve these Veyra security principles:

- **Local-first, user-controlled data:** essential assistant functionality works without a
  Veyra-operated cloud service/user account; no silent cloud fallback; only user-initiated
  model discovery/download from an explicitly configured source is default outbound access.
- **Deny-by-default permissions and least privilege:** tools, files, network targets,
  clipboard, microphone and device capabilities require explicit scoped grants.
- **Explicit device and user authorization:** pairing, local-admin operations, sensitive
  settings and destructive actions require explicit authorization; loopback alone is not
  authentication (D-21 remains OPEN).
- **No unrestricted assistant/tool access:** model output and model files are untrusted;
  enforcement is at tool/permission/schema/isolation boundaries, never by prompt trust.
- **Fail-closed security boundaries:** missing/ambiguous credentials, keys, ACLs, transport
  verification or policy decisions fail closed; secrets stay out of logs/argv/exports/
  backups/plaintext storage.
- **No absolute privacy/security claims:** verified facts, limitations and untested scope
  (including native Windows 11/macOS 14+ evidence gaps) are reported honestly.
- **Free-core boundary:** essential privacy, security and core local inference remain in the
  free open-source core; Pro cannot paywall privacy/security, weaken boundaries or add
  mandatory cloud dependencies (D-11 remains open).
- **Assessment safety and least privilege:** only owned/authorized Veyra targets, isolated
  staging, dedicated/synthetic accounts/data, explicit allowlists, no production secrets/user
  data, specific human authorization for state-changing/disruptive tests, recorded evidence
  and verified cleanup.
- **Tool independence and replaceability:** assessment tools are optional, reviewed and
  replaceable; advertised tool features are insufficient evidence; the program works without
  HexStrike or any named tool.

---

## 4. HexStrike MCP evaluation status

**Status: unevaluated optional candidate — NOT approved. Not installed, configured, launched,
integrated, or executed by WP-R9A.** WP-R9A performed a read-only public-source desk review on
2026-12-30 using the official repository
[`0x4m4/hexstrike-ai`](https://github.com/0x4m4/hexstrike-ai), branch `master`, inspected commit
`d689933ff579d839c676c82b231f8e98326c5f04` (2026-08-03). Latest repository metadata checked
2026-12-30: MIT license, no tags/releases, single branch, contributors `0x4m4` (62) and
`aoxley` (1), 144 open issues; repository contains only `LICENSE`, `README.md`,
`requirements.txt`, `hexstrike-ai-mcp.json`, `hexstrike_mcp.py`, `hexstrike_server.py` and
`assets/` (no lockfile, tests, CI, Dockerfile, packaging config or security policy at that
commit). Evidence is limited to source/repository metadata inspection; it is **not** a runtime
test, exhaustive security audit, benchmark or endorsement.

Key read-only findings (full matrix in
[SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md) §4.2):

| Area | Verified finding | Assessment |
|---|---|---|
| Version/provenance | README advertises "HexStrike AI MCP Agents v6.0" / future v7.0; `/health` code reports version `6.0.0`; no tags/releases; latest 2026 commits are README/license only, code changes mainly 2025 | Version is commit-based only; README/API claims are not immutable release artifacts; reproducibility/provenance gap |
| License/dependencies | Repo `LICENSE` is MIT ("Copyright (c) 2026 Muhammad Osama (0x4m4)"); README references OTT Cybersecurity LLC; `requirements.txt` uses loose ranges (only `bcrypt==4.0.1` pinned, no hashes/lockfile); 150+ external security tools installed separately and unpinned; no dependency notice bundle | Repository MIT verified; combined tool/licensing/notice review and deterministic dependency graph would be required; gap |
| Tool inventory | `hexstrike_mcp.py` (217,937 bytes, 5,470 lines) has 151 `@mcp.tool()` functions; `hexstrike_server.py` (734,576 bytes, 17,289 lines) has 156 Flask routes covering command execution, file create/modify/delete/list, process control, Python package install, exploit/payload generation, browser/network/OSINT/cloud/container/binary/CTF orchestration | Broad, offensive, state-changing capability surface with no observed per-tool scoping |
| MCP/HTTP auth boundary | FastMCP proxy (`FastMCP("hexstrike-ai-mcp")`, `mcp.run()` default stdio) forwards over plain HTTP to `--server` with no auth header; Flask server has no authentication/authorization middleware/token checks; `app.run(host="0.0.0.0", port=API_PORT, debug=DEBUG_MODE)` binds all interfaces though `HEXSTRIKE_HOST` default `127.0.0.1` is read/printed but not used for binding | High-risk gap: unauthenticated network-reachable command/file/process API; unsafe unless isolated; no defense-in-depth |
| Process/privilege boundary | Runs as invoking OS user with no sandbox/container in source; `subprocess.Popen(..., shell=True)` observed in two executor paths; `/api/command` accepts arbitrary command strings; file operations use caller-supplied paths without visible root confinement; browser automation uses `--no-sandbox`, `--disable-web-security`, `--ignore-certificate-errors`, `--ignore-ssl-errors`; README warns of powerful system access and recommends isolated VMs | High-risk gap: effectively arbitrary command/file access under the server account; unsuitable for normal workstations or any environment with real Veyra source/keys/data |
| Network/data handling | Can interact with assessment targets; queries NVD (`services.nvd.nist.gov`) and GitHub API for CVE/exploit intelligence; cloud tools rely on separately configured API keys; in-memory caches/process registry; logs to stdout and `hexstrike.log` in working directory; no built-in egress allowlist/redaction/evidence protection/TLS observed | Gap: broad egress and target interaction; target data/secrets can appear in output, logs, caches and MCP responses |
| Config/credentials | Example configs contain absolute paths and placeholder `http://IPADDRESS:8888`; relies on environment/config for host/port and external API credentials; no secret store, least-privilege credential isolation or redaction found | Gap: ambient credentials and unauthenticated server URL are trust points; any trial requires dedicated isolated VM/user with no secrets |
| Logging/evidence/retention | Console + `hexstrike.log` in cwd; in-memory TTL cache; system metrics/process endpoints; no tamper-evident audit trail, retention policy or export integrity observed | Gap: not suitable as authoritative assessment evidence; Veyra must record/protect its own evidence and redact logs |
| Isolation/reproducibility/maintenance | No container/Dockerfile/CI/tests/lockfile; Python files commit-pinnable but external tools not; one primary contributor, sparse 2026 changes, no releases/tags, 144 open issues, planned commercial v7/desktop direction | Maintenance/reproducibility risk; re-evaluation at pinned commit/file hashes with locked deps/SBOM needed before any trial |
| Advertised features vs evidence | README advertises autonomous pentesting, 150+ tools, AI intelligence, visual reporting, v7 features; source confirms broad orchestration plus the gaps above; no independent benchmark/security evaluation reviewed | Advertised claims insufficient for quality/safety/suitability |

**Disposition:** **NOT APPROVED — candidate only.** Do not install, configure, integrate,
launch or execute under this plan or WP-R9A; never attach it to an agent with access to Veyra
source, real data, credentials or production networks. Any future isolated trial requires
explicit separate owner authorization/work package, exact commit/file hashes, locked/sbom'd
environment, disposable network-restricted non-admin VM/container with no Veyra source/keys/
data/LAN, localhost-only isolation without debug exposure, human authorization for
state-changing/disruptive tests, Veyra-owned evidence/cleanup verification, manual independent
retriage/reproduction of findings and independent source/trial review (plan §4.3). Trial
approval would not be product/integration approval, and the assessment program must remain
fully usable without HexStrike.

---

## 5. Assessment program summary

- **Layers:** **A — continuous verification** (unit/contract/integration/security tests,
  architecture guards, fmt/clippy/rustdoc, `cargo-deny` advisories/bans/licenses/sources,
  lockfile/SBOM/dependency review, secret/redaction canaries, parser property/fuzz tests,
  static analysis, threat-model updates, review); **B — automated assessment** (milestone/
  pre-release, authorized isolated staging: protocol abuse, authn/authz matrices, permission
  bypass, path/import containment, malformed untrusted inputs, downloader integrity/redirect,
  log/secret exposure, config/network exposure, fuzzing, isolated capture); **C — independent
  review** (phase-exit/release/trust-boundary changes; independent source/design/threat-model/
  crypto/authz/protocol/parser/permission/supply-chain review, Layer A/B evidence verification,
  independent retest, qualified penetration test when warranted). No layer/tool suffices alone;
  every finding enters one register and carries through retest to gate disposition.
- **Environment/authorization:** explicit written owner authorization (assessment ID, scope,
  targets, window, read-only vs state-changing/disruptive, assessor), explicit target
  allowlist of owned/authorized Veyra targets, isolated disposable staging (never production or
  real user install), synthetic data/accounts, no dev credentials/signing keys/production
  secrets/real user data/unrelated files, documented network boundaries (loopback default, no
  unauthorized LAN/internet egress), dedicated non-admin user, pinned/reviewed tooling with no
  telemetry/auto-updates, access-controlled/redacted evidence with retention/deletion rules,
  verified recovery/cleanup, stop conditions, and prohibitions (no unauthorized scanning,
  non-Veyra targets, real data, unauthorized destructive tests, hidden findings, gate bypasses,
  external uploads, leftover state).
- **Vulnerability management:** severity from verified impact/evidence (Critical/High/Medium/
  Low/Informational; ambiguous stays higher until verified); every finding records unique ID
  (+ advisory/CVE/CWE where applicable), component/title, severity rationale, evidence (source/
  test/log/capture/advisory, redacted), reproducibility, impact, preconditions, remediation/
  acceptance criteria, owner/due date, retest result (retester/date/method/outcome/evidence),
  and disposition (Open/In Progress/Fixed/Retest Pending/Verified Fixed/Accepted Risk with
  owner-approved exception/False Positive/Deferred/Duplicate). **Critical/High block release**
  (including phase completion and proposed gates) until Verified Fixed by retest or explicit
  documented project-owner exception with finding ID, rationale, residual risk, compensating
  controls, affected releases/platforms, expiration/review date and signature — no silent,
  blanket or default waivers. Medium requires documented fix or owner-accepted residual-risk
  decision; Low/Informational tracked to disposition; false positives retained with rationale;
  dependency advisories use the same register; boundary-changing fixes require Layer A tests,
  re-assessment and Layer C retest where applicable; tool findings are recorded separately.

---

## 6. Phase assessment matrix summary

Full matrix (entry conditions, boundaries, methods, evidence, exit conditions, independent
review) is in [SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md) §6. All rows share
the §5 vulnerability register, cleanup record, Critical/High release-blocking rule and
independent-review applicability. **No phase assessment has been performed.** Phase 6–11 labels
are assessment-planning labels only; they do not define/approve roadmap phases, Pro scope
(D-11 open), architecture or authorization.

| Phase / surface | Primary security boundaries assessed | Independent-review requirement |
|---|---|---|
| **1 — Host / CLI** | Host API authn/authz, origin binding, local-admin auth, pairing/TLS/SPKI, network exposure (loopback default/LAN opt-in), storage/schema/encryption gates, secrets/keyring/fallback, model ingestion/import/redirect strip, permission gate/tool loop, SSE/idempotency/recovery, logging/audit | **Required before Phase 1 completion** (P1-M7-05 + ROADMAP exit criterion 11); incremental independent review for gated pairing/transport when eligible |
| **2 — Desktop** | Tauri v2/WebView CSP/content trust, capability-scoped IPC/commands, local host API loopback/pinning, file access/import/export/download staging, model download/integrity/resume, settings/storage/secrets, update signing if present | **Required before Phase 2 exit** and on IPC/update trust-boundary changes; ADR-0012/D-08 approval separate prerequisite |
| **3 — Mobile** | Pairing/device identity/key storage, local network discovery/transport, cache/offline/delete/export/backup, local-only notifications (no FCM/APNs cloud push), platform permissions, native intents/handoff | **Required before Phase 3 exit**; native security-sensitive and key/notification boundaries reviewed |
| **4 — Quick Invoke** | Invocation origin/spoofing, microphone/wake-word activation, foreground/background/OS limits, permission prompts, default-off/visible indicator, audio discard/retention/export exclusion, untrusted invocation input, platform integration privileges | **Required before Phase 4 exit** and when microphone/OS integration boundaries are added |
| **5 — Companions** | Imported/third-party asset/content parsing, animation/loader isolation, optional voice packs, permission-controlled actions, clipboard/cross-device abuse, disable switch, provenance/licensing, no privileged engine access | **Required before Phase 5 exit** and when new asset formats/actions are added |
| **6 — Connect Pro** | Remote connectivity/relay trust and E2E auth/encryption, device authorization/scopes/revocation, sync integrity/conflicts, file transfer containment/limits, clipboard boundaries, opt-in/fail-closed/no silent cloud, metadata leakage, Pro cannot paywall privacy/security | **Required before any remote-exposure release**; independent crypto/protocol review mandatory; separate owner/ADR authorization |
| **7 — Routines Pro** | Workflow authorization/scoped tool grants, scheduled/autonomous execution limits, approval checkpoints/origin binding, untrusted input/model output injection, audit integrity/redaction/retention, scheduling/clock/restart, fail-closed when locked/offline | **Required before release** and on autonomous-execution/approval boundary changes; separate owner/ADR authorization |
| **8 — Companions Studio Pro** | Untrusted imported packs/archives/manifests, no silent code/script execution, path traversal/symlink/zip bombs/resource exhaustion, asset provenance/signatures, voice pack licensing/consent, content validation, pack update/rollback | **Required before release**; focused re-review when new archive/media/codec formats added; separate owner/ADR authorization |
| **9 — Intelligence Pro** | Model routing policy/local-vs-opt-in-external behavior, context isolation across conversations/profiles/devices, untrusted output/tool authorization, multi-model leakage, provider credential handling if ever approved, no silent cloud/fallback, logging/redaction, Free-core parity | **Required before release**; separate decision + independent review before any external provider; separate owner/ADR authorization |
| **10 — Distributed Inference** | Host/worker identity/enrollment/revocation, transport auth/encryption, untrusted worker/host assumptions, task/model/input/output integrity, execution isolation/resource limits, data/context exposure/retention, replay/ordering/clock skew, sidecar constraints | **Required before any distributed release**; independent crypto/protocol + architecture review mandatory; separate owner authorization/ADRs after centralized architecture stable |
| **11 — Ecosystem** | Extension isolation/declared permissions/capabilities, manifest validation, package provenance/signatures/update/rollback/revocation, third-party network/data/credential access, dependency/build supply chain/publisher identity, no unrestricted assistant access, notices/licensing | **Required before ecosystem/publishing launch** and before sandbox boundary changes; independent security + supply-chain review required; separate owner scope/authorization |

### Phase 1 first formal assessment placement

- **Current state:** Phase 1 is in progress with only foundations; no engine, hardware
  profiler, model pipeline, production runtime adapter, host service, production
  pairing/TLS/auth, CLI commands or UI exists. `P1-M7-04` and `P1-M7-05` are not executed and
  M7 is not authorized. No formal Phase 1 assessment has occurred; WP-R8 A2/A3 reviews were
  focused implementation reviews of M1-06 hardening, not a Phase 1 trust-boundary assessment.
- **Incremental during M6 (when authorized):** assess each eligible implemented host/CLI
  surface as it lands — do not defer all security testing to M7. Eligible surfaces: host API
  routes/limits/timeouts/errors; local-admin authn/authz/origin-device binding; pairing, TLS/
  SPKI, scopes/revocation **only when D-06/D-21/WP-R3C conditions are satisfied and M6 pairing
  work is authorized**; loopback default/LAN opt-in exposure; storage/schema boundaries;
  secret storage/keyring/fallback; model ingestion/import/manifest/redirect handling;
  permission gate/safe-tool loop; SSE resume/idempotency/recovery; logging/redaction/audit.
  Each increment records surface/commit, scope/authorization, methods A/B/C, pass/fail
  evidence, findings IDs, retest status and unmet gates; unimplemented surfaces are explicitly
  listed as not assessed; findings carry into M7.
- **Comprehensive during M7 hardening / Phase 1 closure (when authorized):** map trust
  boundaries to actual implemented host/CLI capabilities and updated threat model; complete
  P1-M7-04 Layer A security suite and any needed Layer B staging assessment; obtain P1-M7-05
  Layer C independent Phase 1 trust-boundary review; record P1-M7-06 native Windows 11 x64 and
  macOS 14+ Apple Silicon evidence for native claims (cross-target compile/Linux CI is not
  native evidence); update threat model/risk register/docs/status/report; verify Phase 1 exit
  criteria and any owner-approved proposed gate before claiming completion.
- **Honesty rule:** roadmap/plan presence or a test run does not imply assessment completion;
  no claim may cover unimplemented surfaces or substitute Linux/cross-compile for native
  evidence. Pairing/transport assessment execution stays gated by D-06 (OPEN), D-21 (OPEN) and
  WP-R3C conditions (NO-GO for M6/production on current evidence; no approved PAKE/TLS
  provider).

---

## 7. Proposed release gates

**Proposed — awaiting project-owner approval.** They supplement and do not replace or weaken
existing approved requirements or engineering rules. They are not binding until owner
approval is recorded; nothing in them authorizes a phase, changes an ADR/decision, authorizes
an exception, or alters the Free/Pro boundary; a future-phase gate applies only if that phase/
surface is separately authorized. Full details are in
[SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md) §8.

### Common proposed requirements (new)

For every gate: execute applicable matrix rows on the actual release scope with Layer A/B
evidence and required Layer C review recorded; maintain the vulnerability register with all
Critical/High Verified Fixed or explicit documented owner-approved exception (compensating
controls, residual risk, review/expiry date; no silent waivers); update threat model/residual
risk with no contradicted ADR or unreviewed boundary; record authorization/scope/environment,
tool provenance if tools used, evidence location and cleanup verification with tools optional/
replaceable; record explicit gate sign-off distinguishing verified scope from untested/
unsupported platforms/features; preserve Free-core privacy/security and absence of silent
cloud fallback with no security/privacy paywall or Pro degradation.

### Per-release gates (summary)

| Gate | Existing approved requirements (already governing) | Existing engineering requirements incl. security review (already governing) | New proposed requirements (awaiting owner approval) |
|---|---|---|---|
| **Phase 1 completion** | D-01/02/03/23 (ADR-0013/0014/0019); accepted ADRs; ROADMAP Phase 1 exit criteria 1–11; D-15/D-22 with conditions; D-07 conditions + ADR-0011 acceptance before schema freeze/real data; D-05 before M4; D-06/D-21/WP-R3C before M6; ADR-0009/0010/0011 acceptance or recorded fallbacks; Phase 1 completion not yet authorized | Engineering conventions verification/testing/security-review rules; existing P1-M7-03 log redaction, P1-M7-04 security suite, P1-M7-05 independent review, P1-M7-06 native evidence; ROADMAP exit criterion 11; WP-R8 native conditions; phase completion checklist | Execute Phase 1 matrix row on actually implemented host/CLI capabilities; incremental M6 assessment records (no deferral to M7); complete vulnerability register with Critical/High closed or explicit owner-approved exception; independent-review findings dispositioned; native evidence for native claims or tracked gap; explicit sign-off that Phase 1 security assessment is complete for stated scope; no claim for unimplemented surfaces |
| **Desktop** | Phase 1 exit; ADR-0012/D-08 approved (Proposed today); Phase 2 scope/exit; D-16…D-20 as applicable; no GUI before headless works (D-03); D-02 platform priorities | Security review at trust-boundary change; Phase 2 exit security review updated; tests/evidence/ADR/Obsidian/Graphify/status checklist; WCAG is existing accessibility requirement not security evidence; native desktop build/run evidence on target OSes | Desktop row executed: Tauri/WebView/IPC capability/CSP, local API/file/download/model handling, parser fuzzing where untrusted inputs exist, updated threat model, vulnerability register gate, independent desktop trust-boundary review; update signing/integrity assessed before enabling if present; no unresolved Critical/High without owner exception |
| **Mobile** | Phase 2 exit; D-14/D-24 resolved; Phase 3 scope/exit (Android/iOS clients, offline cache, local/foreground notifications, no FCM/APNs cloud push, permissions, packaging/signing); D-02 priorities | Security review for new trust boundaries; tests/evidence; real-device platform capability matrix; store-compliance review (not security proof); native evidence | Mobile row executed on real devices: pairing/device identity/key store, local network, cache/offline, notification privacy, permission and export/delete/backup assessment; static analysis and isolated network capture showing no silent cloud; independent mobile/client review; vulnerability register gate; no Critical/High without owner exception |
| **Quick Invoke** | Stable Phase 2/3 client foundation; owner prioritization/scope; D-16/D-19 resolved where voice/audio; Phase 4 exit (optional/opt-in/feature-detected/permission-gated methods, real-hardware testing where available, no unsupported wake-word claim, battery/privacy documented, default-off/visible indicator/mic permission, no mobile background wake word); D-03/D-23 boundaries | Security review at trust-boundary change; security tests for microphone/OS integration; tests/evidence/docs/ADR/status | Quick Invoke row executed: activation/microphone spoof and permission denial/revocation tests, foreground/background boundary checks, audio discard/retention/export-exclusion evidence, on-device native evidence, threat-model update, independent review, vulnerability register gate, no Critical/High without owner exception |
| **Companions** | Phase 5 entry (core/client event APIs stable; owner approves character/presentation/asset licensing scope); Phase 5 exit (fully disableable, no privileged engine access, all actions through permission model, assets licenses documented); D-16/D-19 if voice; D-11 Pro boundary if any Pro aspect proposed | Security review for asset parsing/actions; security tests for permission-controlled actions; docs/status; dependency/license governance | Companions row executed: asset/content parser fuzzing, resource/path containment, provenance/license verification, disable-without-core-impact proof, clipboard/cross-device action permission tests, independent review, vulnerability register gate, no Critical/High without owner exception |
| **Connect Pro remote access** | Explicit future owner decision + accepted design/ADRs; D-11 resolved; Phase 6+ separate design/ADRs after centralized stability; local-first/no-cloud core (ADR-0004); remote exposure off by default; Pro must not paywall privacy/security/core local inference; no current authorization | Security review for remote connectivity/relay crypto/trust boundary; security tests mandatory; docs/ADR/status; threat model updated; native evidence for native claims | Connect Pro row executed: independent architecture/cryptography review, E2E relay/transport trust and device-auth/revocation tests, sync/file/clipboard abuse and containment tests, metadata/log/privacy leakage checks, opt-in/fail-closed and no-silent-cloud evidence, vulnerability register gate, no Critical/High without owner exception; separate owner authorization before remote exposure |
| **Routines Pro** | Explicit future owner decision + accepted design/ADRs; D-11; ADR-0007 deny-by-default/scoped permissions; applicable D-07/D-15/D-22 storage/key gates for persisted schedules/audit; no current authorization | Security review for autonomous/scheduled execution and audit trust boundary; security tests for approval/tool boundaries; docs/status; threat model updated | Routines Pro row executed: approval-checkpoint bypass/replay/expiry tests, least-privilege scope/revocation tests, injection-through-model/tool tests, scheduler/restart/clock tests, audit integrity/redaction evidence, fail-closed disabled/locked behavior, independent review, vulnerability register gate, no Critical/High without owner exception |
| **Intelligence Pro** | Explicit future owner decision + accepted design/ADRs; D-11; ADR-0002 runtime independence, ADR-0004 local-first/no-cloud core, ADR-0005 identity/profile separation, ADR-0007 deny-by-default; any external provider requires separate explicit decision; no silent cloud fallback; no current authorization | Security review for routing/context/multi-model trust boundaries; security tests for untrusted model output/tool authorization; docs/status; threat model updated | Intelligence Pro row executed: routing/context-isolation tests, prompt-injection/tool-boundary tests, credential/log hygiene, isolated egress proving no silent cloud, privacy/Free-core parity review, vulnerability register gate, independent review, no Critical/High without owner exception; separate provider decision/review if external providers proposed |
| **Distributed inference** | Explicit future owner decision after centralized architecture stable; Phase 6+ separate design/ADRs; D-11 boundary; ADR-0003 centralized first and ADR-0002 port constraints; no current authorization | Crypto/security review for host-worker identity, transport and execution trust boundaries; security tests mandatory; docs/ADR/status; threat model updated; native/isolated-network evidence | Distributed row executed: enrollment/identity/revocation and transport auth tests, task/model/data integrity and isolation tests, worker abuse/replay/malformed protocol/DoS tests, bounded data handling/retention, isolated-network tests, independent crypto/protocol/architecture review, vulnerability register gate, no Critical/High without owner exception; separate owner authorization before implementation/release |
| **Third-party ecosystem** | Explicit future owner scope/decision + accepted design/ADRs; ADR-0001 no untrusted plugin discovery/premature complexity and no extension loading before design; D-11 boundary; D-01/Apache-2.0 compatibility and license/notice rules; Free-core guarantees; no current authorization | Security review for extension/permission/package/update trust boundaries; supply-chain/dependency/license governance; security tests; docs/status; threat model updated | Ecosystem row executed: manifest/permission/capability review, signature/provenance/update/rollback/revocation tests, sandbox isolation/escape and privilege-abuse tests, dependency-confusion/typosquatting/SBOM audit, parser fuzzing, kill-switch/incident procedure, independent security + supply-chain review, vulnerability register gate, no Critical/High without owner exception; separate owner authorization before publishing/loading launch |

---

## 8. Existing versus proposed requirements

| Category | Items |
|---|---|
| **Existing approved requirements** | D-01 Apache-2.0 core; D-02 platforms; D-03 Phase 1 scope with conditions; D-23 waves (ADR-0019); accepted ADRs 0001–0008/0013/0014/0015/0018; ROADMAP phase order/entry/exit criteria; Phase 1 exit criteria 1–11; D-15/D-22 approved policies with recorded conditions; D-07 conditional direction with mandatory conditions (NOT closed; ADR-0011 Proposed); Free-core privacy/security/local-inference requirement (D-11 Pro boundary OPEN; no Pro work before Phase 2/3 stability); no silent cloud fallback (ADR-0004); deny-by-default permissions (ADR-0007); architecture guard rules |
| **Existing engineering requirements (already governing, incl. security review)** | [ENGINEERING_CONVENTIONS.md](../ENGINEERING_CONVENTIONS.md) documentation/testing/verification/architecture-governance rules; security review when a change affects a trust boundary and at phase exits; `cargo fmt`/`clippy -D warnings`/tests/docs/`cargo deny check`/SBOM/dependency/license governance; P1-M7-03 log redaction, P1-M7-04 security test suite completion, P1-M7-05 independent security review, P1-M7-06 native Windows/macOS evidence; Phase completion checklist; Obsidian/Graphify/status discipline; existing test suites and contract/mock architecture guards |
| **New proposed requirements (awaiting owner approval — not in force)** | Adopt [SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md) as a binding product-wide security assessment quality requirement; Layers A/B/C program with isolated Layer B staging and independent Layer C gate reviews; explicit authorization/allowlist/synthetic-data/evidence/cleanup rules for assessment; Phase 1 incremental M6 assessment records plus M7 comprehensive assessment; single vulnerability register fields and explicit Critical/High release-blocking rule with owner-approved documented exception only (no silent waivers); per-phase proposed release gates and common gate requirements in §7 above; explicit gate sign-off distinguishing tested/untested scope; Phase 6–11 assessment rows when/if separately authorized |
| **Not a requirement / not approved** | HexStrike MCP is **not** required, mandated, integrated or approved; no specific scanner or penetration tool is mandated; Phase 6–11 labels are assessment-planning labels only and do not create phases, Pro scope or authorization; no assessment/tool-validation claim exists from WP-R9A |

---

## 9. Owner decisions required

1. **Adopt, revise or reject the proposed security assessment program and release gates**
   ([SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md) §8; [PRODUCT_SCOPE.md](../PRODUCT_SCOPE.md) §7).
   These are explicitly **new proposed requirements awaiting project-owner approval**; until
   recorded they are proposals, not binding gate changes. WP-R9A did not assign a new decision
   ID or edit [OPEN_DECISIONS.md](../OPEN_DECISIONS.md); the owner may direct recording of the
   adopted proposal through normal governance (OPEN_DECISIONS/ADR/status process).
2. **Any future HexStrike MCP isolated trial:** requires separate explicit owner authorization
   and work package with written scope/allowlist and the §4.3 conditions; trial approval would
   not equal product/integration approval. Current disposition: **not approved**.
3. **Existing open decisions/gates remain unchanged and still require owner action:** D-05
   OPEN (ADR-0009 Proposed), D-06/D-21 OPEN and ADR-0010 Proposed with WP-R3C conditions
   before M6, D-07 conditionally approved but NOT closed with conditions and ADR-0011
   Proposed before schema freeze/real user data/M7, D-15/D-22 implementation/conditions
   (M6/M7, M6-02 UX, native evidence), D-09 before M5-07, D-18 before M3-08, and future-phase
   decisions (D-08/D-10/D-12/D-14/D-16…D-20/D-24, D-11 Pro boundary). WP-R9A resolves none.
4. **Owner actions unchanged from WP-R8:** commit/push uncommitted WP-R8 + WP-R9A work and
   verify remote CI on the resulting HEAD; close native Windows 11/macOS 14+ runtime evidence
   and M6-02 UX conditions; do not implement production pairing/TLS/auth, SQLCipher, schema
   freeze or real user data before gates.

---

## 10. Verification performed

Documentation-only verification was executed on 2026-12-30 (no runtime security testing, no
tool validation, no Rust/Cargo/CI execution required or claimed).

- **Command:** `python3 /tmp/opencode/wp_r9a_validate.py` (validator script outside the
  repository; documentation-only) — **PASS** (exit 0).
  - Relative Markdown links: **292** checked across the 9 WP-R9A-touched documents
    (`docs/SECURITY_ASSESSMENT_PLAN.md`, the WP-R9A report, `docs/ROADMAP.md`,
    `docs/PRODUCT_SCOPE.md`, `docs/Home.md`, `docs/status/CURRENT_STATUS.md`,
    `docs/agent-context.md`, `AGENTS.md`, `docs/PHASE_1_BACKLOG.md`); **0 broken**.
  - Obsidian wikilinks in `docs/Home.md`: **98** checked (including `[[AGENTS]]`,
    `[[SECURITY_ASSESSMENT_PLAN]]`, report links, status links); **0 broken**.
  - Headings/navigation: plan contains 28 headings (9 numbered sections plus required
    subsections §4.2/§4.3/§7.1–§7.3/§8.1–§8.2); report contains 20 headings (13 numbered
    sections); required heading checks passed; `PRODUCT_SCOPE.md` §7 and `ROADMAP.md`
    "Cross-phase security assessment program" present; inline `§` references checked against
    existing numbered sections.
  - Tables: pipe/cell-count consistency checked across the 9 documents; 0 mismatches.
  - Content/scope assertions: security principles, environment/authorization rules, required
    finding-record fields, all 11 phase names in plan and report, HexStrike desk-review facts
    (including commit `d689933ff579d839c676c82b231f8e98326c5f04`, MIT license, not approved/not
    installed), existing-vs-proposed requirement split, and governance-state tokens for
    WP-R8/M1/M2/D-05/D-06/D-21/D-07/D-15/D-22/ADR-0009–0011/schema/native evidence/no
    assessment/HexStrike not executed all passed.
  - Read-only cross-checks of unchanged governance sources: `docs/OPEN_DECISIONS.md` still
    records D-05/D-06/D-21 Open, D-07 conditionally approved/NOT closed, D-15/D-22 approved;
    ADR-0009/ADR-0010/ADR-0011 files and `docs/ADR_INDEX.md` still show Proposed; new files
    exist.
- **Formatting:** `git diff --check` — **exit 0** (no whitespace errors).
- **Git state:** `git status --short | sort` and `git rev-parse HEAD origin/main` captured;
  HEAD = `origin/main` = `219e4149859b36ca8f5d4ab19a24bdd711479da4`; no staging, commit, push,
  reset, checkout or clean performed. `.github/workflows/ci.yml` and `deny.toml` show no
  modified status (unmodified; `Cargo.toml`/`Cargo.lock` modifications are pre-existing WP-R8
  changes, not WP-R9A).
- **Not performed / not claimed:** no Rust/Cargo/CI execution, no runtime security testing, no
  scanner/penetration/fuzz/tool validation, no HexStrike installation/configuration/launch/
  execution, no Graphify refresh (documentation-only; code structure unchanged), and no formal
  security assessment.

---

## 11. Governance and scope checks

- **Documentation-only scope:** WP-R9A modified only Markdown documentation (new assessment
  plan/report and the reconciled ROADMAP/PRODUCT_SCOPE/Home/CURRENT_STATUS/agent-context/AGENTS/
  PHASE_1_BACKLOG notes). No Rust/Cargo/CI/workflow/script/test/license/notice/ADR files were
  edited by WP-R9A.
- **No tool install/config/execution:** HexStrike was only inspected read-only from downloaded
  public source files under `/tmp/opencode/hexstrike-readonly/` (outside the repository); no
  installation, configuration, launch, integration, scanner, penetration tool, test
  infrastructure or network probe was run. No HexStrike or MCP configuration was added to the
  workspace. Public GitHub API metadata was read only to verify repository facts.
- **No assessment completion claimed:** plan/report/ROADMAP/PRODUCT_SCOPE/CURRENT_STATUS/
  PHASE_1_BACKLOG all state that no formal security assessment has been performed; existing
  engineering test evidence (e.g., WP-R8 local tests) is not represented as a security
  assessment.
- **Decision/governance state preserved:** D-05 OPEN; D-06 OPEN; D-21 OPEN; D-07 conditionally
  approved (Option A direction) but NOT closed; D-15/D-22 approved with recorded conditions;
  D-11 OPEN; ADR-0009/0010/0011 remain Proposed; schema v1 unfrozen; no `StorageCipher`/
  SQLCipher; M1/M2 NOT complete; WP-R8 COMPLETE WITH CONDITIONS, M1-06 complete with
  conditions; native Windows 11/macOS 14+ runtime evidence outstanding and Windows file
  fallback remains non-default/fail-closed; no Wave 1B/M3 or M4–M7 authorization; Phase 1
  completion not authorized. WP-R9A added no decision closure and no ADR status change.
- **ADR/scope consistency:** the plan cites existing accepted/proposed ADRs accurately,
  preserves model-runtime independence, Architecture A/centralized-first and local-first/no-
  cloud core, denies base-classification drift, preserves Free-core privacy/security and the
  D-11 open Pro boundary, and explicitly marks Phase 6–11 as non-authorizing planning labels.
  Proposed gate rows separate existing approved vs existing engineering vs new proposed
  requirements. No contradiction with accepted ADRs was found by the documentation checks.
- **No staging/commit/push or destructive Git:** no `git add`, commit, push, reset, checkout or
  clean was performed. WP-R8 changes and owner-local/untracked files remain intact (§12).
- **Graphify:** not refreshed — WP-R9A is documentation-only and made no code-structure
  change; the existing code graph is unaffected and refresh is not justified by this package
  (the earlier WP-R8 refresh remains valid for code structure).

---

## 12. Final working-tree status

Baseline and preservation (recorded 2026-12-30; no staging/commit/push):

- **HEAD:** `219e4149859b36ca8f5d4ab19a24bdd711479da4` equals `origin/main`; no remote CI
  evidence for `219e414` or uncommitted WP-R8/WP-R9A changes is claimed here.
- **WP-R9A changes (new/untracked):**
  - `docs/SECURITY_ASSESSMENT_PLAN.md` (new)
  - `docs/reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md` (new, this report)
- **WP-R9A edits in files that also contain pre-existing WP-R8 modifications:**
  - `docs/ROADMAP.md`, `docs/PRODUCT_SCOPE.md`, `docs/Home.md`,
    `docs/status/CURRENT_STATUS.md`, `docs/agent-context.md`, `AGENTS.md`,
    `docs/PHASE_1_BACKLOG.md` (WP-R9A added the planning-only note/links/status; earlier
    uncommitted WP-R8 edits in these files were preserved)
- **Pre-existing WP-R8 uncommitted changes preserved (not created by WP-R9A):** modified
  `Cargo.lock`, `Cargo.toml`, `NOTICE`, `THIRD_PARTY_NOTICES.md`,
  `crates/veyra-platform/Cargo.toml`, `crates/veyra-platform/src/lib.rs`,
  `crates/veyra-platform/src/secret_store.rs`,
  `crates/veyra-platform/src/secret_store/file_fallback.rs`,
  `crates/veyra-platform/tests/secret_store.rs`, `licenses/README.md`, and WP-R8
  documentation updates (`docs/ARCHITECTURE.md`, `docs/ASSUMPTIONS.md`,
  `docs/INTERFACE_CONTRACTS.md`, `docs/OPEN_DECISIONS.md`, `docs/PHASE_0_READINESS.md`,
  `docs/RISK_REGISTER.md`, `docs/RUST_WORKSPACE_DESIGN.md`, `docs/SECURITY_RESEARCH.md`,
  `docs/STORAGE_DESIGN.md`, `docs/SYSTEM_COMPONENTS.md`, `docs/THREAT_MODEL.md`,
  `docs/reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md`); untracked
  `crates/veyra-platform/src/secret_store/file_fallback/`,
  `docs/reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md`,
  `licenses/windows-sys/`. WP-R8 remains **COMPLETE WITH CONDITIONS**.
- **Pre-existing owner-local/untracked/ignored files preserved:** modified
  `.obsidian/app.json`, `.obsidian/appearance.json`, `.obsidian/core-plugins.json`; untracked
  `.commandcode/`, `docs/reviews/GIT_COMMIT_PUSH_REPORT.md`; ignored `.opencode/agent-state/`,
  `graphify-out/`, `target/`. No global OpenCode configuration or Python Desktop Release
  Auditor project was modified.

Final `git status --short | sort` observed after WP-R9A (2026-12-30; no staging/commit/push):

```text
 M .obsidian/app.json
 M .obsidian/appearance.json
 M .obsidian/core-plugins.json
 M AGENTS.md
 M Cargo.lock
 M Cargo.toml
 M NOTICE
 M THIRD_PARTY_NOTICES.md
 M crates/veyra-platform/Cargo.toml
 M crates/veyra-platform/src/lib.rs
 M crates/veyra-platform/src/secret_store.rs
 M crates/veyra-platform/src/secret_store/file_fallback.rs
 M crates/veyra-platform/tests/secret_store.rs
 M docs/ARCHITECTURE.md
 M docs/ASSUMPTIONS.md
 M docs/Home.md
 M docs/INTERFACE_CONTRACTS.md
 M docs/OPEN_DECISIONS.md
 M docs/PHASE_0_READINESS.md
 M docs/PHASE_1_BACKLOG.md
 M docs/PRODUCT_SCOPE.md
 M docs/RISK_REGISTER.md
 M docs/ROADMAP.md
 M docs/RUST_WORKSPACE_DESIGN.md
 M docs/SECURITY_RESEARCH.md
 M docs/STORAGE_DESIGN.md
 M docs/SYSTEM_COMPONENTS.md
 M docs/THREAT_MODEL.md
 M docs/agent-context.md
 M docs/reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md
 M docs/status/CURRENT_STATUS.md
 M licenses/README.md
?? .commandcode/
?? crates/veyra-platform/src/secret_store/file_fallback/
?? docs/reviews/GIT_COMMIT_PUSH_REPORT.md
?? docs/reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md
?? docs/reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md
?? docs/SECURITY_ASSESSMENT_PLAN.md
?? licenses/windows-sys/
```

This confirms the WP-R9A new files, WP-R9A edits within WP-R8-touched tracked docs, preserved
WP-R8 code/config/doc changes, and preserved owner-local changes; no `.obsidian`, `.commandcode`
or Graphify files were touched by WP-R9A.

---

## 13. Verdict

**WP-R9A: COMPLETE — DOCUMENTATION-ONLY.** The tool-independent security assessment program,
HexStrike candidate evaluation, Phase 1–11 matrix, Phase 1 incremental/comprehensive placement,
vulnerability-management rules and proposed release gates are documented and consistently
linked from the roadmap, product scope, navigation, status, agent context, AGENTS and Phase 1
backlog.

**Actual security assessment: NOT COMPLETED / NOT STARTED by this work package.** No
Veyra capability, phase, release, dependency, tool or environment has passed or undergone a
formal security assessment as a result of WP-R9A. HexStrike MCP is an unapproved candidate
only — not installed, configured, integrated, launched or executed. Proposed release gates and
the proposed product-wide quality requirement await owner approval. WP-R8/M1-06 conditions,
M1/M2 incomplete status, D-05/D-06/D-21 OPEN status, D-07 conditional/not-closed status, ADR-
0009/0010/0011 Proposed status, schema v1 unfrozen status, native Windows 11/macOS 14+ evidence
gap, CI state and all authorization boundaries remain unchanged. Future assessment execution
requires the applicable owner approvals/phase authorization and must follow
[SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md) §3–§8.
