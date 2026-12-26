# Veyra — Threat Model (Preliminary)

- **Status:** Phase 0 preliminary; **Accepted in principle** for Phase 1 boundaries, to be
  reviewed every phase that changes a trust boundary; **owner decision update 2026-12-25 —
  D-15 and D-22 approved, D-07 conditionally approved (Option A SQLCipher direction; NOT
  closed); controls are not yet implemented**
- **Date:** 2026-12-24 (decision update 2026-12-25)
- **Related:** [SECURITY_RESEARCH.md](SECURITY_RESEARCH.md), [ARCHITECTURE.md](ARCHITECTURE.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [STORAGE_DESIGN.md](STORAGE_DESIGN.md), [OPEN_DECISIONS.md](OPEN_DECISIONS.md), [SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md)

## 1. Scope and method

This model covers Veyra's initial architecture (centralized host + clients, local inference
sidecar, Hugging Face model ingestion, tools and permissions). It follows a lightweight
asset / actor / trust-boundary / threat enumeration. It is not a formal verification and
does not cover future components (distributed inference, Quick Invoke, Companions) beyond
noting trust-boundary requirements.

## 2. Assets

| ID | Asset | Sensitivity | Where it lives |
|---|---|---|---|
| A1 | Conversations and messages | High | Host SQLite (encryption per D-07) |
| A2 | Long-term memory and embeddings | High | Host SQLite |
| A3 | Files and clipboard content accessed by tools | High | User device |
| A4 | Device private keys, host private key, data key | Critical | OS secure storage |
| A5 | Pairing secrets and session tokens | Critical (short-lived) | Memory / secure storage |
| A6 | Hugging Face access tokens | High | Client/host SecretStore |
| A7 | Model files and model store | Medium–High (integrity critical) | Host filesystem |
| A8 | Host availability and inference capacity | Medium | Host process/GPU |
| A9 | Tool execution capability (files, shell, network, clipboard) | Critical | Host/OS |
| A10 | Audit log and permission grants | Medium–High (integrity) | Host SQLite |
| A11 | System prompts / assistant profiles (incl. voice settings) | Medium | Host SQLite |
| A12 | Runtime binaries (`llama-server`, speech engines) and dependencies | Critical (integrity) | Host filesystem / build supply chain |
| A13 | Microphone audio and voice transcripts (optional voice input) | High | Client audio buffers → host STT → conversation storage |
| A14 | Selection/confirmation state, license acceptances, download jobs | Medium–High (integrity) | Host SQLite / staging |

## 3. Actors and adversaries

| Actor | Capability | Trust |
|---|---|---|
| Host owner (local admin) | Full control of host device and data | Trusted |
| Paired client device owner | Authorized per scopes; may be malicious/compromised | Semi-trusted |
| Unpaired LAN attacker | Can sniff, spoof ARP/DNS/mDNS, connect to LAN port | Untrusted |
| Malicious model publisher | Controls GGUF/safetensors, model card, chat template, license claims | Untrusted |
| Malicious content / prompt injector | Controls text the model reads (files, web, memory, tool output) | Untrusted |
| Malicious or compromised dependency / runtime binary | Code execution at build or run time | Supply-chain risk |
| Local unprivileged process on host | Can read files permitted by OS user, connect to loopback | Partially trusted (OS boundary) |
| Physical attacker | Access to device, disk, screen | Out of app control (OS/disk encryption) |
| Network observer (ISP, Wi-Fi) | Sees outbound HF traffic, LAN traffic if not TLS | Untrusted |
| Future plugin/companion author | Supplies optional code/content | Untrusted until sandboxed/permissioned |

## 4. Trust boundaries

