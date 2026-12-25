# Veyra — Security and Privacy Research

- **Research date:** 2026-12-24 (OWASP lists, Hugging Face security docs and platform docs
  read on this date)
- **Status:** Research complete; security architecture **Accepted in principle** (ADR-0007),
  mechanisms **Proposed** pending Phase 1 spikes/security review
- **Related:** [THREAT_MODEL.md](THREAT_MODEL.md), [ARCHITECTURE.md](ARCHITECTURE.md), [MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md), [STORAGE_DESIGN.md](STORAGE_DESIGN.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md)

## 1. Security principles

1. **Deny by default.** No tool, file path, network target, clipboard access or device
   permission is available until explicitly granted.
2. **Least privilege and scoped grants.** Grants name the tool, action, scope and expiry;
   they are per-device and revocable.
3. **The model is not a security boundary.** Prompt injection cannot be "prompted away".
   Safety comes from schema validation, authorization and sandboxing around the model.
4. **Treat everything remote as untrusted:** model files, model cards, chat templates,
   repository metadata, tool outputs, LAN clients, web content.
5. **Process isolation where it buys real safety:** inference runs in a sidecar process;
   risky tools may run in OS sandboxes.
6. **Keys never live with the data they protect.** Device/host keys and data keys live in OS
   secure storage, not in SQLite or config files.
7. **Local by default, opt-in exposure.** Loopback bind, LAN explicit, no UPnP, no remote
   relay in the initial product.
8. **No telemetry by default.** Diagnostics are user-initiated and redacted.
9. **Honest privacy claims.** Document what the architecture cannot guarantee.

## 2. Relevant threat frameworks (verified 2026-12-24)

### 2.1 OWASP Top 10 for LLM Applications 2025

LLM01 Prompt Injection · LLM02 Sensitive Information Disclosure · LLM03 Supply Chain ·
LLM04 Data and Model Poisoning · LLM05 Improper Output Handling · LLM06 Excessive Agency ·
LLM07 System Prompt Leakage · LLM08 Vector and Embedding Weaknesses · LLM09 Misinformation ·
LLM10 Unbounded Consumption.

### 2.2 OWASP Top 10 for LLM Applications 2026 (published October 2026)

LLM01 Prompt Injection · LLM02 Sensitive Information Disclosure · LLM03 Excessive Agency ·
LLM04 Supply Chain · LLM05 Data and Model Poisoning · LLM06 Unbounded Consumption ·
LLM07 Misinformation · LLM08 Hidden Context Exposure · LLM09 Vector and Embedding
Weaknesses · LLM10 Improper Output Handling.

### 2.3 OWASP Top 10 for Agentic Applications 2026

ASI01 Agent Goal Hijack · ASI02 Tool Misuse and Exploitation · ASI03 Identity and Privilege
Abuse · ASI04 Agentic Supply Chain Vulnerabilities · ASI05 Unexpected Code Execution (RCE) ·
ASI06 Memory & Context Poisoning · ASI07 Insecure Inter-Agent Communication · ASI08
Cascading Failures · ASI09 Human-Agent Trust Exploitation · ASI10 Rogue Agents.

### 2.4 Mapping to Veyra

