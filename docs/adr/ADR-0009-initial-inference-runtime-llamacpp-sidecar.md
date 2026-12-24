# ADR-0009 — Initial Inference Runtime Strategy: Managed llama.cpp Sidecar

- **Status:** Proposed — requires spike S-1 and owner approval (D-05)
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect (recommendation); project owner (approval)
- **Related:** [INFERENCE_RUNTIME_RESEARCH.md](../INFERENCE_RUNTIME_RESEARCH.md), [ARCHITECTURE.md](../ARCHITECTURE.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md)

## Context

Veyra needs a local inference runtime that covers the broadest practical model/hardware
range on Windows, Linux and macOS, supports GGUF quantization, streaming and tool calling,
is actively maintained and permissively licensed, and does not couple the assistant core to
one implementation. Research snapshot (2026-12-24) is in INFERENCE_RUNTIME_RESEARCH.md.

## Proposed decision

1. **Primary runtime:** managed `llama.cpp` (`llama-server`) sidecar over loopback HTTP.
   `veyra-hostd` spawns a `llama-server` binary per loaded model on `127.0.0.1` with a random
   port and per-launch bearer token; built-in tools, web UI, MCP proxy and CORS are disabled.
2. **Secondary adapter:** generic OpenAI-compatible HTTP adapter for externally managed local
   servers (Ollama, LM Studio, mistral.rs serve, llama-server, vLLM), loopback-only by default.
3. **Mock runtime** for deterministic tests.
4. **Defer** in-process Candle and mistral.rs adapters until a concrete requirement appears.
5. Do not link llama.cpp via FFI into `veyra-hostd`.

## Why (summary)

- Broadest backend coverage (CPU, CUDA, Metal, Vulkan, ROCm/HIP, SYCL, OpenCL, Android) and
  quantization/model ecosystem (GGUF) with active maintenance (MIT license).
- `llama-server` already provides OpenAI-compatible streaming, tool calling, JSON schema and
  reasoning support.
- Process isolation contains C++/GPU crashes and avoids C++ build coupling in the host.
- The OpenAI-compatible adapter covers most alternative runtimes cheaply.

## Alternatives considered

- Ollama bundled — duplicates model management and adds a daemon/registry; kept as external
  backend via the OpenAI-compatible adapter.
- vLLM — server-oriented, Python/Linux/GPU-heavy; not a desktop default.
- mistral.rs as primary — credible native-Rust alternative; deferred as a second adapter.
- Candle as primary — framework, not a runtime product; Veyra would own serving logic.
- llama.cpp FFI bindings — faster hop but C++/ABI/crash coupling; rejected.

## Consequences

- Positive: fastest path to broad hardware/model support; engine stays runtime-agnostic;
  crash isolation; replaceable adapters.
- Negative: sidecar process lifecycle complexity; HTTP/SSE hop overhead; binary distribution
  problem (D-04); must disable dangerous server features; version pinning per release.
- Risk R-02: if spike S-1 fails a key criterion, re-evaluate mistral.rs or in-process Candle
  before accepting this ADR.

## Acceptance conditions (spike S-1)

1. Sidecar builds/runs on Linux x64 with CPU and the available NVIDIA MX250 backend.
2. Loopback-only bind and token enforcement verified.
3. Streaming text, cancellation, usage and error mapping verified through the adapter.
4. Tool call arguments arrive as valid JSON and are not executed by the server.
5. Startup/TTFT/decode/RSS/VRAM measurements recorded with hardware and model hash.
6. Graceful shutdown and no orphan process after host termination.

## Compliance

Engine code must not import adapter-specific types. `llama-server` must never be launched
with built-in tools, MCP proxy or UI enabled in production. D-04 decides binary distribution.