```mermaid
flowchart LR
    subgraph Untrusted["Untrusted / external"]
        LAN["LAN devices\n(unpaired)"]
        HF["Hugging Face / internet"]
        Content["Model files, model cards,\nchat templates, tool outputs"]
    end
    subgraph Semi["Semi-trusted"]
        Client["Paired client device"]
        Model["Model output\n(untrusted text)"]
    end
    subgraph Host["Host process (trusted code, unprivileged OS user)"]
        API["Host API\nTLS · authz · scopes"]
        Engine["Engine\npermission gate · tool loop"]
        Store["SQLite + keys"]
        Sidecar["llama-server sidecar\n(loopback, per-launch token)"]
    end
    OS["Host OS / user files / GPU"]

    LAN -->|"TB1: pairing + TLS"| API
    Client -->|"TB1: TLS + device auth"| API
    HF -->|"TB2: pinned + hash-verified"| Host
    Content -->|"TB3: untrusted input"| Sidecar
    Model -->|"TB3: untrusted output"| Engine
    Engine -->|"TB4: permission gate"| OS
    Host -->|"TB5: loopback HTTP"| Sidecar
```

| ID | Boundary | Crossing | Control |
|---|---|---|---|
| TB1 | Client ↔ Host | LAN/Wi-Fi, loopback | TLS 1.3 + pinned host cert, device keys, pairing, scopes, rate limits |
| TB2 | Host ↔ Internet (Hugging Face) | Outbound HTTPS | User-initiated only; pinned revision + SHA-256; token scoped to HF; size limits |
| TB3 | Untrusted data ↔ Engine/Sidecar | Model files, cards, templates, tool outputs, memory | Format allowlist, bounded parsing, sanitized rendering, untrusted-recall framing, no auto-execution |
| TB4 | Engine/Tools ↔ OS | File, clipboard, process, network | Deny-by-default permission gate, scoped grants, schema validation, audit, optional sandbox |
| TB5 | Host ↔ Inference sidecar | Loopback TCP | Loopback bind, per-launch bearer token, built-in tools/UI/MCP disabled, child process isolation |
| TB6 | Host data ↔ Disk | Filesystem | OS user permissions, encryption at rest (D-07), keys in secure storage, redacted logs |
| TB7 | Build/update ↔ Host binary | CI, crates, runtime binaries | Pinned deps, cargo-deny/advisories, pinned CI actions, binary hash/signature verification |

## 5. Threats and mitigations

Severity = impact if exploited (Critical/High/Medium/Low) before mitigations; residual risk
after planned Phase 1–2 controls.

### 5.1 Host–client and network threats

| ID | Threat | Vector | Impact | Mitigations | Residual |
|---|---|---|---|---|---|
| T-01 | Unauthorized client connects to host | LAN scan of open port; weak/missing auth | Critical | Loopback default; LAN opt-in; TLS; device keys; per-request scope checks; no default password | Low after controls; port is reachable on LAN when enabled |
| T-02 | Pairing hijack / MITM | Rogue mDNS/host, intercept pairing, guess short code | Critical | QR carries host SPKI + high-entropy secret; pinned TLS; SPAKE2 for short codes; 5-min single-use window; ≤5 attempts; user confirms device on host | Low–Medium (user may scan wrong QR; UI must show host name/fingerprint) |
| T-03 | Replay of captured requests/tokens | Sniffing LAN, stolen token | High | TLS 1.3; short-lived session tokens; device challenge-response; revocation | Low |
| T-04 | Malicious paired device abuses scopes | Compromised client, over-broad default scopes | High | Least-privilege default scopes; per-device revocation; host admin actions restricted to local admin; audit | Medium (paired device is semi-trusted by design) |
| T-05 | DoS against host (flood, huge bodies, many turns) | LAN client, malformed requests | Medium | Body limits, timeouts, rate limits, bounded queues, per-device quotas, cancellation | Medium |
| T-06 | mDNS information leak / spoofing | Passive sniffing, rogue responder | Low–Medium | Minimal TXT data; discovery never grants trust; pinning/QR verification | Low |
| T-07 | Accidental internet exposure | User enables port forwarding/UPnP; misconfig | High | No UPnP; LAN bind only; remote exposure not implemented; docs warn; bind display in status | Low–Medium (user-controlled network) |

### 5.2 Model supply chain and ingestion