| Risk | Veyra exposure | Primary mitigations |
|---|---|---|
| Prompt injection (LLM01) / goal hijack (ASI01) | User content, files, web pages, tool outputs, memory, model cards can contain instructions | Tools are permission-gated and schema-validated; retrieved content framed as untrusted; no auto-execution; high-risk tools require explicit approval every time or scoped grants with review |
| Sensitive information disclosure (LLM02) / hidden context exposure (LLM08) | System prompts, memory, conversation data sent to models (local) and clients | Local inference by default; memory opt-in; logs redacted; context exposure is local; system prompts not treated as secrets but no leakage to third parties |
| Excessive agency (LLM03/LLM06) / tool misuse (ASI02) / privilege abuse (ASI03) | Tool calls, file/clipboard/network actions | Explicit tool registry, deny-by-default permissions, per-device scopes, bounded tool loops, audit log, no shell by default |
| Supply chain (LLM04/LLM03) | Dependencies, model files, runtime binaries, plugins | Pin revisions + SHA-256; format allowlist; cargo-deny/advisories; signed/verified runtime binaries; no dynamic plugin loading |
| Data/model poisoning (LLM05) | Malicious or low-quality models, poisoned memory | Hash/format checks; benchmark validation; memory provenance + user edit/delete; untrusted-recall framing |
| Unbounded consumption (LLM06/LLM10) | Long prompts, loops, huge files, resource exhaustion | Token/time/tool-iteration budgets; body/size limits; bounded queues; memory reservations |
| Improper output handling (LLM10/LLM05) | Model output rendered in clients, used as tool args | Sanitized Markdown, no raw HTML/scripts; schema validation before tool execution; no direct execution |
| Misinformation (LLM07/LLM09) | Wrong answers presented confidently | UI copy avoids "truth" guarantees; sources/tool outputs shown; user can inspect reasoning where available |
| Memory & context poisoning (ASI06) | Injected false facts persist | Explicit-save default, provenance, user review/edit/delete, untrusted-recall framing, no silent memory writes |
| Insecure inter-agent communication (ASI07) | Future distributed inference / companions | Not implemented; future design must authenticate every host/worker and bind permissions to devices |
| Cascading failures (ASI08) | Tool/runtime crash taking host down | Failure isolation, bounded loops, health checks, sidecar process |
| Human-agent trust exploitation (ASI09) | Permission prompts made confusing or rubber-stamped | Clear, specific prompts (tool, scope, data, reversibility), no dark patterns, easy revoke |
| Rogue agents (ASI10) | A compromised/looping assistant | Bounded autonomy, audit, kill switch/cancel, no self-modification or self-installation |
| System prompt leakage (LLM07 2025) | Prompts may be extracted by user | Not treated as a secret; no credentials in prompts |

## 3. Identity, pairing and transport

### 3.1 Threat

An attacker on the same LAN (passive sniffing, ARP spoofing, rogue mDNS responder, malicious
client) or a device that was paired and later lost/stolen.

### 3.2 Design (proposed, spike S-2 to finalize)

- **Transport:** TLS 1.3 via `rustls` (no OpenSSL dependency in the host), HTTP/1.1 or HTTP/2
  with SSE for streams. Server presents a per-host certificate; its SPKI SHA-256 is shown in
  the pairing QR and pinned by clients after pairing. No plaintext mode on LAN.
- **Host identity:** Ed25519 long-term key generated on first run, private key in OS secure
  storage; `HostId` derived from its public key fingerprint.
- **Device identity:** each paired client generates an Ed25519 key pair locally; private key
  never leaves the device's secure storage. Host stores the public key.
- **Pairing:**
  - Host opens a short-lived (≈5 min), single-use pairing window; the endpoint requires
    **local-admin authentication (D-21)**, not loopback alone, and displays the window/QR
    locally. QR is single-use and short-lived; shoulder-surf/screenshot exposure is a modeled
    threat (T-60).
  - QR path: QR contains host addresses, host ID, SPKI fingerprint and a random 256-bit
    pairing secret (high entropy). Client proves possession of the secret over the pinned
    TLS channel; no PAKE needed because the secret is not guessable.
  - Manual-code path: short numeric code (e.g. 6 digits) + SPAKE2 PAKE (e.g. `spake2` crate)
    so an eavesdropper cannot mount an offline dictionary attack; the **SPKI/certificate
    fingerprint is bound into the SPAKE2 transcript** (or the client verifies a fingerprint
    out-of-band) so the code flow is not MITM-able before pinning; online attempts are
    rate-limited (≤5) and the window closes on exhaustion.
  - Both paths exchange long-term device public keys, define granted scopes at pairing, and
    issue a device credential bound to the host identity and device key. The pairing session
    is consumed atomically.
- **Sessions:** short-lived tokens obtained by signing a **single-use** host challenge
  (nonce + issued-at window, clock-skew tolerance); token TTL and idle timeout are explicit,
  server-authoritative and tested; authorization middleware checks token, device revocation
  and scopes on every request. Tokens are bound to the device identity at issuance (bearer
  token semantics are not overstated; S-2 may choose mTLS/DPoP for per-request binding).
  Scope changes and revocation take effect immediately; device revocation also revokes its
  permission grants.
- **Scopes:** `chat`, `models.read`, `models.manage`, `hardware.read`, `devices.read`,
  `devices.manage`, `memory.read`, `memory.write`, `profiles.manage`, `settings.read`,
  `settings.write`, `data.export`, `host.admin`. Default paired-client scopes exclude
  `host.admin`, `devices.manage` and `data.export` unless granted at pairing. Security-
  sensitive settings (LAN/bind, retention, logging) require `host.admin`/local admin, not a
  default `settings.write` grant.
