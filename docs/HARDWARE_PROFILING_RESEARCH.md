# Veyra — Hardware Profiling Research

- **Research date:** 2026-12-24 (crate/repo metadata verified on this date; OS API details
  are stable platform knowledge and must be re-verified against target OS versions in Phase 1)
- **Status:** Research complete; strategy **Proposed**
- **Related:** [ARCHITECTURE.md](ARCHITECTURE.md), [MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md), [CROSS_PLATFORM_RESEARCH.md](CROSS_PLATFORM_RESEARCH.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md)

## 1. Goal and core distinction

Veyra needs to know what hardware it is running on well enough to (a) decide which inference
backends are usable, (b) estimate whether a model fits, and (c) recommend models per task.

**Detection is not performance.** Knowing a GPU model and VRAM tells us nothing reliable
about tokens/second for a given model and quantization. Therefore:

- **Static detection** produces facts (with source and confidence).
- **Backend probing** checks whether a specific runtime build can actually use a backend.
- **Benchmarking** (Phase 2) measures real performance on this hardware and calibrates
  estimates.
- Anything not measured is labelled an **estimate**, never presented as a measurement.

## 2. Verified crate / tooling facts (2026-12-24)

| Tool | Version / status on date | Role |
|---|---|---|
| `sysinfo` (Rust crate) | 0.40.5 (crates.io, 2026-11-30); repo pushed 2026-12-20; MIT; MSRV 1.95 | OS, CPU count, RAM/swap, disks, processes; supports Windows, Linux, macOS, Android, iOS, BSD, Raspberry Pi |
| `wgpu` | 31.0.1 (crates.io, 2026-12-05) | Cross-platform adapter enumeration (Vulkan, Metal, DX12, OpenGL; WebGPU on wasm); adapter info (name, vendor, device type) |
| `nvml-wrapper` | 0.13.0 (crates.io, 2026-08-31) | NVIDIA GPU name, memory, driver, utilization via NVML |
| `raw-cpuid` | — | x86 CPUID feature flags (verify version in Phase 1) |
| `llama-server` probe | runtime-specific | Backend usability (CUDA/Metal/Vulkan devices) as reported by the actual runtime binary |
| `cudarc` / CUDA runtime | — | Optional: CUDA device capability/VRAM if NVML unavailable |
| `rocm-smi` / `/sys/class/drm` | Linux tooling | AMD GPU identity/VRAM fallback |
| OS-native APIs | — | DXGI (Windows), Metal/IOKit/sysctl (macOS), `/proc`/`/sys` (Linux), Vulkan/Android APIs, Metal/iOS APIs |

No hardware-detection code exists yet; versions are pinned in Phase 1.

## 3. What to collect

### 3.1 CPU

- Architecture (`x86_64`, `aarch64`, …), vendor/model string, physical vs logical cores,
  base/boost frequency if available, SIMD/feature flags relevant to inference (AVX2, AVX-512,
  AMX, NEON, SVE), NUMA topology (optional Phase 2).
- Sources: `sysinfo` (counts/arch), `raw-cpuid` (x86 features), `std::arch::is_aarch64_feature_detected!`
  (ARM), OS-specific files/APIs where needed.
- Confidence: high for arch/cores, medium for feature flags on virtualized/containerized hosts.

### 3.2 Memory

- Total physical RAM, available RAM, swap total/available, memory pressure hints.
- Unified-memory platforms (Apple Silicon, mobile, integrated GPUs): GPU shares system RAM;
  no dedicated VRAM. Budget = total RAM minus OS reserve and configured headroom.
- Sources: `sysinfo`; on iOS `os_proc_available_memory`; on Android `ActivityManager.MemoryInfo`;
  on macOS `sysctl hw.memsize` + `recommendedMaxWorkingSetSize` from Metal for GPU budget.
- Note: available RAM is a snapshot and changes; treat as advisory and re-check before load.

### 3.3 GPU

| Platform | Identity | Memory | Backends |
|---|---|---|---|
| Windows | DXGI (`IDXGIFactory` adapter enumeration), WMI/CIM fallback, NVML for NVIDIA | Dedicated VRAM via DXGI `DedicatedVideoMemory`; shared system memory; NVML | CUDA (NVIDIA), Vulkan, DirectML/ONNX (future), DX12 via wgpu |
| Linux | `/sys/class/drm`, `lspci`-style sysfs, NVML for NVIDIA, `rocm-smi` for AMD, wgpu adapters | NVML memory; AMD `mem_info_vram_total` in sysfs/rocm-smi; Vulkan heap sizes | CUDA, ROCm/HIP, Vulkan, SYCL (Intel), OpenCL |
| macOS | Metal device name, IOKit/`system_profiler`, wgpu adapters | Unified memory; `recommendedMaxWorkingSetSize`; no dedicated VRAM | Metal (MPS/Metal backend in llama.cpp/Candle/mistral.rs) |
| Android (future client, host best-effort) | Vulkan adapter info, `/proc`/sysfs where permitted | Vulkan memory heaps; ActivityManager memory class | Vulkan (if runtime supports), CPU |
| iOS/iPadOS (future) | Metal device name, `os_proc_available_memory` | Unified memory | Metal (if a runtime is embedded) |