| ID | Threat | Vector | Impact | Mitigations | Residual |
|---|---|---|---|---|---|
| T-10 | Malicious pickle weights execute code | User imports/downloads `.bin`/`.pt` | Critical | Pickle rejected by default; allowlist; clear explanation | Low (user could manually load outside Veyra) |
| T-11 | Malicious GGUF/safetensors exploits parser | Crafted model file | High | Bounded/fuzzed parser; sidecar isolation; runtime updates; no unsafe in Veyra parser | Medium (runtime C++ parser bugs remain possible) |
| T-12 | Artifact substitution/tampering | Mirror/MITM/compromised repo | High | Pinned commit SHA + publisher LFS SHA-256 verification; TLS; record provenance/`hash_source`. Missing publisher hash: compute locally, warn/require explicit acknowledgment; residual is higher for non-LFS files. | Low (publisher-hashed); Medium (locally hashed only) |
| T-13 | Malicious chat template / model metadata | Embedded Jinja, config tricks | High | Treat as untrusted; vetted templates; no server-side tools; template policy; review | Medium |
| T-14 | Model card XSS / misleading instructions | README HTML/scripts, prompt injection text | Medium | Sanitized Markdown; no scripts; treat card as data; display license/source | Low |
| T-15 | Malicious model behavior (poisoned/backdoored weights) | Model publisher | Medium–High | Cannot be fully detected; show source/license; benchmark sanity; user choice; no automatic tool execution | Medium (inherent) |
| T-16 | Hugging Face token leak | Logs, URL, wrong host | High | SecretStore; only sent to `huggingface.co`; redaction; no tokens in URLs/logs | Low |
| T-17 | License violation / gated model misuse | Missing license metadata, gated repo | Medium | Surface license; require acceptance; user policy; record source | Medium (declared metadata may be wrong) |
| T-18 | Disk/memory exhaustion via huge files | Multi-GB download/import | Medium | Size limits, disk reserve, streaming hash, memory reservation | Low–Medium |
| T-19 | Malicious `llama-server` binary | Tampered runtime download/update | Critical | Bundle/verify hashes and signatures; trusted update channel (D-04) | Depends on D-04 |

### 5.3 Assistant behavior: prompt injection, tools, data

| ID | Threat | Vector | Impact | Mitigations | Residual |
|---|---|---|---|---|---|
| T-20 | Prompt injection causes unintended tool call | File/web/tool output/memory/model card contains instructions | High | Tool calls schema-validated; permission gate; high-risk actions require explicit approval; no auto-execution; tool outputs untrusted | Medium (user may approve a misleading request; UI copy must be clear) |
| T-21 | Data exfiltration via network tool | Model calls URL tool with user data | High | Network tool not shipped by default; explicit permission + host allowlist; SSRF protections; audit | Low–Medium when network tools exist |
| T-22 | File access outside approved scope | Path traversal, symlink escape, Windows UNC/reparse | High | Canonicalization + containment; symlink policy; separate read/write/delete permissions; tests | Low |
| T-23 | Destructive file/shell action | Model proposes delete/command | Critical | No shell/write tools by default in Phase 1; explicit per-call approval for irreversible actions; argument arrays; audit; optional sandbox | Medium (user-approved destructive action can still harm) |
| T-24 | Clipboard snooping | Background clipboard reads | Medium | Explicit permission; user-initiated or visible indicator; no polling | Low |
| T-25 | Sensitive info disclosure via logs/diagnostics | Logs include prompts, tokens | High | Redaction newtypes, log policy, opt-in diagnostics, canary tests | Low |
| T-26 | Memory/context poisoning | Injected false facts persist, ASI06 | Medium | Explicit-save default; provenance; user review/edit/delete; untrusted-recall framing | Medium |
| T-27 | Unbounded consumption/loops | Model loops tool calls, huge context | Medium | Iteration/token/time budgets; bounded queues; cancellation | Low |
| T-28 | Improper output handling in clients | Model output rendered as HTML/Markdown | High | Sanitized Markdown; no raw HTML/JS; CSP in desktop WebView; no direct execution | Low |
| T-29 | System prompt leakage | User asks model to reveal instructions | Low–Medium | Prompts contain no secrets; not treated as confidential | Low |
| T-30 | Permission prompt fatigue / social engineering | Repeated prompts, confusing scope text | High | Clear specific prompts (tool, path, consequence), remember-scope only for low risk, easy revoke, rate-limit prompt spam | Medium |

### 5.4 Host, storage, OS and supply chain