- **mDNS:** advertise only service name, host ID, protocol major version, pairing flag and
  coarse capabilities; no user name, model names or device list.
- **Rate limiting and lockout:** pairing claims, session exchanges and permission prompts are
  rate-limited; repeated failures close the pairing window and log an audit event.
- **Remote access:** not enabled. If ever added, it must be explicit, separately designed
  (relay/Tunnel with end-to-end keys) and never default.

### 3.3 Open items

- Final TLS/SPAKE2 transcript and certificate format (spike S-2, ADR-0010), including
  SPKI-in-transcript binding, nonce/TTL/clock-skew values, token vs mTLS/DPoP, and
  certificate rotation/repair.
- **Local-admin authentication (D-21):** pairing start, delete-all, host.admin, local-path
  import and security-sensitive settings require an explicit OS-user-bound credential
  (SecretStore/Unix peer credential/named-pipe ACL); loopback alone is not authentication.
  Local-process loopback abuse is modeled (T-59) with negative tests.
- **Host/device key lifecycle (D-22):** host key loss/reinstall changes `HostId`/SPKI and
  unpairs all devices; rotation, recovery/escrow, OS keychain wipe and certificate repair
  flows must be documented/tested (T-61).
- QR display security on shared screens (window expiry, single use, local-admin-gated, no
  reuse; T-60).

## 4. Model supply chain security

### 4.1 Risks

- **Pickle weights** execute arbitrary code when loaded. Hugging Face documents this risk
  and runs pickle import scanning + malware scanning, described as best-effort and not a
  guarantee; files ≥ 2 GB are outside the documented malware-scan size limit.
- **GGUF/safetensors parsers** process untrusted binary data; bugs can become memory-safety
  issues in the runtime process.
- **Chat templates** embedded in model metadata are code-like (Jinja); a malicious template
  could produce unexpected prompts or exploit template engine bugs.
- **Model cards/READMEs** can contain HTML/scripts/misleading instructions.
- **Substitution/tampering:** a download could be swapped if not pinned/verified.
- **Malicious models** (poisoned behavior, hidden triggers) cannot be fully detected by
  scanning; they are a trust decision.

### 4.2 Controls

1. **Format allowlist:** GGUF, safetensors (and ONNX later); **reject pickle/PyTorch `.bin`/
   `.pt`/`.pkl` by default** with a clear explanation.
2. **Pin revisions and verify hashes:** always resolve a 40-char commit SHA; verify artifact
   SHA-256 (from publisher LFS OIDs when available) and exact size before registration;
   record the full artifact manifest + `hash_source` (`publisher_lfs` vs `locally_computed`)
   in `ModelIdentity`. If no publisher hash exists, compute locally, require explicit user
   acknowledgment of the provenance limitation and never describe it as publisher-verified.
3. **Bounded parsing:** metadata limits, strict offset/size validation, no unsafe code in
   Veyra's metadata parsers, fuzzing; actual tensor parsing happens inside the sidecar
   process (crash isolation).
4. **Runtime hardening:** sidecar on loopback with per-launch token passed via
   environment/stdin/fd (never argv, which is world-readable on Linux); disable built-in
   tools, MCP proxy, web UI, CORS; no external bind; run as the same unprivileged user (no
   admin); loopback+token is not a boundary against same-user processes.
5. **Chat template policy:** prefer vetted templates per model family; treat embedded
   templates as untrusted; do not let templates trigger tool execution on the server; if a
   template is required, render it in a controlled way and never execute arbitrary code.
6. **Sanitized model cards:** Markdown → safe text/HTML subset; strip scripts, iframes, event
   handlers, remote images optional; bounded size.
7. **License and gating:** display license; require acceptance for gated/non-permissive;
   Hugging Face token stored via write-only setup (`POST /v1/secrets/hf-token` or local CLI)
   in SecretStore; sent only to `huggingface.co`; `Authorization` stripped on cross-origin
   redirects (CDN/Xet); never in URLs/logs; validate repo_id/revision/artifact_path against
   injection. Local-path import is restricted to local admin or a configured import
   directory (remote clients upload to staging only).
8. **Runtime binary provenance:** if Veyra bundles or downloads `llama-server`, verify hashes
   and signatures; update channel must be authenticated. (Open decision D-04.)
9. **No automatic execution:** installing a model never runs it; benchmarking/loading is a
   user action or a turn.

## 5. Tool execution, file access and clipboard

### 5.1 Tool model

