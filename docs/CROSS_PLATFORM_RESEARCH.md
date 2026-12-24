# Veyra — Cross-Platform Research

- **Research date:** 2026-12-24 (official platform documentation and Tauri v2 docs read on
  this date; OS behavior changes between releases — re-verify per target OS version in
  Phase 1/3)
- **Status:** Research complete; platform abstraction strategy **Proposed**
- **Related:** [HARDWARE_PROFILING_RESEARCH.md](HARDWARE_PROFILING_RESEARCH.md), [ARCHITECTURE.md](ARCHITECTURE.md), [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [RUST_WORKSPACE_DESIGN.md](RUST_WORKSPACE_DESIGN.md)

## 1. Key conclusion

Rust shares business logic, networking, storage and inference orchestration across platforms,
but **Rust does not eliminate native platform integration**. Every OS has its own:

- assistant/invocation mechanisms (shortcuts, intents, assistant roles);
- background execution policy (especially Android and iOS);
- permission model (TCC on Apple, runtime permissions on Android, ACL/UAC on Windows,
  portals on Linux);
- filesystem and local-network access rules;
- notification and lifecycle model;
- hardware detection APIs and limitations.

Veyra therefore uses a **shared Rust core + thin native shells per platform**, with a
platform abstraction crate for OS services and feature detection. No invocation method is
assumed to work universally.

## 2. Platform comparison

### 2.1 Summary matrix

| Dimension | Windows 11 | Linux (X11/Wayland) | macOS 14+ | Android | iOS / iPadOS |
|---|---|---|---|---|---|
| Role in initial product | Host + client (P1–2) | Host + client (P1–2) | Host + client (P1–2) | Client (P3); host future/best-effort | Client (P3); host not planned |
| UI shell candidate | Tauri v2 (WebView2) | Tauri v2 (WebKitGTK) | Tauri v2 (WKWebView) | Native Kotlin + UniFFI Rust client | Native Swift + UniFFI Rust client |
| Background execution | Background apps/tray/services allowed; power/startup settings | systemd user services, desktop autostart; sandboxed Flatpak limits | LaunchAgent/menu-bar apps; App Sandbox rules | Strict; foreground services with types and permissions | Very strict; no persistent background execution for arbitrary apps |
| Global shortcuts | `RegisterHotKey` / low-level hooks | X11 grabs; Wayland needs XDG GlobalShortcuts portal (compositor-dependent) | Carbon `RegisterEventHotKey` / event monitors | No desktop-style global shortcuts; assistant role/App Actions | No global hotkeys; App Intents/Shortcuts/Action Button |
| Assistant integration | Windows AI/Copilot APIs not assumed; custom shortcut + tray | None standardized | App Intents/Shortcuts on macOS where supported; Siri integration limited | `VoiceInteractionService` if user selects Veyra as assistant; App Actions | App Intents, Shortcuts, Siri, Action Button (device-dependent) |
| Wake word / background mic | Possible with a background app + explicit opt-in | Possible with a user service + explicit opt-in | Possible with background app/menu agent + mic permission + explicit opt-in | Heavily restricted: microphone FGS cannot start from background; wake word only while eligible/foreground | Not possible as persistent background mic; no always-on wake word |
| Notifications | WinRT toast (AUMID/shortcut required) | `org.freedesktop.Notifications` (desktop-dependent) | UserNotifications; permission required | Notification runtime permission (Android 13+), channels | UserNotifications; permission required |
| Filesystem access | Broad under user ACLs; no sandbox by default for Win32 | Broad under POSIX permissions; Flatpak/Snap portals restrict | TCC (Files & Folders, Full Disk Access); App Sandbox for MAS | Scoped storage; SAF/MediaStore; runtime permissions | App sandbox container; document picker/security-scoped URLs |
| Local network | No special permission (firewall prompt possible) | No special permission; firewall may prompt | Local Network privacy permission (macOS 15+); Bonjour services declaration | Recent Android versions are tightening local network access — verify per API level | Local Network privacy permission (`NSLocalNetworkUsageDescription`, Bonjour services) |
| GPU / acceleration | DXGI, Vulkan, CUDA; WebView2 present on Win11 | Vulkan, CUDA, ROCm, SYCL; driver packaging varies | Metal; Apple Silicon unified memory; no CUDA | Vulkan/OpenCL/NNAPI; thermal/RAM limits | Metal; unified memory; background limits |
| Secure storage | Windows Credential Manager/DPAPI | Secret Service (may be absent headless), kernel keyring | Keychain / Secure Enclave | Android Keystore | Keychain / Secure Enclave |
| Packaging | MSI/MSIX/NSIS; code signing + SmartScreen | deb/rpm/AppImage/Flatpak; signing optional | Notarized DMG/pkg; App Store sandbox optional | Play Store AAB; sideload APK | App Store / TestFlight; strict review |
| Key constraint | WebView2 version drift; service vs tray lifecycle | Wayland shortcuts, sandbox portals, distro fragmentation | TCC prompts, notarization, sandbox | Background limits, assistant role optional, local network rules | Background limits, App Store policy, no wake word |

### 2.2 Windows 11

- **Strengths:** best hardware coverage for local inference (NVIDIA CUDA, AMD/Intel via
  Vulkan/DX12/SYCL), broad filesystem access, background apps and tray agents, reliable
  global hotkeys, native credential storage.
- **Constraints:** no universal assistant role (Windows Copilot/AI APIs are not a general
  third-party assistant surface Veyra should depend on); toast notifications require app
  identity/AUMID registration; Windows Defender/SmartScreen affects installers; multiple
  WebView2 runtime versions; GPU selection on hybrid laptops.
- **Native integrations expected:** global hotkey registration, tray/menu-bar lifecycle,
  toast notifications, Credential Manager, autostart, MSI/MSIX packaging, optional Windows
  service mode (decision D-12).
- **Host form:** a user-session background process is simpler than a Windows service for
  GPU access and per-user keys; a service mode may be offered later for always-on hosts.

### 2.3 Linux

- **Strengths:** first-class local inference ecosystem (CUDA, ROCm, Vulkan, SYCL), systemd
  user services for always-on hosts, open packaging.
- **Constraints:**
  - **Wayland global shortcuts are not universally available.** X11 key grabs work under
    X11; Wayland compositors require the XDG Desktop Portal GlobalShortcuts interface where
    implemented; otherwise the feature must report unavailable and fall back to a Quick
    Panel hotkey that only works when focused or a tray click.
  - **Flatpak/Snap sandboxing** complicates filesystem access, GPU device access, mDNS and
    running sidecar binaries. Packaging should be evaluated in Phase 2/3; native packages
    (deb/rpm) and AppImage are simpler starting points.
  - **Secret Service may be absent** on headless servers/containers; `veyra-platform` needs
    an explicit fallback (passphrase-wrapped key or documented unencrypted mode with warning).
  - Desktop environment fragmentation (notifications, tray icons).
- **Native integrations expected:** systemd user unit / autostart, desktop notifications,
  tray via desktop framework, portal-based global shortcuts when available, Secret Service,
  native packages.

### 2.4 macOS

- **Strengths:** Apple Silicon unified memory and Metal make local inference strong; good
  desktop UX; Keychain/Secure Enclave; App Intents/Shortcuts exist on macOS as well.
- **Constraints:**
  - **TCC permissions:** microphone, Accessibility (if controlling other apps), Input
    Monitoring (if observing keystrokes), Screen Recording, Files & Folders, Local Network
    (macOS 15+). Each requires a clear purpose string and user grant; denial must degrade
    gracefully.
  - **App Sandbox:** required for Mac App Store; restricts file access, sidecar execution and
    network server behavior. Direct distribution (notarized DMG) avoids the sandbox but still
    requires notarization and hardened runtime.
  - **No CUDA**; Metal only. Intel Macs are best-effort; Apple Silicon is the primary target.
  - **Local network privacy prompt** applies to LAN host discovery/connection; mDNS requires
    the Bonjour services declaration in Info.plist.
- **Native integrations expected:** menu-bar agent, global hotkeys (Carbon/event monitor with
  permission handling), UserNotifications, Keychain, LaunchAgent, notarized packaging.

### 2.5 Android

- **Role:** client in Phase 3; hosting models on-device is future/best-effort (RAM, thermal,
  background limits).
- **Background execution (verified from Android documentation 2026-12-24):**
  - Apps in the background are subject to background execution limits; long-running work
    needs a foreground service with a declared type (Android 14+ requires manifest type and
    type-specific permission) and a user-visible notification.
  - Foreground service types include `microphone`, `dataSync`, `connectedDevice`,
    `mediaPlayback`, `specialUse`, etc. `microphone` requires `RECORD_AUDIO` and is subject
    to while-in-use restrictions: it **cannot be started from the background** except under
    specific exemptions. A `shortService` lasts about 3 minutes.
  - Implication: **no always-on wake word in the background.** Voice activation can work
    only while the app is in an eligible state (foreground or via an OS assistant
    integration), and must show the required indicator.
- **Assistant integration:** Android's `VoiceInteractionService` can make an app the device
  assistant, but the user must explicitly select it as the default assistant; availability
  and behavior vary by OEM/Android version. App Actions / shortcuts are alternatives but not
  guaranteed. Treat all as optional capabilities.
- **Permissions:** runtime permissions for microphone, notifications (Android 13+); scoped
  storage / Storage Access Framework for files; local network access rules are being
  tightened in recent Android releases — verify against the target API level.
- **Networking:** mDNS/NSD via Android NSD APIs; local network may be restricted by newer
  platform policies; manual host address entry must remain available.
- **Rust integration:** Rust `veyra-client` compiled for Android (NDK) and exposed via
  UniFFI/JNI; native Kotlin shell handles services, notifications, assistant role, UI.
- **Distribution:** Play Store AAB (policy review for foreground service types, assistant
  role, local network); sideloading APK possible.

### 2.6 iOS / iPadOS

- **Role:** client in Phase 3; hosting models on-device is not planned.
- **Background execution:** iOS severely restricts background execution. There is no
  general persistent background service; background audio/microphone modes do not permit
  arbitrary always-on wake-word listening for third-party assistants and are subject to App
  Review. Networking in the background is limited (e.g. background URLSession for downloads).
  **Implication:** Quick Invoke on iOS must be foreground/OS-initiated (App Intents,
  Shortcuts, Siri, Action Button) — never an always-listening wake word.
- **App Intents / Shortcuts / Action Button (verified from Apple documentation 2026-12-24):**
  - App Intents expose actions to Shortcuts, Siri, Spotlight and system experiences; many
    intents run quietly in the background, while some need the app in the foreground.
  - App Shortcuts can be configured to run from the **Action button** (supported devices) or
    Apple Pencil; the Action button is device- and OS-version-dependent and user-configured.
  - Hardware interactions (side button conversational app launch, Action button) are
    OS-version/device dependent. Never assume a specific button exists.
- **Local network privacy:** apps need `NSLocalNetworkUsageDescription` and declared Bonjour
  services (`NSBonjourServices`) to browse/connect to a LAN host; the user sees a permission
  prompt. Without it, discovery fails — manual address entry also requires the permission.
- **Filesystem:** app sandbox container only; user files via document picker/security-scoped
  URLs; no general filesystem access.
- **Rust integration:** Rust `veyra-client` compiled as a static library for iOS and exposed
  via UniFFI to Swift; SwiftUI shell handles App Intents, notifications, Keychain, UI.
- **Distribution:** App Store/TestFlight review; model downloads and local network usage must
  comply with review guidelines; no dynamically downloaded executable code (model weights are
  data, but review risk should be assessed in Phase 3).

## 3. Platform capability model

Capabilities are detected at runtime and exposed to clients through the typed
`PlatformCapability`/`PlatformCapabilityStatus` contract in
[INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md) §2.6 and `GET /v1/info` (§5.1). Examples:

| Capability | Detection | Fallback when absent |
|---|---|---|
| `global_shortcut` | Platform registration attempt succeeds | Tray/menu item, Quick Panel from app, or manual invocation |
| `assistant_role` | Android role/`VoiceInteractionService` selected by user | App shortcut / notification action |
| `app_intents` | iOS/macOS build includes App Intents extension and OS version supports it | In-app button/shortcut |
| `action_button` | OS/device reports support (user must configure) | Shortcuts/Siri or in-app |
| `wake_word` | Only offered on desktop/eligible hosts with explicit opt-in | Push-to-talk / shortcut |
| `local_network_discovery` | mDNS permission + socket bind success | Manual host address |
| `secure_storage` | Keychain/Keystore/Credential Manager/Secret Service available | Passphrase-wrapped key or warning |
| `background_host` | OS allows background service | Foreground-only host |

## 4. Platform abstraction strategy

### 4.1 Layers

1. **`veyra-core` / `veyra-engine` / `veyra-protocol`:** platform-agnostic. No `cfg(target_os)`.
2. **`veyra-platform`:** traits for OS services with per-OS modules (`cfg(target_os)`):
   - Phase 1: `Paths`, `SecretStore`, `OsInfo`, `SecureRandom`, `SingleInstance`,
     `PowerHints`, `LocalNetworkInfo`.
   - Phase 2+: `Notification`, `Autostart`, `Tray`, `GlobalShortcut`, `LocalNetworkPermission`.
   - Every method returns `Result<_, PlatformError>` and capabilities report
     `Supported`/`Unsupported(reason)`.
3. **`veyra-client`:** uses `veyra-platform` for discovery, key storage and network
   permission prompts; exposes a platform-neutral API.
4. **Native shells:** implement OS-only integrations and UI:
   - Desktop: Tauri v2 shell (Rust backend + WebView) with capability-scoped IPC.
   - Android: Kotlin shell (UI, foreground service, notifications, assistant role, NSD) +
     UniFFI to `veyra-client`.
   - iOS: Swift shell (UI, App Intents, notifications, Keychain, local network permission) +
     UniFFI to `veyra-client`.

### 4.2 Tauri v2 (desktop shell candidate, ADR-0012)

Verified from Tauri v2 docs (2026-12-24): Tauri builds desktop and mobile apps with a Rust
core and any web frontend, uses the system WebView, supports Rust/Swift/Kotlin plugin
bindings, and ships official plugins including global-shortcut, SQL, store, stronghold,
notification, process/shell (sidecar), single-instance, autostart, clipboard, dialog and
deep-link. The global-shortcut plugin documents desktop and mobile platform levels but
requires a recent Rust (≥ 1.94 per docs on 2026-12-24) and explicit capability permissions
(none enabled by default).

Assessment:

- **Suitable for desktop (Phase 2):** shared Rust backend, small bundles, system WebView,
  capability-based permissions, existing plugins for shortcuts/notifications/sidecar/SQL.
- **Limitations:** WebView differences across platforms (WebView2, WebKitGTK, WKWebView);
  mobile Tauri is less mature than native shells for deep OS integrations (App Intents,
  VoiceInteractionService, foreground service types) — mobile should use native shells with
  UniFFI regardless of desktop choice.
- **Security:** Tauri capabilities must be minimal; the frontend is untrusted relative to the
  Rust backend; no arbitrary shell/FS permissions exposed to the WebView.

### 4.3 What stays in Rust vs native code

| Concern | Rust | Native |
|---|---|---|
| Domain, engine, protocol, storage, inference adapters, client SDK | ● | |
| Crypto, pairing, TLS, sync | ● | |
| Hardware probes | ● with OS APIs/FFI | Small platform helpers where FFI is awkward |
| Keychain/Keystore | via crate/FFI | Platform API underneath |
| Global shortcuts, App Intents, assistant role, notifications, permissions, lifecycle | trait definitions only | ● |
| UI rendering | Tauri web UI (desktop) | SwiftUI / Jetpack Compose (mobile) |
| Wake-word audio capture | shared audio crate where permitted | OS audio session/permission handling |

## 5. Platform priority and phasing

Proposed (ADR-0014, owner approval needed):

- **Phase 1 (host + CLI):** Windows 11 x64, Linux x64 (Ubuntu 22.04+/24.04 baseline),
  macOS 14+ (Apple Silicon primary; Intel best-effort).
- **Phase 2 (desktop client):** same three.
- **Phase 3 (mobile clients):** Android (API level to be chosen; recent Android) and
  iOS/iPadOS (recent iOS/iPadOS).
- **Phase 4+:** Quick Invoke per platform with capability detection; Linux Wayland portal
  research before promising global shortcuts; no wake-word promises on iOS/Android background.

## 6. Verification requirements

- Platform capability matrix must be tested on real devices/OS versions before being claimed
  (CI runners do not prove TCC/permission/background behavior).
- Record OS version, device model and observed permission behavior for every invocation
  feature.
- Any "works on platform X" statement must be tied to a tested version range.

## 7. Open questions

- D-02: confirm platform priority order (Windows/Linux/macOS first; Android then iOS).
- D-08: confirm Tauri v2 for desktop UI.
- D-12: host lifecycle on desktop — background service vs tray app vs both; Windows service
  mode; systemd unit on Linux.
- Mobile minimum OS/API levels.
- Packaging targets per Linux distro and whether Flatpak is supported (sandbox implications).
- Android local-network permission behavior by target API level (verify at Phase 3 design).

## 8. Phase 0 closure review corrections (2026-12-24)

These clarifications resolve findings from the independent review and take precedence over
earlier summary wording in this document:

1. **Platform capability contract:** `PlatformCapability`/`PlatformCapabilityStatus`
   (`Supported | Unsupported(reason) | Unknown`) is defined in INTERFACE_CONTRACTS §2.6;
   clients report/feature-detect capabilities and keep fallbacks. Platform capabilities are
   distinct from `RuntimeCapabilities`.
2. **Mobile platform boundary (D-24):** Keychain/Keystore, NSD/Bonjour and permission
   prompts are provided by native Swift/Kotlin `PlatformServices` passed into `veyra-client`
   over UniFFI (or `cfg(target_os)` modules) — one owner, not both. `crates/veyra-ffi`
   depends only on `veyra-client` + protocol/core DTOs. Desktop `mdns-sd` is not used on
   mobile; native NSD/Bonjour (`NWBrowser`) adapters sit behind a `Discovery` port, with
   manual host address always available. Raw multicast on iOS may require the restricted
   multicast entitlement; verify in a Phase 3 real-device spike.
3. **Tauri vs `veyra-platform`:** `veyra-platform` traits are canonical for OS behavior;
   the Tauri shell delegates to them or documents exactly which WebView-facing features use
   Tauri plugins (one capability detector). ADR-0012 Phase 2 spike records the mapping.
4. **Secure key storage wording:** Ed25519 device/host keys are stored as software-protected
   keys in OS secure storage (Keychain/Keystore/Credential Manager/Secret Service); hardware
   Secure Enclave/StrongBox non-exportable Ed25519 keys are not assumed. Hardware-backed
   P-256 keys would require an ADR.
5. **Mobile notifications:** local/foreground only in the initial product; no FCM/APNs/cloud
   push. Backgrounded/terminated apps may not receive permission prompts or completion
   notifications; permission prompts default to deny on timeout.
6. **Packaging phases:** Phase 2 desktop client is developer builds on Windows/Linux/macOS;
   signing, notarization and distribution packaging (MSI/MSIX, DMG/pkg, deb/rpm/AppImage)
   are Phase 3 deliverables. macOS Info.plist purpose strings/entitlements, Windows AUMID
   and Linux WebKitGTK/AppIndicator prerequisites are part of the Phase 2 spike/Phase 3
   packaging checklist.
7. **Permission/manifest matrix:** each platform needs documented purpose strings/
   entitlements (macOS Local Network/Bonjour, Microphone, Accessibility/Input Monitoring;
   Android RECORD_AUDIO, notifications, camera for QR, local-network rules by API level;
   iOS NSLocalNetworkUsageDescription/NSBonjourServices, NSCameraUsageDescription,
   NSMicrophoneUsageDescription, PrivacyInfo.xcprivacy). QR scanning requires camera
   permission; manual code entry remains available.
8. **Voice audio transport:** the client→host audio upload and host→client TTS chunk stream
   are not defined in protocol v1; D-19 must choose an authenticated duplex transport
   (WebSocket/HTTP2/chunked POST), codec/sample rate/chunking, backpressure and cancellation
   before voice work. Raw audio is discarded by default (FR-VOICE-05).
9. **Desktop microphone capture:** capture layer (native Rust audio vs WebView getUserMedia)
   and per-OS permission plumbing are Phase 2 spike items; verify WebKitGTK/WKWebView/WebView2
   capture before committing.
10. **CI/evidence:** Phase 1 exit requires recorded real runs on Windows 11 x64 and macOS 14+
    Apple Silicon (host, hardware profile, backend probe, llama.cpp sidecar smoke), not
    Linux-only + fixtures. Pin explicit CI runner images matching the baseline; MSRV ≥ 1.95
    (sysinfo 0.40.5); `unsafe_code = "deny"` with audited module `allow` (not `forbid`).
11. **Quick Invoke feasibility:** wake word only on desktop/eligible hosts (opt-in, visible
    indicator, microphone permission); macOS App Intents on a Tauri app need a Swift
    extension/shared-keychain design or are limited to shortcut/tray; Android assistant role
    is optional/user-selected/OEM-variable; verify background microphone, Play policy and
    iOS extension execution/network limits on real devices.
12. **Companions feasibility:** client-local actions (clipboard, selected text, overlays,
    cross-device transfers) need a future client-action capability/permission contract;
    platform limits apply (iOS no overlays; Android overlay special permission; Wayland
    compositor-dependent; macOS Accessibility/Input Monitoring TCC; AT-SPI limits). Do not
    assume "no engine changes" for client-local productivity actions.
13. **Mobile cache/toolchain:** decide file cache vs SQLite on mobile; document NDK/Xcode/
    UniFFI/XCFramework prerequisites and store-compliance checklist (privacy manifest, Data
    Safety, FGS/assistant-role policy) before Phase 3.

## 9. Sources (accessed 2026-12-24)

- Android foreground service types: https://developer.android.com/develop/background-work/services/fgs/service-types
- Android background execution limits: https://developer.android.com/about/versions/oreo/background
- Android foreground service background-start restrictions: https://developer.android.com/develop/background-work/services/fgs/restrictions-bg-start
- Android `VoiceInteractionService`: https://developer.android.com/reference/android/service/voice/VoiceInteractionService
- Android `ActivityManager.MemoryInfo`: https://developer.android.com/reference/android/app/ActivityManager.MemoryInfo
- Apple App Intents: https://developer.apple.com/documentation/appintents
- Apple App Intents runtime behavior: https://developer.apple.com/documentation/appintents/configuring-the-runtime-behavior-of-your-app-intents
- Apple hardware interactions (Action button): https://developer.apple.com/documentation/appintents/hardware-interactions
- Apple local network privacy / `NSLocalNetworkUsageDescription`: https://developer.apple.com/documentation/bundleresources/information-property-list/nslocalnetworkusagedescription
- Apple Metal: https://developer.apple.com/documentation/metal
- Tauri v2 "What is Tauri?": https://v2.tauri.app/start/
- Tauri v2 Global Shortcut plugin: https://v2.tauri.app/plugin/global-shortcut/
- Tauri v2 plugins overview: https://v2.tauri.app/plugin/
- XDG Desktop Portal GlobalShortcuts: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html
- Microsoft `RegisterHotKey`: https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registerhotkey
- Microsoft toast notifications: https://learn.microsoft.com/windows/apps/design/shell/tiles-and-notifications/adaptive-interactive-toasts