| ID | Threat | Vector | Impact | Mitigations | Residual |
|---|---|---|---|---|---|
| T-40 | Local unprivileged process reads host data | Same-user malware, other apps | High | OS user permissions, encryption at rest (D-07 conditionally approved 2026-12-25: SQLCipher Option A direction; not yet implemented; current DB plaintext, no real user data), keys in secure storage (D-15 approved 2026-12-25), loopback token | Medium (same-user malware is hard to stop; currently no at-rest encryption) |
| T-41 | Stolen laptop/disk | Physical access | High | OS full-disk encryption recommended; at-rest encryption (D-07 conditionally approved Option A direction; implementation pending); keys in secure storage (D-15 approved); plaintext baseline remains until D-07 conditions close/M7-01 | Depends on user/OS; currently plaintext at rest |
| T-42 | Database corruption/malicious migration | Crash, tampered DB | Medium | Transactions, migration checksums, backups, schema version refusal | Low–Medium |
| T-43 | SQL injection | Untrusted input in queries | High | Parameterized queries only; no string-built SQL | Low |
| T-44 | Supply-chain compromise of crate/dependency | Typosquatting, malicious update, advisory | Critical | Lockfile, cargo-deny/advisories, minimal deps, review updates, pinned CI actions, SBOM; SQLCipher candidate pins `sqlcipher-src =421.0.0` via `libsqlite3-sys 0.41.0`, third-party repackaging must be re-audited on updates and licensing exception scoped to that crate/version | Medium (ecosystem-wide risk) |
| T-45 | Runtime sidecar exposed beyond loopback | Misconfiguration, runtime bug | High | Loopback bind enforced by supervisor, per-launch token passed via env/stdin/fd (never argv), verify listening sockets in tests, firewall guidance; note loopback+token is not a boundary against same-user processes | Low–Medium |
| T-46 | Orphan sidecar / crash cascade | Host crash leaves server running | Medium | Child lifecycle, kill-on-drop/job objects, startup cleanup, health checks | Low |
| T-47 | Diagnostic bundle leaks data | User shares bundle | Medium | Exclude content/keys by default; preview before export; redaction | Low |
| T-48 | Secure deletion not guaranteed | SSD wear-levelling, backups, snapshots | Medium | Document limits; delete keys so ciphertext is unrecoverable (if encrypted; D-22 approved: no central escrow/backdoor, separate data/host/device/backup keys); UI copy; backups outside Veyra remain | Medium (inherent; encryption not implemented yet) |
| T-49 | Future companion/plugin abuses privileges | Untrusted extension code | High | Out-of-process, signed manifests, capabilities, permission gate, no engine access | Not applicable until Phase 5 |
| T-50 | Distributed/hybrid inference trust confusion (future) | Rogue worker/host | High | Not implemented; future design must authenticate hosts/workers and bind scopes | Out of scope now |

### 5.5 Model selection, onboarding and voice threats (addendum)