- Tools are explicitly registered in code with: name, description, JSON schema, required
  permission(s), risk level, reversibility, and whether it needs a sandbox.
- Tool arguments from the model are parsed as strict JSON, validated against the schema
  (types, ranges, path normalization), and checked against policy before any side effect.
- High-risk or irreversible actions (write/delete files, execute commands, send network
  requests, clipboard write) require explicit approval; read-only low-risk actions may use a
  scoped grant if the user chooses "allow for this folder".
- No shell string interpolation: process execution uses argument arrays with an allowlisted
  executable and explicit environment/working directory.
- Every call writes an audit entry (tool, action, scope, decision, outcome, redacted summary).
- Permission requests are shown on the originating client with a plain description of what
  will happen, the scope, and whether it can be undone. Timeouts default to deny.
- `PermissionRequest` carries `request_id` and `origin_device_id`; permission decisions and
  turn cancellation are accepted only from the originating device (or local admin), returning
  `origin_device_mismatch` otherwise. `tool_policy` may pre-authorize only low-risk,
  reversible tools; high-risk/irreversible actions always require explicit per-call approval.
- `tool_audit_log` is append-only (enforced by triggers/restricted connection role); device
  revocation revokes its grants; scope/revocation checks are live per request.

### 5.2 File access

- Path scopes are canonicalized (resolve symlinks, `..`, Windows UNC/device paths) and
  contained within user-approved roots; no following symlinks outside scope; reject
  alternate data streams/reparse points where relevant.
- Read vs write vs delete are separate permissions. Directory listing is its own permission.
- Size limits on reads; binary/secret file heuristics warn before sending content to a model.
- No access to the host data directory, keys, config secrets, or model store through file
  tools unless explicitly intended (default deny).

### 5.3 Clipboard

- Clipboard read/write are separate, explicit permissions; reads are user-initiated or
  per-grant with a visible indicator; no background clipboard polling.
- Companion clipboard assistance (future) uses the same permission gate.

### 5.4 Sandboxing (future/optional)

- Where available, risky tools run in an OS sandbox (Linux: bubblewrap/Landlock/seccomp;
  Windows: AppContainer/Job Objects; macOS: App Sandbox for MAS builds or a helper process
  with restricted entitlements; mobile: OS app sandbox already).
- Sandboxing is defense in depth, not a substitute for permissions; cross-platform sandbox
  parity is a research item, not promised for Phase 1.

## 6. Network security

- **Inbound:** loopback default; LAN opt-in; TLS only; no UPnP/NAT traversal; host firewall
  guidance; bind explicit interfaces; request body limits; timeouts; rate limits.
- **Outbound:** only user-initiated model source requests and explicit integrations; no
  telemetry; DNS rebinding/SSRF protection for any tool that fetches URLs (block private/
  loopback/link-local/metadata IPs unless explicitly allowed; re-resolve and pin IPs).
- **Local discovery:** mDNS is unauthenticated by nature; it is used only for discovery, never
  for trust. A rogue mDNS responder can point a client at a wrong host — the client still
  requires the pinned host identity/SPKI from pairing, and pairing requires the out-of-band
  secret/QR from the real host.
- **External integrations** (future): explicit configuration, per-integration scopes, secrets
  in SecretStore, no ambient credentials, separate audit.

## 7. Data protection and privacy

- **At rest:** SQLite with encryption decision pending D-07/ADR-0011 (SQLCipher vs app-level
  AEAD); keys in OS secure storage; a passphrase-encrypted backup/export archive baseline is
  implemented in Phase 1 (M1-05, WP-R2, isolated from D-07 database encryption); the live
  database remains plaintext until D-07.
- **In transit:** TLS 1.3 to clients; loopback HTTP to the inference sidecar (same machine,
  per-launch token); TLS to Hugging Face for metadata/downloads.
- **In memory:** prompts/conversations exist in host memory during a turn; cannot be fully
  protected from a compromised OS or debugger — say so.
- **Logs/diagnostics:** redaction by default; no message content at info+; user-initiated
  diagnostics; no automatic upload.
- **Deletion:** explicit flows; documented limits (SSD wear-levelling, backups, snapshots,
  OS copies).
- **Model data flow:** local models never send data anywhere; however a model downloaded from
  a third party is third-party software/data with its own license and behavior; Veyra cannot
  audit model behavior. State this.

### 7.1 Honest privacy claims (wording guidance)

Safe claims:

