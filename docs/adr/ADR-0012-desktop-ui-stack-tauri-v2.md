# ADR-0012 — Desktop UI Stack: Tauri v2

- **Status:** Proposed — requires owner approval (D-08); Phase 2 decision
- **Date:** 2026-12-24
- **Deciders:** Project owner
- **Related:** [CROSS_PLATFORM_RESEARCH.md](../CROSS_PLATFORM_RESEARCH.md), [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md), [ARCHITECTURE.md](../ARCHITECTURE.md)

## Context

Phase 2 needs a desktop client on Windows, Linux and macOS that uses the Rust `veyra-client`
SDK, supports a modern UI, system WebViews, tray/menu-bar lifecycle, notifications, global
shortcuts, permission prompts and secure IPC. Mobile will use native Swift/Kotlin shells with
UniFFI regardless of the desktop choice.

## Proposed decision

Use **Tauri v2** for the desktop client (`apps/veyra-desktop`):

- Rust backend embedding `veyra-client` (and optionally hosting in single-device mode per
  D-12); frontend built with a web framework and rendered in the system WebView (WebView2 on
  Windows 11, WebKitGTK on Linux, WKWebView on macOS).
- Capability-scoped Tauri permissions; minimal exposed commands; no arbitrary shell/FS
  permissions to the WebView; CSP; sanitized rendering of model output.
- Official plugins where appropriate (global-shortcut, notification, single-instance,
  autostart, dialog, clipboard, SQL/store for UI cache only) with explicit capabilities.
- Native platform code in the Tauri Rust backend where plugins are insufficient.

## Alternatives considered

- Native Rust UI toolkit (egui/Slint/iced/Qt) — viable; different accessibility/WebView/
  plugin trade-offs; less flexible for rich UI and animations (Companions future) than web UI.
- Electron/other bundled web runtime — rejected: heavy memory/bundle footprint, duplicate
  runtime, weaker local-first positioning.
- Platform-native UIs (three codebases) — rejected for Phase 2 cost; mobile shells are native
  because OS integration demands it.

## Consequences

- Positive: Rust backend reuse, small bundles, system WebView, capability security model,
  existing plugins, shared frontend skills.
- Negative: WebView differences (WebKitGTK quirks, WebView2 updates), Linux WebKitGTK
  packaging dependencies, Tauri plugin maturity/version requirements (Rust ≥1.94 per docs on
  2026-12-24), mobile Tauri not used for deep OS integrations.
- A Phase 2 spike must validate WebView behavior, packaging and shortcut/notification plugins
  on all three OSes before UI implementation.

## Compliance

Tauri capabilities are allowlisted per window; no `shell:allow-execute`/broad FS scopes in
the WebView. UI must meet WCAG 2.2 AA. Decision flips to Accepted after owner approval and
Phase 2 spike.