| ID | Threat | Vector | Impact | Mitigations | Residual |
|---|---|---|---|---|---|
| T-51 | Malicious or incompatible voice model/engine | Crafted STT/TTS model, GPL/abandoned engine dependency | High | Same allowlist/pinned revision/SHA-256/bounded metadata as LLM models; engine license review; no GPL in-process linking without ADR; runtime isolation | Medium (engine parser bugs remain) |
| T-52 | Voice privacy breach: raw audio retained, logged, or background listening | Mic left on, debug logs include audio, retention default on, background service | High | Mic permission only when used; no background listening in Phase 2; visible indicator where OS provides; raw audio discarded after transcription by default; `retain_audio` explicit opt-in; audio excluded from logs/diagnostics | Low–Medium (OS/other apps may observe mic) |
| T-53 | Download/validation bypass via API or manual mode | Client calls download endpoint without confirmation; manual mode skips checks; auto-download | High | Downloader accepts only confirmed `InstallPlan`; `models.manage` scope required for confirm/download; same validation pipeline for both modes; no "install anyway" that skips security/integrity; tests | Low |
| T-54 | Malicious model card/metadata manipulates recommendation or injects prompts | Inflated claims, prompt-injection text in README/card, fake license/provenance | Medium–High | Treat metadata/cards as untrusted data; sanitized Markdown; quality evidence with provenance; card text never executed; license/provenance warnings; user confirmation | Medium |
| T-55 | Resource exhaustion from concurrent LLM+STT+TTS or huge downloads | Voice enabled with large models; oversized artifacts; many parallel downloads | Medium | Profile resource plan includes optional STT/TTS; preflight disk/memory; bounded downloads; load-on-demand; memory reservations; OOM recovery | Low–Medium |
| T-56 | Voice transcript leakage | Transcripts stored/logged like text; audio exported unintentionally | High | Transcripts follow conversation storage/encryption/export rules; audio excluded from export/logs by default; redaction tests; explicit retention | Low–Medium |
| T-57 | Download resume/integrity tampering or partial registration | Manipulated `.part` file/validator; crash mid-install | High | Pinned revision + expected size + SHA-256/LFS OID verification after resume (ETag only an optimization); staging path containment; atomic registration only after verification; no auto-retry on hash mismatch; redirect Authorization stripping | Low |
| T-58 | Selection UI accessibility/social engineering: confusing rating or confirmation | Misleading "Best match", dark-pattern confirm, swipe-only on mobile | Medium | Relative ratings + reasons/confidence; explicit confirm with model/license/size/estimates; accessible list view and keyboard/arrow alternatives; no pre-checked license acceptance | Low–Medium |
| T-59 | Local-process loopback abuse of admin endpoints | Any local process/user connects to 127.0.0.1 and calls pairing start, delete-all, host.admin, local import or security-sensitive settings | High | Explicit local-admin authentication (D-21: OS-user-bound credential/peer cred/named-pipe ACL), never loopback alone; negative tests for non-admin loopback refusal; threat-modeled local-process actor; D-22 local-admin reset must require local-admin authentication | Low–Medium (same-user malware remains OS-level risk) |
| T-60 | QR/pairing-secret exposure or over-broad pairing scopes | Shoulder-surf/screenshot of QR during 5-min window; device granted too many scopes | Medium | Single-use short-lived local-admin-gated window; host-side confirmation; QR not logged; scope selection at pairing with least-privilege defaults; audit | Low |
| T-61 | Host/device key loss, keychain wipe, key compromise or certificate expiry | OS keychain reset, disk reinstall, lost device, rotation not implemented | High | **D-22 approved 2026-12-25:** no central escrow/undocumented backdoor; host key mismatch fails closed; explicit local-admin reset creates a new key, HostId and SPKI; paired devices revoked and must re-pair; optional user-controlled encrypted identity backup future; keep data/host/device/backup keys separate; distinguish data restoration from host identity restoration; implementation/tests pending M6/M7 | Medium (loss can force re-pair; encrypted data may be unrecoverable; implementation pending) |
| T-62 | Local import path abuse / arbitrary host file read | Remote `models.manage` client asks host to import an arbitrary local path | High | Local-path import restricted to local admin or configured import directory; remote clients upload to staging only; canonicalize/contain paths; audit; tests | Low |

### Owner decision update (2026-12-25)

- **D-07 conditionally approved (NOT closed; ADR-0011 Proposed):** SQLCipher Community
  Edition via `rusqlite` `bundled-sqlcipher` + file-level XChaCha20-Poly1305 for future
  retained audio/attachments + separate `VYRARCH1` archive. No dependency/feature or
  encryption implementation exists; the provisional baseline is plaintext at rest and schema
  v1 is unfrozen. Licensing verification is recorded at candidate level (notices/verbatim
  texts in `THIRD_PARTY_NOTICES.md`/`licenses/`, narrow `deny.toml` exception for
  `sqlcipher-src =421.0.0`), while key-check/hardening design, actual activation/lockfile
  pin, cargo-deny verification, Windows/macOS builds and M7-06 native evidence remain.
- **D-15 approved — M1-06 secret-storage implementation complete with conditions
  (2026-12-25):** OS secure storage primary (Windows Credential Manager local persistence,
  macOS login Keychain, Linux Secret Service with UTF-8 hex secret encoding); explicit
  `VYRSMET1`/`VYRKEY01` Argon2id + XChaCha20-Poly1305 wrapped fallback in an owner-only
  directory outside DB (Linux/macOS); production fails closed without an approved key source;
  no plaintext or development unencrypted mode exists; pairing secrets remain memory-only.
  Conditions: Windows file fallback disabled/fail-closed pending ACL/reparse-point hardening;
  macOS extended ACLs are not inspected by POSIX mode checks; native Windows/macOS keychain
  evidence remains; M6-02 owns unlock UX/passphrase strength; D-22 reset/recovery remains
  M6/M7.