- "Your conversations, memory and models are stored on your host device."
- "Core assistant functionality works without a Veyra account or cloud service."
- "The host listens only on localhost unless you explicitly enable LAN access."
- "No telemetry is sent by default."
- "Sensitive tools require your permission."

Unsafe claims (avoid):

- "100% private", "completely anonymous", "no data ever leaves your device" (model downloads
  and LAN clients exist), "unhackable", "your data can never be recovered after deletion",
  "works identically on every platform", "no one can see your data".

## 8. Extension and companion security (future)

- **Companions:** optional client module; read-only event subscription; actions go through
  the same tool registry and permission gate; no direct engine or storage access; disabling
  companions leaves the core unaffected; character assets carry licenses and are data, not
  executable plugins.
- **Extensions/plugins (if ever):** signed manifests, declared capabilities, out-of-process
  execution, explicit install consent, no ambient authority, revocation, no in-process
  loading of untrusted code. Not in the initial product (NG-09).

## 9. Security testing and review gates

| Area | Tests / review |
|---|---|
| Pairing/auth | Wrong secret/code, expired window, replay, attempt lockout, revoked device, scope denial, SPKI transcript binding, local-admin auth (loopback-only denied), cross-device permission/cancel denial (`origin_device_mismatch`), token TTL/clock skew |
| Transport | TLS pinning, no plaintext fallback, certificate rotation/repair flow, host key loss/re-pair |
| Permissions | Deny by default, allow-once vs scope, expiry, revoke, timeout→deny, prompt spoofing resistance, high-risk tool_policy refusal |
| Tools | Schema fuzzing, path traversal/symlink escape, argument injection, size limits, audit completeness/append-only |
| Model ingestion | Hash mismatch, publisher-vs-local hash provenance, oversized files, pickle rejection, malformed GGUF, malicious Markdown/template, multi-file manifest, HF redirect Authorization strip, import path containment |
| Sidecar | Loopback-only bind, token required (not in argv), built-in tools/UI disabled, orphan process cleanup |
| Storage | SQL injection (parameterized), migration safety, encryption at rest (after D-07), backup/export plaintext check, export excludes secrets, idempotency |
| Logging | Redaction tests with canary secrets |
| Supply chain | `cargo deny` licenses/advisories, pinned CI actions, dependency review, runtime binary hashes |
| Network | SSRF/DNS rebinding checks for URL tools, rate limits, body limits |

Security review is required at the end of every phase that changes a trust boundary (Phase 1
host/pairing/tools; Phase 2 downloader/recommendations/memory; Phase 3 mobile permissions).

## 10. Open security decisions

- D-06: final pairing/transport cryptography (spike S-2).
- D-07: encryption at rest (SQLCipher vs AEAD vs hybrid; spike S-3).
- D-04: runtime binary distribution and verification.
- D-21: local-admin authentication mechanism.
- D-22: host key recovery/rotation/certificate repair.
- Whether Phase 1 ships any file-write or shell tool at all (recommendation: no; read-only
  scoped file tool at most, and only after permission tests exist).
- Secure storage fallback UX on headless Linux (D-15).

## 11. Sources (accessed 2026-12-24)

- OWASP Top 10 for LLM Applications 2025: https://genai.owasp.org/llm-top-10/
- OWASP Top 10 for LLM Applications 2026: https://genai.owasp.org/top-10-for-llm-applications-2026/
- OWASP Top 10 for Agentic Applications 2026: https://genai.owasp.org/top-10-for-agentic-applications-2026/
- Hugging Face pickle scanning: https://huggingface.co/docs/hub/en/security-pickle
- Hugging Face malware scanning: https://huggingface.co/docs/hub/en/security-malware
- Hugging Face gated models: https://huggingface.co/docs/hub/models-gated
- Safetensors documentation: https://huggingface.co/docs/safetensors/index
- llama.cpp server security warnings (built-in tools/MCP): https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md
- SQLCipher license and editions: https://www.zetetic.net/sqlcipher/license/
- Apple local network privacy: https://developer.apple.com/documentation/bundleresources/information-property-list/nslocalnetworkusagedescription
- Android foreground service types and background restrictions: https://developer.android.com/develop/background-work/services/fgs/service-types , https://developer.android.com/develop/background-work/services/fgs/restrictions-bg-start
- Tauri v2 security/capabilities: https://v2.tauri.app/security/capabilities/
- GNU GPL FAQ (license interaction background): https://www.gnu.org/licenses/gpl-faq.html