Fields per GPU: `id`, `name`, `vendor`, `kind` (`Discrete`, `Integrated`, `Unified`,
`Virtual`, `Unknown`), `dedicated_memory_bytes` (nullable), `shared_memory_bytes`
(nullable), `driver_version`, `pci_id`/`vendor_id`/`device_id` where available, `backends`
reported by probes, `source`, `confidence`.

**Caveats:**

- VRAM reported by the OS can be wrong or rounded (especially integrated GPUs, virtualized
  GPUs, laptops with hybrid graphics).
- Laptops may have both an iGPU and a dGPU; Veyra must enumerate all and not assume which one
  a runtime will pick (device selection is a runtime configuration, and the user may need to
  choose).
- NVIDIA on Linux requires the proprietary driver/NVML for reliable VRAM; without it, only
  generic PCI/Vulkan info is available.
- Apple Silicon has no VRAM number; do not report one. Use unified memory + Metal working set.

### 3.4 NPU

- **Presence detection only in Phase 1–2** where the OS exposes it: Apple Neural Engine (via
  Core ML capability checks), Windows Copilot+ class devices (Qualcomm Hexagon, AMD XDNA,
  Intel NPU exposed through vendor runtimes/DirectML/ONNX Runtime providers), Linux NPUs
  (vendor drivers vary widely).
- Record `NpuInfo { vendor, name, runtime_support: Unknown | None | Supported(backend) }`.
- **Do not promise LLM inference on NPUs** unless a runtime adapter explicitly implements and
  verifies it. Mainstream GGUF runtimes (llama.cpp) do not treat NPUs as a primary LLM
  backend today; mobile/desktop NPU use is usually via ONNX/Core ML/vendor SDKs with
  model-conversion constraints.

### 3.5 Storage

- Volumes/mount points, total and available space, filesystem type, removable flag.
- Model store needs: model file size + temp download space (if downloader copies/hashes) +
  safety reserve (e.g. 2–5 GiB or 10%, configurable).
- Sources: `sysinfo::Disks`; platform APIs for permission-restricted mobile storage.

### 3.6 OS and capabilities

- OS family/version/kernel, architecture, virtualization/container hints (WSL, Docker,
  VM), display/session type on Linux (X11 vs Wayland — affects shortcuts, not inference),
  OS secure storage availability, local network permission status (macOS/Android/iOS).

## 4. Backend usability probing (detection ≠ usable acceleration)

A GPU being present does not mean a runtime can use it. For each configured runtime adapter:

1. Ask the adapter for a descriptor (name, version, build features).
2. Call `probe()`: adapter reports backends it was built with and devices it sees.
   - For `llama-server`: use its startup/device listing or a lightweight probe request; do
     not load a model just to probe if avoidable.
   - For `openai_compat`: capabilities are whatever the server reports/configured; do not
     infer GPU usage from the machine — the server may run elsewhere.
3. Run an optional tiny smoke test (user-triggered "verify acceleration") that loads a small
   model or performs a minimal allocation on the selected backend.
4. Record `BackendStatus { backend, available, reason, runtime_id, source }` where `reason`
   explains absence (e.g. "llama-server build lacks CUDA", "driver not found",
   "unsupported on this OS").

Veyra never assumes CUDA on NVIDIA or Metal on Apple: it reports what the configured runtime
can actually do.

## 5. Hardware profile model

The versioned `HardwareProfile` contract is in [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md) §6.
Key properties:

- Every field has a `source` (probe name) and `confidence`; missing data is `None`.
- Profile includes `profile_snapshot_id` (`ProfileSnapshotId`) and `fingerprint` (hash of
  stable fields only: CPU/GPU models, VRAM/RAM class, arch — excluding volatile available
  RAM/timestamps); cached and re-probed on demand, hardware-change hints where available,
  and host startup (cheap probes only).
- GPU includes `recommended_max_working_set_bytes` where available (Metal); disks include
  filesystem and removable flags.