- **D-22 approved (implementation pending):** no central escrow/undocumented backdoor;
  host key mismatch fails closed; local-admin reset creates new key/HostId/SPKI, revokes
  paired devices and requires re-pairing; optional user-controlled encrypted identity backup
  future; separate data/host/device/backup keys; data restoration distinct from host
  identity restoration.
- **Residual risks not yet closed:** current plaintext DB (no real user data allowed),
  SQLCipher licensing/notice/supply-chain obligations and cross-platform builds, key-check
  and hardening defaults (`cipher_memory_security`, extension-loading disablement, SQLCipher
  stderr handling), same-user malware (T-40), backup staging plaintext exposure, key loss
  and recovery UX (T-61), local-admin authentication (D-21 still open; D-22 reset depends on
  it), secure deletion limits (T-48), and M1-06 conditions (Windows file-fallback ACL
  hardening, macOS extended-ACL checks, native Windows/macOS keychain evidence, M6-02
  passphrase/unlock UX; Linux Secret Service is session-bound; `VYRKEY01` rollback is not
  cryptographically prevented; cached/swap memory and KDF-internal copies are outside the
  application's zeroization guarantee). See
  [SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md) and
  [PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md).

## 6. Security assumptions (must hold for the model)

1. The host OS user account is not compromised by malware running with the same privileges.
2. OS secure storage (Keychain/Keystore/Credential Manager/Secret Service) protects keys as
   documented. **D-15 approved 2026-12-25; M1-06 implementation complete with conditions:**
   where unavailable (Linux/macOS), the versioned `VYRSMET1`/`VYRKEY01` Argon2id +
   XChaCha20-Poly1305 wrapped owner-only directory fallback is used; production storage fails
   closed with no approved key source; no plaintext or development unencrypted mode exists.
   Windows file fallback is fail-closed pending ACL hardening; macOS extended ACL verification
   and native Windows/macOS runtime evidence remain conditions. Linux Secret Service protects
   at the user session/keyring boundary (not per-app isolation); same-user malware remains
   T-40 residual risk, and `VYRKEY01` rollback cannot be prevented cryptographically.
3. The user verifies pairing prompts/QR codes from the real host; the host screen is trusted
   during pairing.
4. The `llama-server` binary and Veyra binaries come from trusted, integrity-verified sources.
5. Model files are untrusted data; the runtime is expected to be memory-safe against
   malformed input but is isolated as if it were not.
6. TLS 1.3 and vetted Rust cryptography crates are not broken.
7. Physical security and full-disk encryption are the user's responsibility.
8. Hugging Face metadata (license, gating) is what the publisher declares; Veyra does not
   verify legal accuracy.
9. Users read permission prompts; Veyra reduces fatigue but cannot prevent a user from
   approving a harmful action.
10. Local network infrastructure (router, Wi-Fi) is not actively hostile beyond what TLS and
    pinning defend against.

## 7. Out of scope (for this preliminary model)

- Nation-state adversaries with endpoint compromise.
- Side-channel attacks on CPUs/GPUs (e.g. model extraction via timing/power).
- Malicious OS/hypervisor/firmware.
- Formal verification of cryptography.
- Distributed inference, Quick Invoke, Companions threat modeling (to be added with their
  designs; boundaries reserved).
- Enterprise multi-user/multi-tenant threats.

## 8. Review triggers

Update this threat model whenever a phase:

- adds a network listener, transport or pairing change;
- adds or changes a tool, permission scope or sandbox;
- adds model ingestion, download, recommendation/selection/onboarding or runtime distribution;
- adds voice input/output, microphone capture, STT/TTS engines or audio retention;
- adds storage of new sensitive data or changes encryption;
- adds a mobile platform integration or background capability;
- introduces plugins, companions, distributed inference or Pro components.

Each review records what changed, new threats, residual risk and owner sign-off.
