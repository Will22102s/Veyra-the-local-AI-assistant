# Veyra — UX, UI and System Design Principles

- **Work package:** WP-UX1 — UX, UI and system design direction (documentation-only planning)
- **Date:** 2026-12-30
- **Status:** **Documentation-only planning direction.** This document establishes
  cross-platform UX/UI and frontend/backend interaction principles and future quality
  expectations for Veyra. It does **not** authorize implementation, resolve D-08, select a
  frontend framework, change the host/client architecture, alter Phase 1 scope or milestone
  authorization, or commit any future phase to delivery. Proposed concepts remain future
  ideas requiring owner approval and their existing gates.
- **Inspiration:** synthesized from six previously reviewed UX/UI and system-design
  reference videos, applying only concepts compatible with Veyra's local-first,
  privacy-conscious, host-authoritative architecture.
- **Related:** [ROADMAP.md](ROADMAP.md), [ARCHITECTURE.md](ARCHITECTURE.md),
  [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [SECURITY_RESEARCH.md](SECURITY_RESEARCH.md),
  [THREAT_MODEL.md](THREAT_MODEL.md), [OPEN_DECISIONS.md](OPEN_DECISIONS.md),
  [SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md), [ADR_INDEX.md](ADR_INDEX.md)

---

## A. Design philosophy

Veyra's interface should make local-first AI feel calm, trustworthy and understandable
without hiding the system's real boundaries. The product is:

- **Local-first and privacy-conscious.** Essential assistant functionality works without a
  Veyra-operated cloud service or user account. The UI must not imply cloud processing,
  silent upload, telemetry or remote account dependence that does not exist. The only
  default outbound network access is user-initiated model discovery/download from an
  explicitly configured model source.
- **Simple by default, technically deep when needed.** Common tasks use plain language,
  sensible defaults and minimal ceremony. Advanced controls (model details, hardware and
  resource estimates, runtime status, storage, permissions, diagnostics and provenance)
  remain discoverable without crowding primary flows.
- **Consistent with established operating-system interaction patterns.** Use familiar
  platform conventions for windows, menus, focus, keyboard shortcuts, notifications,
  permissions, file pickers and back/navigation behavior where they do not conflict with
  Veyra's security model. Cross-platform consistency means consistent concepts and
  terminology, not identical pixels on every OS.
- **Accessible across supported platforms and input methods.** Accessibility is a baseline,
  not a polish step: keyboard operation, screen readers, visible focus, sufficient contrast,
  scalable text, reduced motion, localization, right-to-left layouts, touch, pointer and
  assistive input must be considered in design and future verification.
- **User-controlled, predictable and reversible wherever practical.** Destructive or
  consequential actions require clear intent, scoped confirmation and honest consequences.
  Where an action cannot be reversed (for example, irreversible deletion or key reset), say
  so explicitly and never imply recoverability that does not exist.
- **Honest about system state, task progress, errors and limitations.** Show what is known,
  estimated, unavailable or blocked. Do not fabricate progress, hide uncertainty, claim
  privacy or security guarantees the architecture cannot enforce, or present planned
  behavior as implemented.

These principles apply to future desktop, mobile and companion surfaces and to any CLI/UI
presentation of host behavior. They do not override accepted ADRs; if a document and an ADR
conflict, the ADR wins until the document is corrected.

---

## B. UX laws and their practical application

The following laws are heuristics, not universal rules. Apply them in service of clarity,
accessibility and task efficiency. Where a law conflicts with accessibility, security,
honesty or platform conventions, those requirements take priority.

| # | Principle | Practical application to Veyra | Limitations / when not to apply mechanically |
|---|---|---|---|
| 1 | **Jakob's Law** | Users bring expectations from Windows, macOS, Linux, Android and iOS. Reuse familiar patterns for navigation, dialogs, menus, file selection, permission prompts, search and settings. Keep Veyra-specific concepts (host, workspace, model identity, installation, assistant profile, runtime) consistently named and explained. | Do not copy platform patterns that conflict with local-first/privacy requirements or Veyra's host-authoritative security model (for example, implicit cloud sync or opaque background uploads). Consistency must not preserve a bad or inaccessible convention. |
| 2 | **Aesthetic-Usability Effect** | A calm, coherent visual system (typography, spacing, restrained color, clear hierarchy) can make Veyra feel trustworthy and reduce perceived friction. Use visual polish to support comprehension, not to mask missing states or unsafe defaults. | Attractive presentation can make users overlook weak security, unclear errors or missing controls. Never rely on aesthetics to compensate for ambiguous permissions, hidden state or inaccessible interaction; validate usability with real tasks and assistive technology. |
| 3 | **Hick's Law** | Reduce decision time by grouping choices, recommending sensible defaults, progressive disclosure and clear primary actions. Model selection, profiles, permissions and settings should present the most common path first and advanced options on demand. | Choice count is not the only driver of difficulty; wording, expertise, risk and context matter. Do not hide necessary choices or force defaults on users who need control. Destructive or security-relevant choices must not be made too easy. |
| 4 | **Miller's Law** | Chunk information into meaningful groups (for example, model identity vs installation vs display name; permission scope vs consequence; progress vs error recovery) and avoid overwhelming a single view with unrelated details. | **Miller's Law is not a universal hard limit on visible items.** The "7 ± 2" heuristic is not a rule for menu length, list density or information architecture. Use grouping, search, filtering and hierarchy according to task needs; do not hide or arbitrarily truncate content to satisfy a number. |
| 5 | **Fitts's Law** | Make primary targets large enough and near relevant context; place frequent actions consistently; support keyboard activation, focus traversal and touch target sizing. In mobile layouts, keep destructive and primary actions separated to reduce mis-taps. | Target size and distance trade off with screen space, accessibility and accidental activation. Do not enlarge controls at the expense of dense technical tables, screen-reader clarity or mobile reachability; do not use tiny targets for secondary actions. |
| 6 | **Doherty Threshold** | Keep interaction responsive. Provide immediate local feedback for input, show clear busy/disabled states, and use background progress for longer operations so users do not wait on blocked UI. Optimize perceived and actual responsiveness where practical. | Do not fake instant completion or optimistic success for security-sensitive or persistent actions. Never show success before the host confirms an operation; avoid spinners that conceal long blocking work or prevent cancellation. |
| 7 | **Von Restorff Effect** | Use one clear visual emphasis for the primary action, active state, warning or error. Distinct styling for destructive actions, permission requests, blocked states and model-installation status helps users notice what matters. | Overuse of emphasis makes everything compete and reduces accessibility (especially for color-vision differences). Never rely on color alone; preserve semantic labels, icons/text and screen-reader announcements. Decorative emphasis must not outrank task efficiency. |
| 8 | **Serial-Position Effect** | Place the most important items at the start or end of lists, onboarding steps and navigation groups; keep stable ordering for models, devices, conversations and settings. Put critical warnings and final confirmations where they are not lost in the middle. | Users scan by meaning, search and context, not only position. Do not bury necessary options or reorder lists unpredictably; keep ordering predictable and sortable/filterable where lists are long. |
| 9 | **Peak-End Rule** | Design important moments — onboarding completion, model installation, first successful conversation, permission decisions, error recovery and deletion — to end clearly and honestly. A clear confirmation, next step or recovery path matters more than decorative flourish. | Users remember the whole experience, not only peaks and endings. Do not optimize a satisfying ending at the cost of hiding failures, incomplete cleanup or unresolved warnings; negative events need honest, actionable closure. |
| 10 | **Goal-Gradient Effect** | Show meaningful progress toward a user goal (for example, model download/verification, onboarding steps, backup/export, import checks) with accurate stages and remaining work. Make the next step obvious. | Never fabricate or accelerate progress indicators. Progress may be indeterminate when the backend cannot report it; show truthful stage labels instead of a fake percentage. Do not pressure users with manipulative streak or completion mechanics. |
| 11 | **Zeigarnik Effect** | Surface unfinished tasks and interrupted operations clearly (pending download, incomplete verification, revoked permission, disconnected host) and offer resume, retry, cancel or cleanup. Keep reminders helpful and user-controlled. | Do not create anxiety, nagging notifications or dark-pattern urgency. Unfinished-task indicators must be dismissible or resolvable and must not expose sensitive content on lock screens or shared surfaces. |
| 12 | **Tesler's Law** | Accept that some complexity is irreducible (model compatibility, hardware limits, permissions, encryption, device pairing). Absorb necessary complexity in the host/backend and clear defaults where safe, while exposing meaningful controls and explanations when users need them. | Do not hide irreducible complexity in ways that mislead users about risk, cost, storage, privacy or recoverability. Never move complexity into unsafe defaults or frontend-only validation; security and consent cannot be simplified away. |
| 13 | **Postel's Law** | Be liberal in what you accept from users where safe (flexible input formatting, forgiving search, clear validation guidance) and conservative in what the system emits/accepts across trust boundaries. | **Postel's Law must never weaken protocol validation, typed contracts or security checks.** Do not accept malformed pairing messages, unknown security-relevant fields, unsafe paths, invalid model manifests or ambiguous permission requests. Compatibility tolerance applies to user-facing input ergonomics, not to wire/security contracts. |
| 14 | **Law of Proximity** | Group related controls and information spatially: model identity with its installation/status, permission scope with its consequence, progress with cancel/retry, workspace selector with workspace context. Visual grouping should match the underlying data and action model. | Grouping can hide important cross-group relationships or create false associations. Keep global context (active host, workspace, device, profile) visible where it affects actions; do not group unrelated controls merely for visual neatness. |
| 15 | **Cognitive Load** | Reduce extraneous load through clear language, progressive disclosure, consistent terminology, sensible defaults, saved context and recognizable state. Show only what is needed for the current decision while keeping deeper detail available. | Some tasks require careful attention (permissions, encryption, deletion, key reset, model licensing). Do not reduce load by omitting consequences, uncertainty or required choices; support users with explanations and review steps instead of hiding risk. |

**Priority rule:** accessibility, task efficiency, security and honest state reporting take
priority over decorative effects or engagement metrics. Motion and visual emphasis should
serve comprehension and feedback, not distract or delay.

---

## C. Motion and microinteraction system

Motion is a communication tool. It should clarify state changes, spatial relationships,
progress and causality, and it should remain calm, fast and interruptible. Animation must
not unnecessarily delay interaction, consume excessive resources, obscure important
information, or substitute for clear text/state labels.

### C.1 Button and toggle feedback

- Provide immediate visual and, where appropriate, haptic/audible feedback for activation,
  focus, pressed, disabled, loading and success/error states.
- Use short, consistent transitions (typically brief opacity/color/transform changes) that
  do not block the next action.
- Toggles must reflect the authoritative state after host confirmation; do not leave a
  toggle visually "on" while the operation failed or is still pending without a clear
  pending/error state.
- Destructive actions should use clear labeling and confirmation patterns rather than
  relying on animation alone to signal danger.

### C.2 Loading and asynchronous operations

- Distinguish immediate local actions from host/network-bound operations. Show a local
  busy indicator quickly, then truthful operation state (queued, running, waiting for
  permission, waiting for host, retrying, blocked).
- Prefer skeleton/placeholder or inline progress over blocking full-screen overlays for
  non-modal work. Keep navigation and cancellation available where safe.
- Indeterminate progress is acceptable when the backend cannot provide meaningful
  measurement; label stages honestly rather than inventing percentages.
- Avoid layout jumps and duplicate loading indicators for the same operation.

### C.3 Progress, completion, cancellation and errors

- Show progress per meaningful stage (for example, download, hash verification, model
  registration, export, delete) with clear completion criteria.
- Completion feedback should confirm what actually happened, where relevant artifacts live,
  and any warnings or cleanup still required.
- Cancellation must be discoverable during long-running work, should request cancellation
  through the backend, and must show the real resulting state (cancelled, partially cleaned
  up, needs retry) without claiming cleanup that did not occur.
- Errors should be actionable: what failed, what state remains, what the user can do next,
  and whether retry/recovery is safe. Do not expose secrets, tokens, internal paths or
  sensitive diagnostics in user-facing errors.
- Success animation must never precede authoritative confirmation. Failure states must
  remain visible until acknowledged or resolved.

### C.4 Menus, contextual actions and navigation transitions

- Use familiar menu/context-menu behavior, keyboard navigation, focus management and
  escape/cancel conventions per platform.
- Navigation transitions should preserve orientation (where the user came from, what changed)
  and must not animate away error/consent information before it is readable.
- Contextual actions must make scope explicit (which model, device, workspace, conversation
  or selection they affect) and disable or explain actions that are unavailable.
- Back navigation during long-running work must not silently abandon or duplicate the task;
  see the resilience matrix in section F.

### C.5 Minimize, restore and window-state transitions

- Preserve user context (active workspace, conversation, scroll position where safe, open
  dialogs with unsaved input) across minimize/restore, window resize and reasonable restart
  scenarios, without persisting secrets in insecure locations.
- Restoring a window must not replay destructive actions, duplicate submissions or reveal
  content from another workspace/device.
- Window-state animations should be quick and platform-appropriate; avoid expensive
  transparency/blur or continuous animation that degrades low-end devices or battery life.
- Mobile equivalents (app background/foreground, rotation, split-screen/foldable posture)
  follow the same state-preservation and isolation rules.

### C.6 Reduced-motion preferences

- Respect the platform's reduced-motion setting and an in-app preference where appropriate.
- Under reduced motion, replace non-essential movement with instant state changes,
  cross-fades or static progress indicators; preserve essential feedback and never hide
  state changes solely in animation.
- Do not autoplay continuous or decorative animation by default. Provide visibility and
  animation controls for future companion presentations (Phase 5 planning only).

---

## D. Frontend/backend interaction principles

This section defines the boundary between future frontend surfaces and the Veyra host. It
does not select a frontend framework, change existing ADRs, or alter the host/client
architecture.

- **Frontend presents and expresses intent; host is authoritative.** The frontend renders
  state, collects input and expresses user intent. The host remains authoritative for
  permissions, authentication, authorization, validation, persistence and sensitive
  operations.
- **Frontend-only checks are never security enforcement.** Disabling a button, hiding a
  control, filtering a list or validating a form client-side improves usability only. The
  host must independently enforce every permission, scope, ownership and validation rule.
- **Explicit, typed contracts.** Frontend/backend interactions use explicit, versioned,
  typed contracts (for example protocol DTOs/events/errors defined by Veyra) rather than
  ad hoc stringly payloads or implicit shared state. Unknown fields and compatibility rules
  must follow the protocol/security contracts, not Postel-style leniency.
- **Long-running operations.** Operations such as downloads, imports, verification,
  exports, backups, model deletion, indexing or streaming turns expose meaningful progress
  and support cancellation, retry or recovery where appropriate. The UI must represent
  pending, running, cancelling, cancelled, failed, partially completed and completed states
  honestly.
- **Idempotency and duplicate prevention.** Mutating actions use suitable idempotency
  mechanisms (for example request/operation identifiers or host-enforced deduplication) so
  double-clicks, retries, reconnects or repeated submissions do not create duplicate
  downloads, messages, imports, deletions or permission grants. UI disabling is helpful but
  not a substitute for backend idempotency.
- **Actionable errors without sensitive disclosure.** Errors expose a stable error
  identity/code and user-safe explanation with recovery guidance. Do not leak secrets,
  pairing codes, tokens, full private paths, model contents or sensitive internal details
  in UI errors, logs or diagnostics.
- **Workspace, host and device boundaries are backend-enforced.** The authoritative backend
  enforces which workspace, host and device a request targets, which data is visible and
  which actions are allowed. The frontend must display the active context clearly and must
  not rely on visual separation as an isolation control.
- **Workspace switching is atomic and isolated.** Switching workspaces must not accidentally
  expose another workspace's data or context. Clear or re-scope cached view state, cancel or
  detach stale subscriptions/streams, avoid cross-workspace optimistic updates, and require
  the backend to reject requests whose workspace/device context does not match.
- **Reconnection and resume are explicit.** After host unavailability, sleep, network
  interruption or app restart, the frontend must not assume stale state is current. It
  should re-establish authoritative state, resume streams with defined resume semantics
  where supported, and show offline/reconnecting/blocked status honestly.
- **No implicit cloud/account dependency.** Frontend flows must not assume SaaS login,
  remote profile sync, public uploads, cloud analytics or payment flows; these are outside
  the current product direction.

---

## E. Security and resilience requirements

These are future UX/security quality requirements for interfaces and interaction flows.
They supplement, and do not replace, the [THREAT_MODEL.md](THREAT_MODEL.md),
[SECURITY_RESEARCH.md](SECURITY_RESEARCH.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md)
and existing decisions/gates. D-06, D-07, D-21, D-11 and all other decision states remain
unchanged.

- **Secret handling.** Never place credentials, tokens, pairing secrets, private keys,
  passphrases or wrapped-key material in source code, frontend bundles, static assets,
  analytics, URLs, clipboard defaults, logs, crash reports or Git history. Secret inputs use
  protected fields, avoid accidental display/copy where practical, and are cleared/zeroized
  according to the approved secret-storage design and existing D-15/D-22 boundaries.
- **Host-authoritative authorization and permission enforcement.** Every permission check,
  scope decision, cancellation authority and sensitive operation is enforced by the host.
  Frontend permission state is presentational and must be refreshable from authoritative
  backend state. Permission denial, expiry, revocation and origin/device mismatch must be
  surfaced clearly and must fail closed where required.
- **Workspace and device isolation.** Workspace, host and device identity must be explicit
  in requests and UI context. Data, caches, streams, notifications and diagnostics must not
  bleed across workspaces or devices. Pairing and device scopes remain backend-enforced;
  local administrator boundaries are not weakened by UI convenience.
- **Pairing abuse resistance and local administrator boundaries.** Pairing flows must show
  clear confirmation/verification context, resist blind approval and repeated guessing
  abuse, avoid secret exposure in logs/UI history, and respect the open D-06/D-21 and WP-R3C
  conditions. Local-admin operations must not become unauthenticated because they are
  loopback or visually local; loopback is not authentication. Host key mismatch fails closed
  and reset/re-pair consequences are stated honestly (D-22 approved policy; implementation
  remains M6/M7).
- **Model import, file-path and attachment validation.** UI file pickers and drag/drop are
  convenience inputs, not trust. The host validates model formats/allowlists (no pickle),
  paths, symlinks/reparse points, file types, sizes, manifests, hashes, provenance and
  licenses. Attachments and imported files are untrusted; never execute or auto-open them,
  and never expose arbitrary local paths to a model/tool without the permission and
  validation boundary.
- **Dependency and obsolete-endpoint review.** Frontend dependencies, bundled assets and
  host-facing endpoints must be inventoried, pinned and reviewed for advisories, license
  compatibility and maintenance. Remove obsolete/unused endpoints and libraries rather than
  keeping broad compatibility shims that widen attack surface. Supply-chain checks and
  notices remain part of release verification.
- **Safe activity and diagnostic logging.** Logs and diagnostics must be useful for
  debugging without recording secrets, full private content, pairing material or sensitive
  paths. Provide redaction and explicit local-only diagnostic export where future
  implementation calls for it; no automatic upload or telemetry by default.
- **AI prompt-injection and tool-authorization boundaries.** Model output is untrusted
  input. UI must not present model-generated instructions as trusted system authority.
  Tool calls and consequential actions are deny-by-default and require explicit, scoped
  user permission; prompt injection is mitigated at the tool/permission boundary, never by
  trusting the model. Preview and confirmation before consequential file/system actions is
  required where applicable.
- **Backup, deletion and recovery behavior.** Backup/export, deletion and recovery flows
  must be explicit about scope, encryption/passphrase responsibility, what is included and
  what is not recoverable. Deletion confirmations must not imply backup availability that
  does not exist; restore must validate schema/integrity and respect key/identity
  distinctions (data restoration vs host identity restoration). D-07 remains conditionally
  approved but not closed; schema v1 remains unfrozen and no SQLCipher activation or real
  user data is authorized.
- **Offline operation, interruption, restart and reconnection.** Local-first means core
  functionality works without a Veyra cloud service. Interfaces must handle host
  unavailability, offline mode, sleep/wake, app restart, interrupted downloads/imports,
  cancelled operations and reconnection without duplicate actions, silent data loss or
  stale success claims. Recovery paths must be explicit and testable.
- **No unrelated SaaS patterns.** Do not introduce SaaS login, public uploads, cloud
  analytics, engagement tracking, payment flows, social feeds or other patterns from the
  reference material that conflict with Veyra's local-first direction.

---

## F. UX resilience test matrix

The following matrix defines **future quality expectations** for desktop and mobile
surfaces. It is not implementation authorization and does not create new milestone
commitments. Actual test tooling, automation and acceptance thresholds require future
owner-approved work packages.

| Scenario | Desktop applicability | Mobile applicability | Future quality expectation |
|---|---|---|---|
| **Back navigation during long-running tasks** | High — multi-step onboarding, downloads, imports, exports, settings, chat. | High — onboarding, selection, downloads, chat, settings. | Back/cancel does not silently abandon, duplicate or corrupt a task; user sees whether the task continues, is cancelled or needs cleanup; returning restores truthful state. |
| **Duplicate submissions and repeated actions** | High — clicks, Enter key, retries, reconnects, multiple windows. | High — double taps, background/foreground, retries. | Host idempotency prevents duplicate downloads, messages, imports, deletions, permission grants or pairing attempts; UI shows one authoritative outcome. |
| **Host unavailable, offline operation and reconnect** | High — host stopped, sleep/wake, LAN loss, loopback/service restart. | High — Wi-Fi/cellular changes, backgrounding, host asleep. | Core local-first behavior remains usable where designed; offline/reconnecting/blocked states are explicit; reconnect refreshes authoritative state and resumes safely without stale success. |
| **Application restart and task recovery** | High — crash/restart during download, import, export, chat or settings change. | High — OS kills/background termination during tasks. | In-progress work either resumes safely or reports honest incomplete/needs-retry state; no duplicate side effects; sensitive state is not persisted insecurely. |
| **Permission denial and permission revocation** | High — tools, file/system actions, model access, device scopes. | High — OS permissions, tool actions, device scopes. | Denial/revocation is clear and actionable; host enforces fail-closed behavior; pending requests/cancellations reflect revocation; UI does not keep showing stale granted state. |
| **Large text, dark mode and accessibility settings** | High — OS scaling, high contrast, dark/light themes, reduced transparency. | High — font scaling, dark mode, contrast, screen magnification. | Layouts reflow without clipped controls or lost information; contrast/focus remain usable; state is not conveyed by color alone; all required actions remain reachable. |
| **Window resizing, keyboard navigation and screen-reader behavior** | High — narrow/small windows, split view, keyboard-only, screen readers. | Partial/medium — external keyboards, tablet split view; screen readers high. | Focus order is logical; keyboard reaches all actions; dialogs trap/restore focus correctly; screen readers receive names, roles, states and error/status announcements; resizing preserves context. |
| **Reduced-motion preference** | High — OS reduced motion, in-app preference. | High — OS reduce motion. | Non-essential motion is removed or simplified; progress/state remains clear; no continuous decorative animation; no interaction delay or obscured content. |
| **Localization and right-to-left layouts** | High — translated UI, long strings, RTL locales. | High — translated UI, RTL locales. | Text expands without truncating critical actions; layout mirrors correctly for RTL; dates/numbers/units localize sensibly; icons/directional controls remain understandable. |
| **Rotation and foldable-device layouts** | Low/not typical (window resize/split view applies instead). | High — phone rotation, tablets, foldables/posture changes. | State and task context survive rotation/posture changes; controls remain reachable and readable; camera cutouts/hinges do not hide critical content; no duplicate submissions. |
| **Low storage and interrupted model/file imports** | High — disk full, removed drive, interrupted copy/download. | High — low storage, background interruption, file-provider changes. | Preflight/warnings are honest; failures show remaining state and cleanup/recovery options; partial files are validated/cleaned safely; no false completion; no silent data loss. |
| **Workspace switching and isolation** | High — multiple workspaces/hosts/devices/windows. | High — multiple workspaces/hosts/devices. | Active workspace/host/device context is unmistakable; backend rejects mismatched context; no data, stream, cache, notification or optimistic update leaks across workspaces/devices. |

These scenarios should inform future design reviews, manual test scripts, automated tests
and security/resilience regression checks when the relevant surfaces are authorized. They
are cross-phase quality expectations, not active implementation commitments.

---

## G. Governance and future status

- **Documentation-only.** WP-UX1 creates planning direction only. No source code, tests,
  dependencies, Cargo files, CI workflows, security configurations, storage/inference/
  pairing/authentication implementation or ADRs were changed.
- **Decisions unchanged.** D-08 remains unresolved; no UI framework is selected or
  prescribed. D-06, D-07, D-21, D-11 and all other decision states are unchanged. No
  Free/Pro boundary change is proposed.
- **Phases unchanged.** No new roadmap phase is created. Phase 1 scope, status and
  milestone authorization are unchanged. Phase 2, Phase 3 and Phase 5 planning additions in
  [ROADMAP.md](ROADMAP.md) are future ideas requiring owner approval and their existing
  entry conditions; they are not active milestone commitments.
- **Architecture preserved.** The host remains authoritative for permissions,
  authentication, validation and sensitive operations; the existing host/client
  architecture and ADRs remain authoritative.
- **Cross-phase quality direction.** Progressive UX, accessibility, clear state feedback and
  security/resilience regression testing are recorded in [ROADMAP.md](ROADMAP.md) as
  cross-phase quality expectations, aligned with this document and the
  [SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md).