- Fingerprint is used to key benchmark calibration data and persisted profile snapshots
  (host snapshot; future device→profile link).
- Profiles are shareable in diagnostics (no personal data beyond hardware model strings).

## 6. Hardware budgets vs memory-fit estimation

`veyra-hardware` provides **facts and budgets only**; `ResourceEstimator` (in
`veyra-models`, pure/versioned; see MODEL_SELECTION_AND_ONBOARDING §7 and ADR-0015) owns
memory-fit estimation, fit classes and profile resource plans. Hardware-side responsibilities:

- Provide budgets: dedicated VRAM per GPU, unified/shared memory budget (including Metal
  `recommended_max_working_set_bytes` when available), system RAM budget, disk free space.
- Provide OS reserve/headroom inputs; the estimator applies a single configured headroom
  (default 15–20%) — do not apply a second fit margin on top of it.
- Distinguish GPU-resident, partial offload (only when runtime exposes offload planning),
  CPU/RAM-resident and will-not-fit inputs using the estimator's versioned policy (D-18
  provisional Phase 1 constants).
- Re-check available memory before loading; a model that fit at profile time may fail later.
  On OOM, report `resource_exhausted` with the measured/attempted budget and suggest smaller
  quantization.

## 7. Profiling flow

```
startup → cheap probes (OS, CPU, RAM, disks, adapter enumeration) → cached profile
refresh → full probe (NVML/DXGI/Metal/sysfs + runtime probes) → update cache + fingerprint
before load → budget check against current available memory
benchmark → record profile fingerprint with results
```

## 8. Testing and fixtures

- Unit tests parse recorded raw probe outputs per OS/GPU class (NVIDIA laptop, AMD desktop,
  Apple Silicon, Intel iGPU, Windows hybrid, headless Linux, Android) into expected
  `HardwareProfile` values.
- No CI runner requires a GPU: hardware-dependent tests are `#[ignore]`/env-gated and run
  on dedicated machines; fixture tests always run.
- Contract: missing/unknown values stay `None`; no fabricated VRAM on unified-memory devices.
- Fuzz/property tests for parsers of `/proc`, `/sys`, NVML strings and sysinfo wrappers where
  applicable.

## 9. Risks and limitations

| Limitation | Consequence | Mitigation |
|---|---|---|
| Inaccurate/rounded VRAM (iGPU, virtualized) | Wrong fit class | Mark confidence; allow user override; measure on load; OOM recovery |
| Unified memory accounting differs by OS | Overcommit/OOM | Conservative reserve; check available memory before load |
| Multi-GPU / hybrid laptops | Runtime may pick a different GPU | Enumerate all; let user select device; report runtime's chosen device in probe |
| Driver/toolkit absent | GPU present but backend unusable | Backend probe with explicit reason |
| Container/WSL/VM | Partial device access | Detect virtualization hint; report limitations |
| NPU marketing vs usable LLM support | Overpromising | Detection only; no NPU inference claims |
| Available RAM is volatile | Load-time OOM | Re-check before load; bounded retries with smaller context/quant suggestion |

## 10. Open questions

- Which hardware-change notifications are reliable enough to trigger re-probe (Phase 2)?
- Whether to ship `llama-server` builds for CUDA/Vulkan/ROCm or rely on user-supplied
  binaries (links to D-04).
- How to represent multi-GPU tensor splitting and memory budgets (Phase 2+; llama.cpp
  supports multi-GPU, but desktop multi-GPU users are rare).
- Whether NPU support becomes worthwhile for speech/embeddings via ONNX/Core ML before LLM
  inference.

## 11. Sources (accessed 2026-12-24)

- `sysinfo` README and crates.io metadata: https://github.com/GuillaumeGomez/sysinfo
- `wgpu` README (supported platforms/backends): https://github.com/gfx-rs/wgpu
- `nvml-wrapper` crates.io metadata: https://crates.io/crates/nvml-wrapper
- Microsoft DXGI documentation (desktop duplication / adapter enumeration): https://learn.microsoft.com/windows/win32/direct3ddxgi/dxgi-enumeration
- Apple Metal documentation (`recommendedMaxWorkingSetSize`): https://developer.apple.com/documentation/metal/mtldevice/recommendedmaxworkingsetsize
- Android `ActivityManager.MemoryInfo`: https://developer.android.com/reference/android/app/ActivityManager.MemoryInfo
- Apple `os_proc_available_memory`: https://developer.apple.com/documentation/os/os_proc_available_memory()
- llama.cpp build/backend documentation: https://github.com/ggml-org/llama.cpp/blob/master/docs/build.md
- GitHub REST API and crates.io API metadata queried 2026-12-24.
